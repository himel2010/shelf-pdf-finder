//! FAMILY: cosmos — CELESTIAL MECHANICS.
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * antique star-atlas engraving: orbits, dials, arcs, tables of
//!     observations; ecliptic grids, epicycles, orrery arms
//!   * gold on deep paper (charcoal/abyss/night/indigo) and sepia
//!     engraving plates — printmaker margins, one accent moment
//!   * figure = the instrument or the sky; ground = quiet graticule
//!     in muted hairlines; hierarchy of stroke weights everywhere
//!
//! Every engine is a DISTINCT algorithm, and all variation flows from the
//! Pcg64 stream (same seed in, same pixels out).

use crate::canvas::{
    fill_circle, fill_rect, line, polyline, solid, solid_a, stroke_circle, stroke_rect,
};
use crate::palette::{lerp, Palette};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2};
use tiny_skia::Pixmap;

// const FAMILY: &str = "cosmos";
// const FAMILY_LABEL: &str = "CELESTIAL MECHANICS";

pub static DEFS: &[EngineDef] = &[
        EngineDef {
            name: "cosmos_orrery",
            label: "ORRERY PLATE - PLANET ARMS",
            families: &["charcoal", "abyss", "indigo"],
            draw: orrery,
        },
        EngineDef {
            name: "cosmos_orbit_nest",
            label: "ORBIT NEST - EPICYCLE PTOLEMY",
            families: &["abyss", "night", "indigo"],
            draw: orbit_nest,
        },
        EngineDef {
            name: "cosmos_analemma",
            label: "ANALEMMA 8 - SOLAR FIGURE",
            families: &["sepia", "rye", "oxblood"],
            draw: analemma,
        },
        EngineDef {
            name: "cosmos_constellation",
            label: "CONSTELLATION PLATE - STAR LINKS",
            families: &["night", "abyss", "charcoal"],
            draw: constellation,
        },
        EngineDef {
            name: "cosmos_planisphere",
            label: "PLANISPHERE - STAR WEDGE",
            families: &["indigo", "abyss", "sepia"],
            draw: planisphere,
        },
        EngineDef {
            name: "cosmos_lunar",
            label: "LUNAR LIBRATION - PHASE STACK",
            families: &["abyss", "night", "sepia"],
            draw: lunar,
        },
        EngineDef {
            name: "cosmos_eclipse",
            label: "ECLIPSE GEOMETRY - UMBRA CONE",
            families: &["charcoal", "abyss", "indigo"],
            draw: eclipse,
        },
        EngineDef {
            name: "cosmos_comet",
            label: "COMET TRACK - PERIHELION SWING",
            families: &["night", "abyss", "charcoal"],
            draw: comet,
        },
        EngineDef {
            name: "cosmos_zodiac_dial",
            label: "ZODIAC DIAL - HOUSE SECTORS",
            families: &["indigo", "abyss", "night"],
            draw: zodiac_dial,
        },
        EngineDef {
            name: "cosmos_rete",
            label: "ASTROLABE RETE - POINTER CROWN",
            families: &["charcoal", "indigo", "abyss"],
            draw: rete,
        },
        EngineDef {
            name: "cosmos_ephemeris",
            label: "EPHEMERIS TABLE - DAILY ROWS",
            families: &["sepia", "rye", "bone"],
            draw: ephemeris,
        },
        EngineDef {
            name: "cosmos_pulsar",
            label: "PULSAR TRAIN - SPIKE GAPS",
            families: &["night", "abyss", "charcoal"],
            draw: pulsar,
        },
        EngineDef {
            name: "cosmos_galactic",
            label: "GALAXY MAP - SPIRAL ARMS",
            families: &["abyss", "night", "indigo"],
            draw: galactic,
        },
        EngineDef {
            name: "cosmos_gravitational",
            label: "GRAVITY WELL - POTENTIAL BOWL",
            families: &["indigo", "abyss", "night"],
            draw: gravitational,
        },
        EngineDef {
            name: "cosmos_transit",
            label: "TRANSIT CHORD - INGRESS EGRESS",
            families: &["charcoal", "abyss", "indigo"],
            draw: transit,
        },
        EngineDef {
            name: "cosmos_grand_tour",
            label: "GRAND TOUR - SLINGSHOT ARCS",
            families: &["night", "abyss", "charcoal"],
            draw: grand_tour,
        },
        EngineDef {
            name: "cosmos_observatory",
            label: "DOME SLIT - MERIDIAN BEAM",
            families: &["abyss", "night", "indigo"],
            draw: observatory,
        },
        EngineDef {
            name: "cosmos_lunar_lodges",
            label: "CHINESE STAR XIU - LUNAR LODGES",
            families: &["sepia", "rye", "oxblood"],
            draw: lunar_lodges,
        },
        EngineDef {
            name: "cosmos_armillary",
            label: "ARMILLARY SPHERE - RING CAGE",
            families: &["charcoal", "indigo", "abyss"],
            draw: armillary,
        },
        EngineDef {
            name: "cosmos_moon_calendar",
            label: "LUNAR CALENDAR - WAXING FIELD",
            families: &["abyss", "night", "sepia"],
            draw: moon_calendar,
        },
        EngineDef {
            name: "cosmos_radiotelescope",
            label: "DISH ARRAY - BASELINE WEB",
            families: &["night", "abyss", "indigo"],
            draw: radiotelescope,
        },
        EngineDef {
            name: "cosmos_voyager",
            label: "VOYAGER PLATE - FREQUENCY DIALS",
            families: &["charcoal", "night", "abyss"],
            draw: voyager,
        },
        EngineDef {
            name: "cosmos_horoscope_wheel",
            label: "NATIVITY WHEEL - ASPECT LINES",
            families: &["indigo", "abyss", "night"],
            draw: horoscope_wheel,
        },
        EngineDef {
            name: "cosmos_spacecraft",
            label: "SATELLITE SWEEP - GROUND TRACK",
            families: &["abyss", "indigo", "night"],
            draw: spacecraft,
        },
        EngineDef {
            name: "cosmos_nebula_map",
            label: "DEEP FIELD - EXPOSURE STEPS",
            families: &["abyss", "night", "indigo"],
            draw: nebula_map,
        },
];

// ---------------------------------------------------------------------------
// shared language helpers
// ---------------------------------------------------------------------------

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;

/// Points along a rotated ellipse, logical coords -> pixel coords.
fn ell_pts(cx: f32, cy: f32, a: f32, b: f32, rot: f32, n: usize) -> Vec<(f32, f32)> {
    let (c, s) = (rot.cos(), rot.sin());
    (0..=n)
        .map(|i| {
            let t = TAU * i as f32 / n as f32;
            let (x, y) = (a * t.cos(), b * t.sin());
            (s2(cx + x * c - y * s), s2(cy + x * s + y * c))
        })
        .collect()
}

/// Points along an arc, logical -> pixel coords.
fn arc_pts(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, n: usize) -> Vec<(f32, f32)> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            (s2(cx + r * a.cos()), s2(cy + r * a.sin()))
        })
        .collect()
}

/// Dashed circle as `dashes` short arcs (logical coords).
fn dashed_circle(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, dashes: i64, w: f32, paint: &tiny_skia::Paint) {
    let per = TAU / dashes as f32;
    for k in 0..dashes {
        let a0 = k as f32 * per;
        let pts = arc_pts(cx, cy, r, a0, a0 + per * 0.62, 6);
        polyline(pm, &pts, s2(w), paint);
    }
}

/// Dashed straight segment (logical coords).
fn dashed_line(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, dash: f32, w: f32, paint: &tiny_skia::Paint) {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-6 {
        return;
    }
    let n = ((len / dash) as usize).max(2);
    let mut i = 0usize;
    while i < n {
        let t0 = i as f32 / n as f32;
        let t1 = ((i + 1) as f32 / n as f32).min(1.0);
        line(
            pm,
            s2(x0 + dx * t0),
            s2(y0 + dy * t0),
            s2(x0 + dx * t1),
            s2(y0 + dy * t1),
            s2(w),
            paint,
        );
        i += 2;
    }
}

/// Draw a polyline in logical coords, clipping segments to the plate.
fn draw_clipped(pm: &mut Pixmap, pts: &[(f32, f32)], w: f32, paint: &tiny_skia::Paint) {
    let inside = |x: f32, y: f32| x >= 28.0 && x <= 572.0 && y >= 28.0 && y <= 572.0;
    for i in 1..pts.len() {
        let (x0, y0) = pts[i - 1];
        let (x1, y1) = pts[i];
        if inside(x0, y0) && inside(x1, y1) {
            line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), paint);
        }
    }
}

/// 4-ray diffraction spikes on a star (logical coords).
fn spikes(pm: &mut Pixmap, x: f32, y: f32, r: f32, len: f32, w: f32, paint: &tiny_skia::Paint) {
    for k in 0..4usize {
        let a = PI / 4.0 + k as f32 * PI / 2.0;
        line(
            pm,
            s2(x + r * a.cos()),
            s2(y + r * a.sin()),
            s2(x + len * a.cos()),
            s2(y + len * a.sin()),
            s2(w),
            paint,
        );
    }
}

// ---------------------------------------------------------------------------
// 1. ORRERY — mechanised planet arms on a chassis ring
// ---------------------------------------------------------------------------

/// A brass orrery: chassis ring with degree scale and mounting screws,
/// sun boss at centre, strutted arms carrying pivot gears out to planet
/// discs on hairline orbits — one planet ringed, one arm in accent.
fn orrery(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = rng.uniform_f32(282.0, 318.0);
    let cy = rng.uniform_f32(282.0, 318.0);
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.45), 0.6);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    // night wash behind the mechanism (two discs = slight gradient)
    fill_circle(&mut pm, s2(cx), s2(cy), s2(268.0), &solid_a(pal.ink, 0.032));
    fill_circle(&mut pm, s2(cx), s2(cy), s2(202.0), &solid_a(pal.ink, 0.038));

    // chassis ring + degree scale
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(266.0), s2(2.6), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(250.0), s2(1.0), &faint);
    let a0 = rng.uniform_f32(0.0, TAU);
    for i in 0..144usize {
        let a = a0 + TAU * i as f32 / 144.0;
        let l = if i % 12 == 0 { 13.0 } else if i % 6 == 0 { 8.0 } else { 4.0 };
        line(
            &mut pm,
            s2(cx + (250.0 - l) * a.cos()),
            s2(cy + (250.0 - l) * a.sin()),
            s2(cx + 250.0 * a.cos()),
            s2(cy + 250.0 * a.sin()),
            s2(1.0),
            &ink,
        );
    }
    // mounting screws on the chassis
    for k in 0..4usize {
        let a = PI / 4.0 + k as f32 * PI / 2.0;
        let (sx, sy) = (cx + 258.0 * a.cos(), cy + 258.0 * a.sin());
        stroke_circle(&mut pm, s2(sx), s2(sy), s2(4.2), s2(1.1), &ink);
        line(&mut pm, s2(sx - 2.6), s2(sy - 2.6), s2(sx + 2.6), s2(sy + 2.6), s2(0.9), &ink);
    }
    // faint cross-hair diameters (engineering plate)
    let ch = rng.uniform_f32(0.0, PI);
    for k in 0..2usize {
        let a = ch + k as f32 * PI / 2.0;
        dashed_line(
            &mut pm,
            cx + 238.0 * a.cos(),
            cy + 238.0 * a.sin(),
            cx - 238.0 * a.cos(),
            cy - 238.0 * a.sin(),
            7.0,
            0.8,
            &ghost,
        );
    }

    // planet arms: sun boss -> pivot gear -> secondary arm -> planet disc
    let count = rng.int(4, 7) as usize; // 4..=6 arms
    let acc = rng.below(count);
    let mut r = 62.0f32;
    let mut idx = 0usize;
    while r < 238.0 && idx < count {
        let a = rng.uniform_f32(0.0, TAU);
        let gear_r = rng.uniform_f32(7.0, 10.5);
        let arm2 = rng.uniform_f32(40.0, 68.0);
        let (px, py) = (cx + r * a.cos(), cy + r * a.sin());
        // hairline orbit the arm sweeps
        stroke_circle(&mut pm, s2(cx), s2(cy), s2(r), s2(0.9), &ghost);
        // primary arm with a strut pair
        line(&mut pm, s2(cx), s2(cy), s2(px), s2(py), s2(2.0), &ink);
        let na = a + PI / 2.0;
        for sgn in [-1.0f32, 1.0] {
            let mid = 0.45;
            line(
                &mut pm,
                s2(cx + (r * mid) * a.cos() + 7.0 * sgn * na.cos()),
                s2(cy + (r * mid) * a.sin() + 7.0 * sgn * na.sin()),
                s2(px + 5.0 * sgn * na.cos()),
                s2(py + 5.0 * sgn * na.sin()),
                s2(0.8),
                &faint,
            );
        }
        // pivot gear with teeth
        stroke_circle(&mut pm, s2(px), s2(py), s2(gear_r), s2(1.5), &ink);
        for k in 0..6usize {
            let ga = a + TAU * k as f32 / 6.0;
            line(
                &mut pm,
                s2(px + gear_r * ga.cos()),
                s2(py + gear_r * ga.sin()),
                s2(px + (gear_r + 2.8) * ga.cos()),
                s2(py + (gear_r + 2.8) * ga.sin()),
                s2(1.0),
                &ink,
            );
        }
        // secondary arm to the planet
        let a2 = a + rng.uniform_f32(0.7, 2.4);
        let (bx, by) = (px + arm2 * a2.cos(), py + arm2 * a2.sin());
        line(&mut pm, s2(px), s2(py), s2(bx), s2(by), s2(1.7), &ink);
        let pr = rng.uniform_f32(4.5, 8.0);
        fill_circle(&mut pm, s2(bx), s2(by), s2(pr), &ink);
        stroke_circle(&mut pm, s2(bx), s2(by), s2(pr + 4.0), s2(0.9), &faint);
        if idx == acc {
            // the ringed planet — the accent moment
            stroke_circle(&mut pm, s2(bx), s2(by), s2(pr + 9.5), s2(1.8), &accent);
            stroke_circle(&mut pm, s2(bx), s2(by), s2(pr + 13.5), s2(0.9), &accent);
        }
        r += rng.uniform_f32(40.0, 56.0);
        idx += 1;
    }

    // sun boss at centre
    fill_circle(&mut pm, s2(cx), s2(cy), s2(9.0), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(13.5), s2(1.6), &ink);
    for k in 0..8usize {
        let a = a0 + TAU * k as f32 / 8.0;
        line(
            &mut pm,
            s2(cx + 15.5 * a.cos()),
            s2(cy + 15.5 * a.sin()),
            s2(cx + 21.0 * a.cos()),
            s2(cy + 21.0 * a.sin()),
            s2(1.1),
            &ink,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 2. ORBIT NEST — ptolemaic deferent and epicycle construction
// ---------------------------------------------------------------------------

/// Ptolemy's machine: a nest of ghost deferents around an offset centre,
/// the main deferent carrying an epicycle whose travelling circle is
/// drawn at sampled stations; the retrograde path is ruled in ink, with
/// radius vectors to the equant, and the planet ringed in accent.
fn orbit_nest(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let ecx = 300.0 + rng.uniform_f32(-26.0, 26.0);
    let ecy = 300.0 + rng.uniform_f32(-26.0, 26.0);
    let rd = rng.uniform_f32(150.0, 184.0);
    let re = rng.uniform_f32(34.0, 56.0);
    let kk = rng.int(3, 6) as f32; // epicycle turns per circuit (3..=5)
    let ph = rng.uniform_f32(0.0, TAU);

    // night wash + the nest of deferents (six, crowding outward)
    fill_circle(&mut pm, s2(ecx), s2(ecy), s2(rd), &solid_a(pal.ink, 0.028));
    for i in 0..6usize {
        let rr = rd * (0.50 + 0.10 * i as f32);
        stroke_circle(&mut pm, s2(ecx), s2(ecy), s2(rr), s2(1.0), &ghost);
    }
    // main deferent
    stroke_circle(&mut pm, s2(ecx), s2(ecy), s2(rd), s2(2.0), &faint);

    let planet_at = |u: f32| -> (f32, f32) {
        let (ccx, ccy) = (ecx + rd * u.cos(), ecy + rd * u.sin());
        let aa = kk * u + ph;
        (ccx + re * aa.cos(), ccy + re * aa.sin())
    };

    // a companion planet rides a shallower nest (the ghost path)
    let re2 = re * rng.uniform_f32(0.55, 0.75);
    let kk2 = kk * rng.uniform_f32(0.4, 0.6);
    let ph2 = rng.uniform_f32(0.0, TAU);
    let mut path2: Vec<(f32, f32)> = Vec::new();
    for i in 0..=200usize {
        let u = TAU * i as f32 / 200.0;
        let (ccx, ccy) = (ecx + rd * u.cos(), ecy + rd * u.sin());
        let aa = kk2 * u + ph2;
        path2.push((ccx + re2 * aa.cos(), ccy + re2 * aa.sin()));
    }
    let dev2: Vec<(f32, f32)> = path2.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
    polyline(&mut pm, &dev2, s2(1.2), &ghost);

    // equant construction: dashed sight-lines to the epicycle stations
    let ns = 10usize;
    for j in 0..ns {
        let u = TAU * j as f32 / ns as f32;
        let (ccx, ccy) = (ecx + rd * u.cos(), ecy + rd * u.sin());
        dashed_line(&mut pm, ecx, ecy, ccx, ccy, 5.5, 1.0, &ghost);
    }

    // the retrograde path
    let np = 260usize;
    let mut path: Vec<(f32, f32)> = Vec::with_capacity(np + 1);
    for i in 0..=np {
        let u = TAU * i as f32 / np as f32;
        path.push(planet_at(u));
    }
    let dev: Vec<(f32, f32)> = path.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
    polyline(&mut pm, &dev, s2(2.4), &ink);

    // epicycle circles at the stations, with radius vectors to the planet
    for j in 0..ns {
        let u = TAU * j as f32 / ns as f32;
        let (ccx, ccy) = (ecx + rd * u.cos(), ecy + rd * u.sin());
        let (px, py) = planet_at(u);
        stroke_circle(&mut pm, s2(ccx), s2(ccy), s2(re), s2(1.4), &faint);
        line(&mut pm, s2(ccx), s2(ccy), s2(px), s2(py), s2(1.1), &ghost);
        fill_circle(&mut pm, s2(px), s2(py), s2(2.8), &ink);
    }

    // equant centre mark
    stroke_circle(&mut pm, s2(ecx), s2(ecy), s2(4.5), s2(1.2), &ink);
    line(&mut pm, s2(ecx - 9.0), s2(ecy), s2(ecx + 9.0), s2(ecy), s2(1.0), &ghost);
    line(&mut pm, s2(ecx), s2(ecy - 9.0), s2(ecx), s2(ecy + 9.0), s2(1.0), &ghost);

    // the planet at its station — ringed in accent
    let u_end = rng.uniform_f32(0.0, TAU);
    let (px, py) = planet_at(u_end);
    fill_circle(&mut pm, s2(px), s2(py), s2(4.2), &accent);
    stroke_circle(&mut pm, s2(px), s2(py), s2(9.0), s2(1.3), &accent);
    // trailing dashes on the path behind it
    let mut u = u_end - 0.10;
    let mut guard = 0;
    while u > u_end - 0.62 && guard < 8 {
        let (tx, ty) = planet_at(u);
        fill_circle(&mut pm, s2(tx), s2(ty), s2(2.0), &ghost);
        u -= 0.075;
        guard += 1;
    }
    pm
}

// ---------------------------------------------------------------------------
// 3. ANALEMMA — the solar figure of eight over a horizon band
// ---------------------------------------------------------------------------

/// The figure-of-eight of the sun photographed at one clock time through
/// the year: equation-of-time against declination, ruled over dashed hour
/// lines, month dots along the loop, a solar disc in accent at the top,
/// and a hatched horizon band with its scale below.
fn analemma(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (cx, cy) = (rng.uniform_f32(280.0, 320.0), rng.uniform_f32(258.0, 288.0));
    let ax = rng.uniform_f32(44.0, 60.0); // equation-of-time amplitude
    let dy = rng.uniform_f32(150.0, 178.0); // declination amplitude
    let tilt = rng.uniform_f32(-0.10, 0.10);

    // hour lines (the daily clock grid) + sky wash and field stars
    fill_rect(&mut pm, s2(60.0), s2(60.0), s2(480.0), s2(380.0), &solid_a(pal.ink, 0.022));
    for _ in 0..26 {
        let x = rng.uniform_f32(76.0, 524.0);
        let y = rng.uniform_f32(70.0, 430.0);
        fill_circle(
            &mut pm,
            s2(x),
            s2(y),
            s2(rng.uniform_f32(0.8, 1.9)),
            &solid_a(pal.ink, rng.uniform_f32(0.25, 0.6)),
        );
    }
    for j in 0..9usize {
        let y = 108.0 + 34.0 * j as f32;
        dashed_line(&mut pm, 96.0, y, 500.0, y, 9.0, 1.0, &ghost);
        line(&mut pm, s2(88.0), s2(y), s2(96.0), s2(y), s2(1.3), &ink);
        fill_circle(&mut pm, s2(504.0), s2(y), s2(1.6), &ghost);
    }

    // the analemma loop
    let curve = |u: f32| -> (f32, f32) {
        let x = ax * (0.72 * (u).sin() + (2.0 * u + 3.6).sin());
        let y = dy * (u + PI / 2.0).sin();
        (cx + x - tilt * y, cy - y)
    };
    let n = 220usize;
    let pts: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let (x, y) = curve(TAU * i as f32 / n as f32);
            (s2(x), s2(y))
        })
        .collect();
    polyline(&mut pm, &pts, s2(2.8), &ink);
    // inner echo loop (the previous year)
    let echo: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let (x, y) = curve(TAU * i as f32 / n as f32);
            let e = 0.86;
            (s2(cx + (x - cx) * e - tilt * (y - cy) * e), s2(cy + (y - cy) * e))
        })
        .collect();
    polyline(&mut pm, &echo, s2(1.1), &ghost);

    // month marks along the loop
    for k in 0..12usize {
        let u = TAU * k as f32 / 12.0;
        let (x, y) = curve(u);
        let outward = if k < 6 { -1.0 } else { 1.0 };
        line(
            &mut pm,
            s2(x),
            s2(y - outward * 6.0),
            s2(x),
            s2(y - outward * 14.0),
            s2(1.3),
            &ink,
        );
        fill_circle(&mut pm, s2(x + 8.0), s2(y - outward * 17.0), s2(1.8), &ghost);
    }

    // the sun at the top of the figure — accent
    let (sx, sy) = curve(-PI / 2.0);
    fill_circle(&mut pm, s2(sx), s2(sy - 26.0), s2(9.5), &accent);
    stroke_circle(&mut pm, s2(sx), s2(sy - 26.0), s2(14.5), s2(1.5), &ink);
    stroke_circle(&mut pm, s2(sx), s2(sy - 26.0), s2(19.5), s2(0.9), &ghost);
    for k in 0..10usize {
        let a = TAU * k as f32 / 10.0;
        line(
            &mut pm,
            s2(sx + 16.0 * a.cos()),
            s2(sy - 26.0 + 16.0 * a.sin()),
            s2(sx + 23.0 * a.cos()),
            s2(sy - 26.0 + 24.0 * a.sin()),
            s2(1.4),
            &ink,
        );
    }

    // altitude scale at the left
    line(&mut pm, s2(78.0), s2(96.0), s2(78.0), s2(420.0), s2(1.4), &ink);
    for j in 0..12usize {
        let y = 108.0 + 28.5 * j as f32;
        let l = if j % 3 == 0 { 8.0 } else { 4.5 };
        line(&mut pm, s2(78.0), s2(y), s2(78.0 - l), s2(y), s2(1.0), &ink);
    }

    // horizon band with hatch + scale
    let hy = 470.0;
    stroke_rect(&mut pm, s2(96.0), s2(hy), s2(404.0), s2(30.0), s2(1.8), &ink);
    for i in 0..52usize {
        let x = 100.0 + 396.0 * i as f32 / 51.0;
        line(&mut pm, s2(x), s2(hy + 27.0), s2(x - 8.0), s2(hy + 4.0), s2(1.0), &ghost);
    }
    line(&mut pm, s2(96.0), s2(hy + 40.0), s2(500.0), s2(hy + 40.0), s2(1.4), &ink);
    for i in 0..29usize {
        let x = 96.0 + 404.0 * i as f32 / 28.0;
        let l = if i % 7 == 0 { 9.0 } else { 4.5 };
        line(&mut pm, s2(x), s2(hy + 40.0), s2(x), s2(hy + 40.0 + l), s2(1.0), &ink);
        if i % 7 == 0 {
            fill_circle(&mut pm, s2(x + 9.0), s2(hy + 40.0), s2(1.4), &ghost);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 4. CONSTELLATION — star field with one linked figure
// ---------------------------------------------------------------------------

/// A sky fragment: dashed graticule, milky-way washes along a sweeping
/// band, a scatter of catalogue stars, and one linked figure — a random
/// walk of bright stars joined in ink with one accent nova, ringed by a
/// dashed IAU border, with catalogue index ticks and a magnitude legend.
fn constellation(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let ghost = solid_a(pal.muted, 0.5);
    let faint = solid_a(pal.ink, 0.35);
    let accent = solid(pal.accent);

    // graticule
    for i in 0..5usize {
        dashed_line(&mut pm, 118.0 + i as f32 * 91.0, 44.0, 118.0 + i as f32 * 91.0, 556.0, 12.0, 0.8, &ghost);
    }
    for j in 0..5usize {
        dashed_line(&mut pm, 44.0, 118.0 + j as f32 * 91.0, 556.0, 118.0 + j as f32 * 91.0, 12.0, 0.8, &ghost);
    }

    // milky way: overlapping translucent washes along a sweeping band
    let mw_phase = rng.uniform_f32(0.0, TAU);
    for i in 0..15usize {
        let t = i as f32 / 14.0;
        let x = 36.0 + t * 528.0;
        let y = (150.0 + 205.0 * (t * 2.6 + mw_phase).sin() + rng.uniform_f32(-22.0, 22.0)).clamp(70.0, 500.0);
        let r = rng.uniform_f32(44.0, 72.0);
        fill_circle(&mut pm, s2(x), s2(y), s2(r), &solid_a(pal.ink, rng.uniform_f32(0.03, 0.06)));
    }

    // star field
    for _ in 0..240 {
        let x = rng.uniform_f32(44.0, 556.0);
        let y = rng.uniform_f32(44.0, 556.0);
        let m = rng.f64();
        let r = 0.8 + 2.4 * (m * m) as f32;
        let c = if rng.bernoulli(0.3) { pal.muted } else { pal.ink };
        fill_circle(&mut pm, s2(x), s2(y), s2(r), &solid_a(c, rng.uniform_f32(0.3, 0.95)));
    }

    // the linked figure: a random walk of bright stars
    let n_fig = rng.int(8, 11) as usize;
    let mut fx = rng.uniform_f32(170.0, 250.0);
    let mut fy = rng.uniform_f32(270.0, 380.0);
    let mut dir = rng.uniform_f32(0.0, TAU);
    let mut fig: Vec<(f32, f32)> = Vec::new();
    for _ in 0..n_fig {
        fig.push((fx, fy));
        dir += rng.uniform_f32(-0.9, 0.9);
        let step = rng.uniform_f32(46.0, 92.0);
        fx = (fx + step * dir.cos()).clamp(90.0, 510.0);
        fy = (fy + step * dir.sin()).clamp(110.0, 470.0);
    }
    let fig_pts: Vec<(f32, f32)> = fig.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
    polyline(&mut pm, &fig_pts, s2(1.8), &ink);
    let acc = rng.below(n_fig);
    for (i, &(x, y)) in fig.iter().enumerate() {
        if i == acc {
            fill_circle(&mut pm, s2(x), s2(y), s2(4.4), &accent);
            stroke_circle(&mut pm, s2(x), s2(y), s2(7.6), s2(0.9), &ghost);
            spikes(&mut pm, x, y, 8.4, 17.0, 1.0, &accent);
        } else {
            fill_circle(&mut pm, s2(x), s2(y), s2(3.1), &ink);
        }
    }

    // dashed region borders around the figure (IAU-style)
    let (mut x0, mut y0, mut x1, mut y1) = (600.0f32, 600.0f32, 0.0f32, 0.0f32);
    for &(x, y) in &fig {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    x0 = (x0 - 38.0).max(56.0);
    y0 = (y0 - 38.0).max(66.0);
    x1 = (x1 + 38.0).min(548.0);
    y1 = (y1 + 38.0).min(490.0);
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    for i in 0..4usize {
        let (ax, ay) = corners[i];
        let (bx, by) = corners[(i + 1) % 4];
        dashed_line(&mut pm, ax, ay, bx, by, 8.0, 0.9, &ghost);
    }

    // catalogue index ticks, top-left
    for row in 0..3usize {
        for c in 0..7usize {
            let x = 74.0 + c as f32 * 9.0;
            let y = 66.0 + row as f32 * 9.0;
            line(&mut pm, s2(x), s2(y), s2(x + 5.0), s2(y), s2(1.4), &faint);
        }
    }
    // magnitude legend, bottom-left
    for i in 0..5usize {
        let x = 82.0 + i as f32 * 26.0;
        fill_circle(&mut pm, s2(x), s2(534.0), s2(1.2 + i as f32 * 0.6), &ink);
        line(&mut pm, s2(x), s2(542.0), s2(x), s2(547.0), s2(1.0), &ghost);
    }
    pm
}

// ---------------------------------------------------------------------------
// 5. PLANISPHERE — polar-stereographic star wedge
// ---------------------------------------------------------------------------

/// A polar-stereographic wedge chart: meridians fanning from a pole,
/// declination arcs crossing them, one lune hatched in engraving style,
/// stars scattered denser inside the wedge, an accent nova, and an RA
/// dot-scale riding the outer arc.
fn planisphere(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (px, py) = (300.0, 534.0);
    let fan = rng.uniform_f32(1.05, 1.45); // half-angle of the fan
    let nm = rng.int(9, 13) as usize; // meridian count
    let wedge_j = rng.below(nm.saturating_sub(1)); // the hatched lune

    // night wash above the pole
    fill_circle(&mut pm, s2(px), s2(py), s2(320.0), &solid_a(pal.ink, 0.028));

    // declination arcs (radii crowd toward the pole)
    let na = rng.int(6, 9) as usize;
    for i in 1..=na {
        let r = 70.0 + 360.0 * (i as f32 / na as f32).powf(1.35);
        let pts = arc_pts(px, py, r, -PI / 2.0 - fan, -PI / 2.0 + fan, 40);
        let paint = if i == na || i % 3 == 0 { &ink } else { &faint };
        polyline(&mut pm, &pts, s2(if i == na { 1.8 } else { 1.1 }), paint);
    }

    // meridians from the pole
    let mut angles: Vec<f32> = Vec::new();
    for i in 0..nm {
        let a = -PI / 2.0 - fan + 2.0 * fan * i as f32 / (nm as f32 - 1.0);
        angles.push(a);
        let pts: Vec<(f32, f32)> = (0..=30usize)
            .map(|k| (s2(px + 440.0 * a.cos() * k as f32 / 30.0), s2(py + 440.0 * a.sin() * k as f32 / 30.0)))
            .collect();
        draw_clipped(&mut pm, &pts, 1.1, &faint);
    }

    // the hatched lune (engraving fan hatch)
    let (a_lo, a_hi) = (angles[wedge_j], angles[wedge_j + 1]);
    for k in 0..16usize {
        let a = a_lo + (a_hi - a_lo) * k as f32 / 15.0;
        let pts: Vec<(f32, f32)> = (0..=8usize)
            .map(|m| {
                let r = 80.0 + 300.0 * m as f32 / 8.0;
                (s2(px + r * a.cos()), s2(py + r * a.sin()))
            })
            .collect();
        draw_clipped(&mut pm, &pts, 0.9, &ghost);
    }

    // stars: dense in the wedge, sparse elsewhere
    for _ in 0..170 {
        let (x, y, w_in) = if rng.bernoulli(0.62) {
            let a = a_lo + (a_hi - a_lo) * rng.f64() as f32;
            let r = 90.0 + 330.0 * rng.f64() as f32;
            (px + r * a.cos(), py + r * a.sin(), true)
        } else {
            let a = -PI / 2.0 - fan + 2.0 * fan * rng.f64() as f32;
            let r = 90.0 + 330.0 * rng.f64() as f32;
            (px + r * a.cos(), py + r * a.sin(), false)
        };
        if x < 44.0 || x > 556.0 || y < 40.0 || y > 556.0 {
            continue;
        }
        let m = rng.f64();
        let r = if w_in { 0.9 + 2.6 * (m * m) as f32 } else { 0.8 + 1.8 * m as f32 };
        let c = if rng.bernoulli(0.22) { pal.muted } else { pal.ink };
        fill_circle(&mut pm, s2(x), s2(y), s2(r), &solid_a(c, rng.uniform_f32(0.3, 0.95)));
    }

    // RA dot-scale riding the outer arc
    let r_out = 430.0;
    let pts = arc_pts(px, py, r_out, -PI / 2.0 - fan, -PI / 2.0 + fan, 48);
    polyline(&mut pm, &pts, s2(1.6), &ink);
    for k in 0..13usize {
        let a = -PI / 2.0 - fan + 2.0 * fan * k as f32 / 12.0;
        let (x, y) = (px + r_out * a.cos(), py + r_out * a.sin());
        if y < 52.0 || x < 40.0 || x > 560.0 {
            continue;
        }
        line(
            &mut pm,
            s2(x),
            s2(y),
            s2(px + (r_out + 9.0) * a.cos()),
            s2(py + (r_out + 9.0) * a.sin()),
            s2(1.2),
            &ink,
        );
        fill_circle(&mut pm, s2(x), s2(y), s2(1.7), &ghost);
    }

    // the nova inside the wedge — accent
    let na_ang = a_lo + (a_hi - a_lo) * rng.uniform_f32(0.3, 0.7);
    let na_r = 200.0 + 130.0 * rng.f64() as f32;
    let (nx, ny) = (px + na_r * na_ang.cos(), py + na_r * na_ang.sin());
    fill_circle(&mut pm, s2(nx), s2(ny), s2(3.6), &accent);
    stroke_circle(&mut pm, s2(nx), s2(ny), s2(7.0), s2(1.0), &ink);
    spikes(&mut pm, nx, ny, 8.5, 18.0, 1.1, &accent);

    // pole mark
    stroke_circle(&mut pm, s2(px), s2(py), s2(5.0), s2(1.4), &ink);
    fill_circle(&mut pm, s2(px), s2(py), s2(1.8), &ink);
    for k in 0..4usize {
        let a = TAU * k as f32 / 4.0;
        line(
            &mut pm,
            s2(px + 6.0 * a.cos()),
            s2(py + 6.0 * a.sin()),
            s2(px + 12.0 * a.cos()),
            s2(py + 12.0 * a.sin()),
            s2(1.0),
            &ink,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 6. LUNAR — libration phase stack
// ---------------------------------------------------------------------------

/// A stack of moon portraits down the plate: outline, meridian, and the
/// terminator ellipse of each phase, with hatching toward the lit side,
/// day ticks down the left margin, and one moon ringed in accent.
fn lunar(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let n = rng.int(8, 12) as usize; // 8..=11 moons
    let phase0 = rng.uniform_f32(0.0, TAU);
    let acc_idx = rng.below(n);
    let y_top = 96.0;
    let step = (500.0 - y_top) / n.max(1) as f32;
    let mut y = y_top + step * 0.5;

    // left margin rail (day scale) + right rail
    line(&mut pm, s2(84.0), s2(y_top - 8.0), s2(84.0), s2(508.0), s2(2.0), &ink);
    line(&mut pm, s2(516.0), s2(y_top - 8.0), s2(516.0), s2(508.0), s2(0.9), &faint);
    for j in 0..n {
        let yy = y_top + step * (j as f32 + 0.5);
        line(&mut pm, s2(516.0), s2(yy), s2(522.0), s2(yy), s2(1.0), &faint);
    }

    for i in 0..n {
        let r = rng.uniform_f32(30.0, 40.0);
        let cx = 300.0 + if i % 2 == 0 { rng.uniform_f32(-30.0, -8.0) } else { rng.uniform_f32(8.0, 30.0) };
        let ph = phase0 + TAU * i as f32 / n as f32;
        let b = r * ph.cos(); // terminator semi-axis (signed)
        // outline + meridian
        stroke_circle(&mut pm, s2(cx), s2(y), s2(r), s2(2.4), &ink);
        stroke_circle(&mut pm, s2(cx), s2(y), s2(r + 8.0), s2(0.9), &ghost);
        line(&mut pm, s2(cx), s2(y - r), s2(cx), s2(y + r), s2(0.9), &ghost);
        // terminator half-ellipse from pole to pole
        let term: Vec<(f32, f32)> = (0..=22usize)
            .map(|k| {
                let t = -1.0 + 2.0 * k as f32 / 22.0;
                (s2(cx + b * (1.0 - t * t).sqrt()), s2(y + r * t))
            })
            .collect();
        polyline(&mut pm, &term, s2(2.0), &ink);
        // hatch toward the lit side (crescents and gibbous alike)
        let lit_side = if b >= 0.0 { 1.0 } else { -1.0 };
        for h in 0..7usize {
            let t = -0.72 + 0.36 * h as f32;
            let xe = b * (1.0 - t * t).sqrt();
            let xg = r * (1.0 - t * t).sqrt() * lit_side;
            let x0 = if lit_side > 0.0 { xe.max(0.0) } else { xe.min(0.0) };
            line(
                &mut pm,
                s2(cx + x0),
                s2(y + r * t),
                s2(cx + xg),
                s2(y + r * t),
                s2(1.1),
                &faint,
            );
        }
        // day ticks and number dots at the left
        line(&mut pm, s2(84.0), s2(y), s2(96.0), s2(y), s2(1.4), &ink);
        for k in 0..=(i % 4) {
            fill_circle(&mut pm, s2(104.0), s2(y - 4.0 + 4.0 * k as f32), s2(1.2), &ghost);
        }
        // phase dot + connector at the right
        line(&mut pm, s2(cx + r + 5.0), s2(y), s2(cx + r + 26.0), s2(y), s2(0.9), &ghost);
        fill_circle(&mut pm, s2(cx + r + 32.0), s2(y), s2(2.0), &ghost);
        if i == acc_idx {
            stroke_circle(&mut pm, s2(cx), s2(y), s2(r + 8.0), s2(1.7), &accent);
            fill_circle(&mut pm, s2(cx + r + 16.0), s2(y), s2(2.4), &accent);
        }
        y += step;
    }

    // caption strip at the bottom: libration ticks
    line(&mut pm, s2(96.0), s2(540.0), s2(504.0), s2(540.0), s2(1.8), &ink);
    for i in 0..17usize {
        let x = 96.0 + 408.0 * i as f32 / 16.0;
        let l = if i % 4 == 0 { 10.0 } else { 5.0 };
        line(&mut pm, s2(x), s2(540.0), s2(x), s2(540.0 + l), s2(1.2), &ink);
        if i % 4 == 0 {
            fill_circle(&mut pm, s2(x + 8.0), s2(540.0), s2(1.4), &ghost);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 7. ECLIPSE — umbra cone geometry
// ---------------------------------------------------------------------------

/// Eclipse geometry: a limb-ticked sun, the intruding moon, tangent ray
/// pairs ruling the penumbra (dashed) and the hatched umbra cone that
/// lands on the earth disc; contact dots and an accent eclipse spot.
fn eclipse(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (sy, my, ey) = (300.0, 300.0 + rng.uniform_f32(-14.0, 14.0), 300.0);
    let (sx, mx, ex) = (
        140.0 + rng.uniform_f32(-14.0, 14.0),
        316.0 + rng.uniform_f32(-18.0, 18.0),
        496.0,
    );
    let (rs, rm, re) = (94.0, 40.0, 62.0);

    // background field stars
    for _ in 0..52 {
        let x = rng.uniform_f32(48.0, 552.0);
        let y = rng.uniform_f32(48.0, 552.0);
        if (y - 300.0).abs() < 90.0 {
            continue;
        }
        fill_circle(
            &mut pm,
            s2(x),
            s2(y),
            s2(rng.uniform_f32(0.8, 1.9)),
            &solid_a(pal.ink, rng.uniform_f32(0.3, 0.65)),
        );
    }

    // sun disc with limb ticks and faint wash
    fill_circle(&mut pm, s2(sx), s2(sy), s2(rs), &solid_a(pal.ink, 0.06));
    stroke_circle(&mut pm, s2(sx), s2(sy), s2(rs), s2(3.0), &ink);
    for k in 0..36usize {
        let a = TAU * k as f32 / 36.0;
        let l = if k % 4 == 0 { 12.0 } else { 6.0 };
        line(
            &mut pm,
            s2(sx + (rs + 4.0) * a.cos()),
            s2(sy + (rs + 4.0) * a.sin()),
            s2(sx + (rs + 4.0 + l) * a.cos()),
            s2(sy + (rs + 4.0 + l) * a.sin()),
            s2(1.3),
            &ink,
        );
    }
    // moon and earth discs
    stroke_circle(&mut pm, s2(mx), s2(my), s2(rm), s2(2.4), &ink);
    stroke_circle(&mut pm, s2(ex), s2(ey), s2(re), s2(2.8), &ink);
    for k in 0..28usize {
        let a = TAU * k as f32 / 20.0;
        line(
            &mut pm,
            s2(ex + (re + 4.0) * a.cos()),
            s2(ey + (re + 4.0) * a.sin()),
            s2(ex + (re + 9.0) * a.cos()),
            s2(ey + (re + 9.0) * a.sin()),
            s2(1.3),
            &ink,
        );
    }

    // tangent ray pairs: penumbra (outer, dashed) and umbra (inner, ruled)
    let mut pen = Vec::new();
    let mut umb = Vec::new();
    for (sa, sb) in [(-1.0f32, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let p0 = (sx + sa * rs, sy + sb * rs);
        let p1 = (mx + sb * rm * 0.9, my + sb * rm * 0.9);
        let dx = p1.0 - p0.0;
        let dy = p1.1 - p0.1;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let ux = (ex + 40.0 - p0.0) / len;
        let far = (p0.0 + dx * ux.max(1.0), p0.1 + dy * ux.max(1.0));
        let inward = sa != sb; // inner pair crosses -> umbra
        let pts = [p0, (p0.0 + dx, p0.1 + dy), far];
        if inward {
            umb.push(pts);
        } else {
            pen.push(pts);
        }
    }
    for p in &pen {
        dashed_line(&mut pm, p[0].0, p[0].1, p[2].0, p[2].1, 7.0, 1.5, &ghost);
        dashed_line(&mut pm, p[1].0, p[1].1, p[2].0, p[2].1, 7.0, 1.5, &ghost);
    }
    for p in &umb {
        line(&mut pm, s2(p[0].0), s2(p[0].1), s2(p[2].0), s2(p[2].1), s2(2.0), &faint);
        line(&mut pm, s2(p[1].0), s2(p[1].1), s2(p[2].0), s2(p[2].1), s2(2.0), &faint);
    }

    // the ray fan: light streaming from the solar limb; rays that meet
    // the moon terminate on its disc, the rest stream past the earth
    let phi = (my - sy).atan2(mx - sx);
    for k in -6i64..=6 {
        if k == 0 {
            continue;
        }
        let sa = phi + 0.10 * k as f32;
        let o0 = (sx + (rs + 2.0) * sa.cos(), sy + (rs + 2.0) * sa.sin());
        let ra = phi + 0.035 * k as f32;
        let (dx, dy) = (ra.cos(), ra.sin());
        // distance of the moon centre from this ray
        let vx = mx - o0.0;
        let vy = my - o0.1;
        let proj = vx * dx + vy * dy;
        let perp = (vx * dy - vy * dx).abs();
        if perp < rm + 2.0 && proj > 0.0 {
            // occluded: the ray dies on the moon disc
            let t_hit = (proj - (rm * rm - perp * perp).max(0.0).sqrt()).max(0.0);
            line(
                &mut pm,
                s2(o0.0),
                s2(o0.1),
                s2(o0.0 + dx * t_hit),
                s2(o0.1 + dy * t_hit),
                s2(1.1),
                &faint,
            );
        } else {
            // free stream: dashed to the far margin
            let t_far = ((ex + 60.0) - o0.0) / dx.max(0.05);
            dashed_line(
                &mut pm,
                o0.0,
                o0.1,
                o0.0 + dx * t_far,
                o0.1 + dy * t_far,
                11.0,
                1.1,
                &ghost,
            );
        }
    }

    // hatched umbra spot on the earth disc (between the inner pair)
    for h in 0..25usize {
        let t = h as f32 / 24.0;
        let y = ey - 20.0 + 40.0 * t;
        let half = 26.0 * (1.0 - (2.0 * t - 1.0).powi(2)).max(0.0).sqrt();
        line(
            &mut pm,
            s2(ex - half),
            s2(y),
            s2(ex + half),
            s2(y),
            s2(1.3),
            &ghost,
        );
    }
    // earth: meridian arcs inside the disc
    for k in 0..3usize {
        let rr = re * (0.30 + 0.24 * k as f32);
        let a1 = arc_pts(ex, ey, rr, PI * 0.55, PI * 1.45, 24);
        polyline(&mut pm, &a1, s2(0.9), &ghost);
    }
    // contact dots where the inner pair meets the earth
    for sgn in [-1.0f32, 1.0] {
        let cy2 = ey + sgn * 16.0;
        let half = (re * re - 16.0 * 16.0).max(0.0).sqrt();
        stroke_circle(&mut pm, s2(ex - half), s2(cy2), s2(2.6), s2(1.0), &ink);
        stroke_circle(&mut pm, s2(ex + half), s2(cy2), s2(2.6), s2(1.0), &ink);
    }
    // the eclipse spot — accent
    fill_circle(&mut pm, s2(ex), s2(ey), s2(5.0), &accent);
    stroke_circle(&mut pm, s2(ex), s2(ey), s2(9.5), s2(1.4), &accent);

    // construction axis + bottom scale
    dashed_line(&mut pm, sx, sy, ex, ey, 7.0, 1.0, &ghost);
    line(&mut pm, s2(64.0), s2(548.0), s2(536.0), s2(548.0), s2(1.8), &ink);
    for i in 0..13usize {
        let x = 64.0 + 472.0 * i as f32 / 12.0;
        let l = if i % 3 == 0 { 10.0 } else { 5.0 };
        line(&mut pm, s2(x), s2(548.0), s2(x), s2(548.0 + l), s2(1.2), &ink);
    }
    // sun surface: filament arcs inside the disc
    for k in 0..3usize {
        let rr = rs * (0.34 + 0.22 * k as f32);
        let a1 = arc_pts(sx, sy, rr, PI * 0.15, PI * 0.85, 22);
        polyline(&mut pm, &a1, s2(0.9), &ghost);
    }
    pm
}

// ---------------------------------------------------------------------------
// 8. COMET — perihelion swing with growing tail vectors
// ---------------------------------------------------------------------------

/// A comet on its eccentric track: the ruled ellipse with the sun at one
/// focus (accent, corona-ticked), equal-time marks along the orbit, and
/// anti-solar tail vectors that flare near perihelion — the longest one
/// in accent, with a dashed trail of past positions.
fn comet(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (scx, scy) = (300.0 + rng.uniform_f32(-20.0, 20.0), 300.0 + rng.uniform_f32(-20.0, 20.0));
    let rot = rng.uniform_f32(0.0, PI);
    let a = rng.uniform_f32(238.0, 276.0);
    let b = a * rng.uniform_f32(0.70, 0.84);
    let c = (a * a - b * b).sqrt().max(1.0);
    // sun at the right-hand focus of the rotated ellipse
    let (ux, uy) = (rot.cos(), rot.sin());
    let (sunx, suny) = (scx + c * ux, scy + c * uy);

    // the orbit ellipse
    let pts = ell_pts(scx, scy, a, b, rot, 96);
    polyline(&mut pm, &pts, s2(2.2), &faint);
    // perihelion/aphelion reference arcs around the sun
    for rr in [92.0f32, 158.0] {
        let a1 = arc_pts(sunx, suny, rr, rot - 2.2, rot + 0.9, 26);
        polyline(&mut pm, &a1, s2(0.9), &ghost);
    }

    // the sun at focus — accent with corona ticks
    fill_circle(&mut pm, s2(sunx), s2(suny), s2(11.0), &accent);
    stroke_circle(&mut pm, s2(sunx), s2(suny), s2(16.0), s2(1.5), &ink);
    for k in 0..12usize {
        let an = TAU * k as f32 / 12.0;
        line(
            &mut pm,
            s2(sunx + 18.0 * an.cos()),
            s2(suny + 18.0 * an.sin()),
            s2(sunx + 25.0 * an.cos()),
            s2(suny + 25.0 * an.sin()),
            s2(1.0),
            &ink,
        );
    }

    // sample the orbit in eccentric anomaly; tails grow near perihelion
    let pos = |e: f32| -> (f32, f32) {
        let (x, y) = (a * e.cos(), b * e.sin());
        (scx + x * rot.cos() - y * rot.sin(), scy + x * rot.sin() + y * rot.cos())
    };
    let nt = 20usize;
    let mut tail_len: Vec<f32> = Vec::new();
    let mut poss: Vec<(f32, f32)> = Vec::new();
    for i in 0..nt {
        let e = TAU * i as f32 / nt as f32;
        let p = pos(e);
        poss.push(p);
        let d = ((p.0 - sunx).powi(2) + (p.1 - suny).powi(2)).sqrt().max(1.0);
        let l = 16.0 + 92.0 * (200.0 / d).min(1.4).powi(2);
        tail_len.push(l);
    }
    // draw tails anti-sunward with forked tips
    for (i, &p) in poss.iter().enumerate() {
        let d = ((p.0 - sunx).powi(2) + (p.1 - suny).powi(2)).sqrt().max(1.0);
        let (dx, dy) = ((p.0 - sunx) / d, (p.1 - suny) / d);
        let l = tail_len[i];
        let is_acc = i == nt / 2 && l > 80.0;
        let paint = if is_acc { &accent } else { &ink };
        let w = if is_acc { 2.6 } else { 1.8 };
        line(
            &mut pm,
            s2(p.0),
            s2(p.1),
            s2(p.0 - dx * l),
            s2(p.1 - dy * l),
            s2(w),
            paint,
        );
        let (nx, ny) = (-dy, dx);
        line(
            &mut pm,
            s2(p.0 - dx * l * 0.7 + nx * 5.0),
            s2(p.1 - dy * l * 0.7 + ny * 5.0),
            s2(p.0 - dx * l),
            s2(p.1 - dy * l),
            s2(w * 0.7),
            paint,
        );
        line(
            &mut pm,
            s2(p.0 - dx * l * 0.7 - nx * 5.0),
            s2(p.1 - dy * l * 0.7 - ny * 5.0),
            s2(p.0 - dx * l),
            s2(p.1 - dy * l),
            s2(w * 0.7),
            paint,
        );
        // equal-time tick on the orbit
        let ta = d.atan2(p.0 - sunx);
        line(
            &mut pm,
            s2(p.0 + 4.0 * ta.cos()),
            s2(p.1 + 4.0 * ta.sin()),
            s2(p.0 + 10.0 * ta.cos()),
            s2(p.1 + 10.0 * ta.sin()),
            s2(1.3),
            &ghost,
        );
    }

    // the comet head with its dashed trail
    let head_e = rng.uniform_f32(0.0, TAU);
    let (hx, hy) = pos(head_e);
    let mut e = head_e - 0.08;
    let mut guard = 0;
    while e > head_e - 0.55 && guard < 7 {
        let (tx, ty) = pos(e);
        fill_circle(&mut pm, s2(tx), s2(ty), s2(1.7), &ghost);
        e -= 0.08;
        guard += 1;
    }
    fill_circle(&mut pm, s2(hx), s2(hy), s2(4.4), &ink);
    stroke_circle(&mut pm, s2(hx), s2(hy), s2(8.0), s2(1.1), &ink);

    // perihelion / aphelion marks on the major axis
    for sgn in [-1.0f32, 1.0] {
        let (mx2, my2) = (scx + a * sgn * ux, scy + a * sgn * uy);
        stroke_circle(&mut pm, s2(mx2), s2(my2), s2(2.8), s2(1.0), &ink);
        line(
            &mut pm,
            s2(mx2),
            s2(my2),
            s2(sunx),
            s2(suny),
            s2(0.8),
            &ghost,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 9. ZODIAC DIAL — house sector dial with abstract glyphs
// ---------------------------------------------------------------------------

/// A zodiac dial: rim ring with degree scale, twelve sector dividers, one
/// house cross-hatched in accent, abstract glyph geometry in every band
/// (twelve distinct marks rotated outward), and a spoked hub at centre.
fn zodiac_dial(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (cx, cy) = (300.0, 300.0);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(238.0), &solid_a(pal.ink, 0.04));

    // rings + degree scale
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(232.0), s2(2.8), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(196.0), s2(1.0), &faint);
    let a0 = rng.uniform_f32(0.0, TAU);
    for i in 0..96usize {
        let a = a0 + TAU * i as f32 / 96.0;
        let l = if i % 8 == 0 { 14.0 } else if i % 4 == 0 { 9.0 } else { 5.0 };
        line(
            &mut pm,
            s2(cx + (232.0 - l) * a.cos()),
            s2(cy + (232.0 - l) * a.sin()),
            s2(cx + 232.0 * a.cos()),
            s2(cy + 232.0 * a.sin()),
            s2(1.1),
            &ink,
        );
    }
    // sector dividers
    for i in 0..12usize {
        let a = a0 + TAU * i as f32 / 12.0;
        line(
            &mut pm,
            s2(cx + 56.0 * a.cos()),
            s2(cy + 56.0 * a.sin()),
            s2(cx + 196.0 * a.cos()),
            s2(cy + 196.0 * a.sin()),
            s2(1.1),
            &faint,
        );
    }
    // the ascending house: accent cross-hatch
    let acc = rng.below(12);
    for k in 0..=40usize {
        let f = k as f32 / 40.0;
        let a = a0 + TAU * (acc as f32 + f) / 12.0;
        line(
            &mut pm,
            s2(cx + 58.0 * a.cos()),
            s2(cy + 58.0 * a.sin()),
            s2(cx + 194.0 * a.cos()),
            s2(cy + 194.0 * a.sin()),
            s2(1.6),
            &solid_a(pal.accent, 0.5),
        );
    }
    // heavier dividers flanking the accent sector
    for i in [(acc + 11) % 12, acc] {
        let a = a0 + TAU * i as f32 / 12.0;
        line(
            &mut pm,
            s2(cx + 56.0 * a.cos()),
            s2(cy + 56.0 * a.sin()),
            s2(cx + 196.0 * a.cos()),
            s2(cy + 196.0 * a.sin()),
            s2(2.4),
            &ink,
        );
    }

    // abstract house glyphs — twelve distinct geometries, rotated outward
    let perm = rng.sample_indices(12, 12);
    for i in 0..12usize {
        let beta = a0 + TAU * (i as f32 + 0.5) / 12.0;
        let (gx, gy) = (cx + 128.0 * beta.cos(), cy + 128.0 * beta.sin());
        let (ux, uy) = (beta.cos(), beta.sin());
        let (vx, vy) = (-beta.sin(), beta.cos());
        let g = |lx: f32, ly: f32| (s2(gx + lx * ux + ly * vx), s2(gy + lx * uy + ly * vy));
        let w = 1.6f32;
        match perm[i] {
            0 => {
                fill_circle(&mut pm, g(0.0, -9.0).0, g(0.0, -9.0).1, s2(2.0), &ink);
                fill_circle(&mut pm, g(8.0, 7.0).0, g(8.0, 7.0).1, s2(2.0), &ink);
                fill_circle(&mut pm, g(-8.0, 7.0).0, g(-8.0, 7.0).1, s2(2.0), &ink);
            }
            1 => {
                stroke_circle(&mut pm, s2(gx), s2(gy), s2(6.5), s2(w), &ink);
                fill_circle(&mut pm, s2(gx), s2(gy), s2(1.6), &ink);
            }
            2 => {
                let (a1, b1) = g(-9.0, -4.0);
                let (a2, b2) = g(9.0, -4.0);
                line(&mut pm, a1, b1, a2, b2, s2(w), &ink);
                let (a1, b1) = g(-9.0, 4.0);
                let (a2, b2) = g(9.0, 4.0);
                line(&mut pm, a1, b1, a2, b2, s2(w), &ink);
            }
            3 => {
                let pts = [g(0.0, -10.0), g(8.0, 0.0), g(0.0, 10.0), g(-8.0, 0.0), g(0.0, -10.0)];
                polyline(&mut pm, &pts, s2(w), &ink);
            }
            4 => {
                fill_circle(&mut pm, g(0.0, -6.0).0, g(0.0, -6.0).1, s2(2.2), &ink);
                let mut apts = Vec::new();
                for k in 0..=16usize {
                    let a = beta + PI - 1.2 + 2.4 * k as f32 / 16.0;
                    apts.push((s2(gx + 9.0 * a.cos()), s2(gy + 9.0 * a.sin())));
                }
                polyline(&mut pm, &apts, s2(1.2), &ink);
            }
            5 => {
                let (a1, b1) = g(-9.0, 0.0);
                let (a2, b2) = g(9.0, 0.0);
                line(&mut pm, a1, b1, a2, b2, s2(w), &ink);
                let (a1, b1) = g(0.0, -9.0);
                let (a2, b2) = g(0.0, 9.0);
                line(&mut pm, a1, b1, a2, b2, s2(w), &ink);
            }
            6 => {
                let pts = [g(-9.0, 4.0), g(-3.0, -5.0), g(3.0, 4.0), g(9.0, -5.0)];
                polyline(&mut pm, &pts, s2(w), &ink);
            }
            7 => {
                stroke_circle(&mut pm, s2(gx), s2(gy), s2(7.0), s2(w), &ink);
                let (a1, b1) = g(0.0, -12.0);
                let (a2, b2) = g(0.0, 12.0);
                line(&mut pm, a1, b1, a2, b2, s2(w), &ink);
            }
            8 => {
                fill_circle(&mut pm, g(-5.0, 0.0).0, g(-5.0, 0.0).1, s2(2.2), &ink);
                fill_circle(&mut pm, g(5.0, 0.0).0, g(5.0, 0.0).1, s2(2.2), &ink);
                let (a1, b1) = g(-7.0, 8.0);
                let (a2, b2) = g(7.0, 8.0);
                line(&mut pm, a1, b1, a2, b2, s2(w), &ink);
            }
            9 => {
                let mut apts = Vec::new();
                for k in 0..=10usize {
                    let a = beta + PI / 2.0 - 1.4 + 2.8 * k as f32 / 10.0;
                    apts.push((s2(gx + 9.0 * a.cos()), s2(gy + 9.0 * a.sin())));
                }
                polyline(&mut pm, &apts, s2(w), &ink);
                let (f0, f1) = (apts[0], apts[apts.len() - 1]);
                line(&mut pm, f0.0, f0.1, f1.0, f1.1, s2(w), &ink);
            }
            10 => {
                for k in 0..5usize {
                    let a = beta + PI / 2.0 + 0.5 + (PI - 1.0) * k as f32 / 4.0;
                    let p0 = (s2(gx + 9.0 * a.cos()), s2(gy + 9.0 * a.sin()));
                    let a2 = a + 0.22;
                    let p1 = (s2(gx + 9.0 * a2.cos()), s2(gy + 9.0 * a2.sin()));
                    line(&mut pm, p0.0, p0.1, p1.0, p1.1, s2(w), &ink);
                }
            }
            _ => {
                let pts = [g(-6.0, -6.0), g(6.0, -6.0), g(6.0, 6.0), g(-6.0, 6.0), g(-6.0, -6.0)];
                polyline(&mut pm, &pts, s2(w), &ink);
            }
        }
        // sector index dot
        let (dx0, dy0) = g(0.0, 22.0);
        fill_circle(&mut pm, dx0, dy0, s2(1.3), &ghost);
    }

    // spoked hub
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(52.0), s2(2.6), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(45.0), s2(1.0), &faint);
    for k in 0..8usize {
        let a = a0 + TAU * k as f32 / 8.0;
        line(
            &mut pm,
            s2(cx + 10.0 * a.cos()),
            s2(cy + 10.0 * a.sin()),
            s2(cx + 45.0 * a.cos()),
            s2(cy + 45.0 * a.sin()),
            s2(1.4),
            &ghost,
        );
    }
    fill_circle(&mut pm, s2(cx), s2(cy), s2(4.0), &accent);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(8.5), s2(1.3), &ink);

    // cardinal diamonds outside the rim
    for k in 0..4usize {
        let a = a0 + TAU * k as f32 / 4.0;
        let (dx0, dy0) = (cx + 245.0 * a.cos(), cy + 245.0 * a.sin());
        let pts = [
            (s2(dx0), s2(dy0 - 5.0)),
            (s2(dx0 + 5.0), s2(dy0)),
            (s2(dx0), s2(dy0 + 5.0)),
            (s2(dx0 - 5.0), s2(dy0)),
            (s2(dx0), s2(dy0 - 5.0)),
        ];
        polyline(&mut pm, &pts, s2(1.4), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 10. RETE — astrolabe pointer crown
// ---------------------------------------------------------------------------

/// The rete layer alone: a mater ring with hour ticks, the central band,
/// a dashed offset ecliptic circle carrying twelve degree dots and one
/// gold Regulus, and a crown of tapered star pointers — kite struts
/// with tie barbs and circled tips, one pointer accented.
fn rete(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (cx, cy) = (300.0, 300.0);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(252.0), &solid_a(pal.ink, 0.035));

    // mater ring + hour ticks
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(252.0), s2(2.8), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(234.0), s2(1.0), &faint);
    let a0 = rng.uniform_f32(0.0, TAU);
    for i in 0..96usize {
        let a = a0 + TAU * i as f32 / 96.0;
        let l = if i % 8 == 0 { 12.0 } else if i % 4 == 0 { 8.0 } else { 4.0 };
        line(
            &mut pm,
            s2(cx + (234.0 - l) * a.cos()),
            s2(cy + (234.0 - l) * a.sin()),
            s2(cx + 234.0 * a.cos()),
            s2(cy + 234.0 * a.sin()),
            s2(1.0),
            &ink,
        );
    }

    // the central band across the disc
    for sgn in [-1.0f32, 1.0] {
        let y = cy + sgn * 16.0;
        let half = (252.0f32 * 252.0 - 16.0 * 16.0).sqrt();
        line(&mut pm, s2(cx - half), s2(y), s2(cx + half), s2(y), s2(1.6), &ink);
    }
    for i in 0..17usize {
        let x = cx - 240.0 + 480.0 * i as f32 / 16.0;
        line(&mut pm, s2(x), s2(cy - 16.0), s2(x), s2(cy + 16.0), s2(0.8), &ghost);
    }

    // the ecliptic: dashed offset circle with degree dots + Regulus
    let (ex, ey) = (cx + rng.uniform_f32(-46.0, 46.0), cy + rng.uniform_f32(-38.0, 38.0));
    let er = rng.uniform_f32(122.0, 148.0);
    dashed_circle(&mut pm, ex, ey, er, 26, 1.0, &ghost);
    let reg = rng.below(12);
    for k in 0..12usize {
        let a = rng.uniform_f32(0.0, TAU) + TAU * k as f32 / 12.0;
        let (x, y) = (ex + er * a.cos(), ey + er * a.sin());
        if k == reg {
            // Regulus — the accent star on the ecliptic
            fill_circle(&mut pm, s2(x), s2(y), s2(3.4), &accent);
            spikes(&mut pm, x, y, 5.0, 12.0, 1.0, &accent);
            stroke_circle(&mut pm, s2(x), s2(y), s2(6.5), s2(0.9), &ink);
        } else {
            fill_circle(&mut pm, s2(x), s2(y), s2(1.8), &ink);
        }
    }

    // crown of tapered star pointers
    let np = rng.int(8, 13) as usize; // 8..=12 pointers
    let acc_p = rng.below(np);
    let off = rng.uniform_f32(0.0, TAU);
    for i in 0..np {
        let a = off + TAU * i as f32 / np as f32;
        let (ux, uy) = (a.cos(), a.sin());
        let (vx, vy) = (-uy, ux);
        let (bx, by) = (cx + 116.0 * ux, cy + 116.0 * uy);
        let (tx, ty) = (cx + 206.0 * ux, cy + 206.0 * uy);
        let paint = if i == acc_p { &accent } else { &ink };
        let w = if i == acc_p { 1.8 } else { 1.3 };
        // kite struts
        for sgn in [-1.0f32, 1.0] {
            line(
                &mut pm,
                s2(bx + 5.0 * sgn * vx),
                s2(by + 5.0 * sgn * vy),
                s2(tx),
                s2(ty),
                s2(w),
                paint,
            );
        }
        // base bar + tie barb across the struts
        line(
            &mut pm,
            s2(bx - 5.0 * vx),
            s2(by - 5.0 * vy),
            s2(bx + 5.0 * vx),
            s2(by + 5.0 * vy),
            s2(w),
            paint,
        );
        let (mx2, my2) = (cx + 168.0 * ux, cy + 168.0 * uy);
        line(
            &mut pm,
            s2(mx2 - 5.5 * vx),
            s2(my2 - 5.5 * vy),
            s2(mx2 + 5.5 * vx),
            s2(my2 + 5.5 * vy),
            s2(0.9),
            paint,
        );
        // circled tip
        stroke_circle(&mut pm, s2(tx), s2(ty), s2(3.4), s2(1.1), &ink);
    }

    // hub
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(14.0), s2(2.0), &ink);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(3.4), &ink);
    for k in 0..4usize {
        let a = TAU * k as f32 / 4.0;
        line(
            &mut pm,
            s2(cx + 16.0 * a.cos()),
            s2(cy + 16.0 * a.sin()),
            s2(cx + 23.0 * a.cos()),
            s2(cy + 23.0 * a.sin()),
            s2(1.0),
            &ink,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 11. EPHEMERIS — table fragment with decimal rows
// ---------------------------------------------------------------------------

/// An ephemeris fragment: ruled frame and column rules, a hatched header
/// band, thirteen daily rows of dot-cluster decimals, day tallies in the
/// margin — and one row underlined in accent.
fn ephemeris(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (fx, fy, fw, fh) = (72.0, 86.0, 456.0, 434.0);
    let rows = rng.int(13, 17) as usize; // 13..=16 rows
    let cols = rng.int(5, 8) as usize; // 5..=7 columns
    let day_w = 62.0;
    let cw = (fw - day_w) / cols as f32;
    let rh = fh / rows as f32;
    let acc_row = rng.below(rows);

    // frame + header band
    stroke_rect(&mut pm, s2(fx), s2(fy), s2(fw), s2(fh), s2(2.4), &ink);
    for i in 0..22usize {
        let x = fx + 3.0 + (fw - 6.0) * i as f32 / 21.0;
        line(&mut pm, s2(x), s2(fy + 4.0), s2(x - 6.0), s2(fy + 24.0), s2(0.8), &ghost);
    }
    line(&mut pm, s2(fx), s2(fy + 28.0), s2(fx + fw), s2(fy + 28.0), s2(1.8), &ink);
    // column headers: tick + dot per column
    for c in 0..=cols {
        let x = fx + day_w + cw * c as f32;
        line(&mut pm, s2(x), s2(fy + 6.0), s2(x), s2(fy + 22.0), s2(1.1), &ink);
        if c < cols {
            fill_circle(&mut pm, s2(x + cw * 0.5), s2(fy + 14.0), s2(1.5), &ghost);
        }
    }

    // column rules + row rules
    for c in 1..=cols {
        let x = fx + day_w + cw * c as f32;
        line(&mut pm, s2(x), s2(fy + 28.0), s2(x), s2(fy + fh), s2(0.8), &faint);
    }
    for r in 1..rows {
        let y = fy + 28.0 + (fh - 28.0) * r as f32 / rows as f32;
        line(&mut pm, s2(fx), s2(y), s2(fx + fw), s2(y), s2(0.8), &faint);
    }

    // daily rows: dot-cluster decimals
    for r in 0..rows {
        let y_top = fy + 28.0 + (fh - 28.0) * r as f32 / rows as f32;
        let yc = y_top + rh * 0.5;
        // day column: tick + tally dots
        line(&mut pm, s2(fx + 6.0), s2(yc), s2(fx + 18.0), s2(yc), s2(1.4), &ink);
        for k in 0..=(r % 5) {
            fill_circle(&mut pm, s2(fx + 30.0), s2(yc - 8.0 + 4.0 * k as f32), s2(1.1), &ghost);
        }
        for c in 0..cols {
            let x0 = fx + day_w + cw * c as f32;
            let is_acc = r == acc_row;
            let paint = if is_acc { &accent } else { &ink };
            let nd = 3 + rng.below(4);
            for d in 0..nd {
                let lx = x0 + 7.0 + 7.5 * (d % 3) as f32 + rng.uniform_f32(-1.2, 1.2);
                let ly = yc - 6.0 + 6.5 * (d / 3) as f32 + rng.uniform_f32(-1.0, 1.0);
                fill_circle(&mut pm, s2(lx), s2(ly), s2(1.5), paint);
            }
            // the decimal bar (a leading digit overline)
            line(
                &mut pm,
                s2(x0 + 6.0),
                s2(yc - 10.0),
                s2(x0 + 6.0 + 10.0 + 5.0 * (nd % 3) as f32),
                s2(yc - 10.0),
                s2(1.0),
                paint,
            );
        }
        if r == acc_row {
            line(
                &mut pm,
                s2(fx + 4.0),
                s2(y_top + rh - 4.0),
                s2(fx + fw - 4.0),
                s2(y_top + rh - 4.0),
                s2(1.6),
                &accent,
            );
        }
    }

    // date scale down the left margin
    for r in 0..rows {
        let y_top = fy + 28.0 + (fh - 28.0) * r as f32 / rows as f32;
        let yc = y_top + rh * 0.5;
        line(&mut pm, s2(fx - 8.0), s2(yc), s2(fx), s2(yc), s2(1.0), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 12. PULSAR — spike train with nulls and a glitch
// ---------------------------------------------------------------------------

/// A pulsar strip chart: jittery baseline, a periodic train of spikes
/// with exponential decay tails, a null gap bracketed below, numbered
/// pulse dots above every fourth spike — and one giant glitch flare
/// in accent.
fn pulsar(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let base = 348.0;
    let period = rng.uniform_f32(16.0, 23.0);
    let x0 = 62.0;
    let x1 = 542.0;
    let n_sp = ((x1 - x0) / period) as usize;
    let gap_at = 6 + rng.below(n_sp.saturating_sub(12)).max(1);
    let gap_n = 4 + rng.below(4);
    let glitch = 3 + rng.below(n_sp.saturating_sub(3).max(1));

    // faint grid behind the chart
    for j in 0..5usize {
        let y = 140.0 + 52.0 * j as f32;
        dashed_line(&mut pm, x0 - 6.0, y, x1 + 6.0, y, 10.0, 0.7, &ghost);
    }

    // the baseline with receiver noise
    let noise: Vec<(f32, f32)> = (0..=110usize)
        .map(|i| {
            let x = x0 + (x1 - x0) * i as f32 / 110.0;
            (s2(x), s2(base + rng.uniform_f32(-2.4, 2.4)))
        })
        .collect();
    polyline(&mut pm, &noise, s2(1.0), &faint);

    // the spike train
    for i in 0..n_sp {
        let x = x0 + period * i as f32 + rng.uniform_f32(-1.5, 1.5);
        if i >= gap_at && i < gap_at + gap_n {
            continue; // the null
        }
        let glitchy = i == glitch;
        let h = if glitchy {
            218.0 + rng.uniform_f32(0.0, 40.0)
        } else {
            86.0 + rng.uniform_f32(0.0, 96.0)
        };
        let paint = if glitchy { &accent } else { &ink };
        // sharp rise
        line(&mut pm, s2(x), s2(base), s2(x), s2(base - h), s2(if glitchy { 2.2 } else { 1.6 }), paint);
        // exponential decay tail
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for k in 0..=10usize {
            let t = k as f32 / 10.0;
            pts.push((s2(x + period * 0.55 * t), s2(base - h * (-(4.0 * t)).exp())));
        }
        polyline(&mut pm, &pts, s2(1.1), paint);
        // numbered pulses: dot + tick above every fourth
        if i % 4 == 0 {
            fill_circle(&mut pm, s2(x), s2(base - h - 16.0), s2(1.8), &ink);
            line(&mut pm, s2(x), s2(base - h - 22.0), s2(x), s2(base - h - 30.0), s2(1.0), &ink);
            fill_circle(&mut pm, s2(x + 7.0), s2(base - h - 26.0), s2(1.1), &ghost);
        }
        if glitchy {
            // flare side-ticks on the glitch
            for sgn in [-1.0f32, 1.0] {
                line(
                    &mut pm,
                    s2(x + sgn * 8.0),
                    s2(base - h - 6.0),
                    s2(x + sgn * 20.0),
                    s2(base - h - 14.0),
                    s2(1.4),
                    &accent,
                );
            }
            stroke_circle(&mut pm, s2(x), s2(base - h - 26.0), s2(6.0), s2(1.3), &accent);
        }
    }

    // bracket under the null gap
    let gx0 = x0 + period * gap_at as f32 - period * 0.35;
    let gx1 = x0 + period * (gap_at + gap_n) as f32 - period * 0.35;
    dashed_line(&mut pm, gx0, base + 26.0, gx1, base + 26.0, 5.0, 1.1, &ink);
    line(&mut pm, s2(gx0), s2(base + 18.0), s2(gx0), s2(base + 34.0), s2(1.2), &ink);
    line(&mut pm, s2(gx1), s2(base + 18.0), s2(gx1), s2(base + 34.0), s2(1.2), &ink);
    for k in 0..3usize {
        fill_circle(&mut pm, s2(gx0 + (gx1 - gx0) * (k as f32 + 0.5) / 3.0), s2(base + 20.0), s2(1.3), &ghost);
    }

    // time axis + ticks
    line(&mut pm, s2(x0 - 6.0), s2(base + 52.0), s2(x1 + 6.0), s2(base + 52.0), s2(1.8), &ink);
    for i in 0..=16usize {
        let x = x0 - 6.0 + (x1 - x0 + 12.0) * i as f32 / 16.0;
        let l = if i % 4 == 0 { 9.0 } else { 4.5 };
        line(&mut pm, s2(x), s2(base + 52.0), s2(x), s2(base + 52.0 + l), s2(1.0), &ink);
    }
    // flux scale at the left
    line(&mut pm, s2(x0 - 12.0), s2(140.0), s2(x0 - 12.0), s2(base), s2(1.4), &ink);
    for j in 0..6usize {
        let y = 140.0 + (base - 140.0) * j as f32 / 5.0;
        line(&mut pm, s2(x0 - 18.0), s2(y), s2(x0 - 12.0), s2(y), s2(1.0), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 13. GALACTIC — barred spiral with HII knots and dust lanes
// ---------------------------------------------------------------------------

/// A galaxy chart: nucleus washes and a ruled central bar, two or three
/// logarithmic arms with inner-edge companions and dashed dust lanes,
/// HII knots ringed along the arms — one of them the accent region —
/// under a reference circle with tick scale.
fn galactic(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (cx, cy) = (300.0 + rng.uniform_f32(-12.0, 12.0), 300.0 + rng.uniform_f32(-12.0, 12.0));
    let rot = rng.uniform_f32(0.0, TAU);

    // nucleus washes
    fill_circle(&mut pm, s2(cx), s2(cy), s2(112.0), &solid_a(pal.ink, 0.032));
    fill_circle(&mut pm, s2(cx), s2(cy), s2(74.0), &solid_a(pal.ink, 0.05));
    fill_circle(&mut pm, s2(cx), s2(cy), s2(44.0), &solid_a(pal.ink, 0.05));
    // foreground field stars
    for _ in 0..56 {
        let x = rng.uniform_f32(48.0, 552.0);
        let y = rng.uniform_f32(48.0, 552.0);
        let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
        if d < 90.0 {
            continue;
        }
        fill_circle(
            &mut pm,
            s2(x),
            s2(y),
            s2(rng.uniform_f32(0.7, 1.6)),
            &solid_a(pal.ink, rng.uniform_f32(0.22, 0.5)),
        );
    }

    // the central bar: elongated hexagon
    let bar = 0.5 + rng.uniform_f32(-0.1, 0.1); // radians from rot
    let (ux, uy) = (bar.cos(), bar.sin());
    let bl = rng.uniform_f32(52.0, 74.0);
    let bw = 9.0;
    let hex_pts = [
        (cx + (bl - 6.0) * ux - bw * (-uy), cy + (bl - 6.0) * uy + bw * ux),
        (cx + bl * ux, cy + bl * uy),
        (cx + (bl - 6.0) * ux + bw * (-uy), cy + (bl - 6.0) * uy - bw * ux),
        (cx - (bl - 6.0) * ux + bw * (-uy), cy - (bl - 6.0) * uy - bw * ux),
        (cx - bl * ux, cy - bl * uy),
        (cx - (bl - 6.0) * ux - bw * (-uy), cy - (bl - 6.0) * uy + bw * ux),
    ];
    let hex: Vec<(f32, f32)> = hex_pts
        .iter()
        .chain(std::iter::once(&hex_pts[0]))
        .map(|&(x, y)| (s2(x), s2(y)))
        .collect();
    polyline(&mut pm, &hex, s2(2.4), &ink);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(5.5), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(10.0), s2(1.2), &faint);

    // logarithmic arms
    let na = 2 + rng.below(2); // 2 or 3 arms
    let r0 = rng.uniform_f32(28.0, 38.0);
    let rmax = rng.uniform_f32(208.0, 238.0);
    let th_max = rng.uniform_f32(4.6, 5.9);
    let kk = (rmax / r0).ln() / th_max;
    let acc_arm = rng.below(na);
    let acc_knot = 3 + rng.below(6);
    for a_i in 0..na {
        let base = rot + TAU * a_i as f32 / na as f32;
        let mut arm: Vec<(f32, f32)> = Vec::new();
        let mut dust: Vec<(f32, f32)> = Vec::new();
        for k in 0..=90usize {
            let t = th_max * k as f32 / 90.0;
            let r = r0 * (kk * t).exp();
            let a = base + t;
            arm.push((cx + r * a.cos(), cy + r * a.sin()));
            let rd = r * 0.86;
            dust.push((cx + rd * (a + 0.10).cos(), cy + rd * (a + 0.10).sin()));
        }
        let dev: Vec<(f32, f32)> = arm.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
        polyline(&mut pm, &dev, s2(2.2), &ink);
        let dev_in: Vec<(f32, f32)> = arm
            .iter()
            .map(|&(x, y)| {
                let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt().max(1.0);
                (s2(cx + (x - cx) * 0.94 - (y - cy) / d * 6.0), s2(cy + (y - cy) * 0.94 + (x - cx) / d * 6.0))
            })
            .collect();
        polyline(&mut pm, &dev_in, s2(1.1), &faint);
        let dust_dev: Vec<(f32, f32)> = dust.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
        draw_clipped(&mut pm, &dust_dev, 1.0, &ghost);

        // HII knots along the arm
        let nknot = 12 + rng.below(7);
        for j in 0..nknot {
            let t = th_max * (0.18 + 0.78 * j as f32 / (nknot - 1).max(1) as f32);
            let r = r0 * (kk * t).exp();
            let a = base + t + rng.uniform_f32(-0.04, 0.04);
            let (x, y) = (cx + r * a.cos(), cy + r * a.sin() + rng.uniform_f32(-4.0, 4.0));
            let kr = rng.uniform_f32(1.6, 3.2);
            let is_acc = a_i == acc_arm && j == acc_knot;
            if is_acc {
                fill_circle(&mut pm, s2(x), s2(y), s2(kr), &accent);
                stroke_circle(&mut pm, s2(x), s2(y), s2(kr + 4.0), s2(1.2), &accent);
                spikes(&mut pm, x, y, kr + 6.0, kr + 13.0, 1.0, &accent);
            } else {
                fill_circle(&mut pm, s2(x), s2(y), s2(kr), &ink);
                if j % 3 == 0 {
                    stroke_circle(&mut pm, s2(x), s2(y), s2(kr + 3.0), s2(0.8), &ghost);
                }
            }
        }
    }

    // reference circle + tick scale
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(250.0), s2(1.2), &ghost);
    for k in 0..20usize {
        let a = TAU * k as f32 / 12.0;
        line(
            &mut pm,
            s2(cx + 250.0 * a.cos()),
            s2(cy + 250.0 * a.sin()),
            s2(cx + 258.0 * a.cos()),
            s2(cy + 258.0 * a.sin()),
            s2(1.0),
            &ink,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 14. GRAVITATIONAL — potential wells with orbiting test masses
// ---------------------------------------------------------------------------

/// A potential-field sheet: faint graticule, two or three gravity wells
/// drawn as nested elliptical contour bowls with mass points at their
/// bottoms, test masses riding the contours with tangent velocity
/// vectors — and one plunging spiral orbit in accent.
fn gravitational(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    // graticule
    for i in 0..7usize {
        dashed_line(&mut pm, 52.0 + i as f32 * 82.0, 44.0, 52.0 + i as f32 * 82.0, 556.0, 10.0, 0.95, &ghost);
    }
    for j in 0..7usize {
        dashed_line(&mut pm, 44.0, 52.0 + j as f32 * 82.0, 556.0, 52.0 + j as f32 * 82.0, 10.0, 0.95, &ghost);
    }

    let nw = 2 + rng.below(2); // 2 or 3 wells
    let acc_w = rng.below(nw);
    let mut wells: Vec<(f32, f32, f32)> = Vec::new();
    let spots = [(190.0, 215.0), (415.0, 240.0), (280.0, 452.0), (452.0, 462.0)];
    for i in 0..nw {
        let (mut wx, mut wy) = spots[i];
        wx += rng.uniform_f32(-18.0, 18.0);
        wy += rng.uniform_f32(-18.0, 18.0);
        let rmax = rng.uniform_f32(118.0, 148.0);
        wells.push((wx, wy, rmax));
    }

    for (wi, &(wx, wy, rmax)) in wells.iter().enumerate() {
        // faint potential wash, then the contour bowl crowding toward the mass
        fill_circle(&mut pm, s2(wx), s2(wy), s2(rmax * 1.05), &solid_a(pal.ink, 0.026));
        let nl = 8 + rng.below(3);
        for l in 1..=nl {
            let t = (l as f32 / nl as f32).powf(1.45);
            let rx = rmax * t;
            let ry = rx * 0.52;
            let paint = if l == nl { &faint } else if l <= 2 { &ink } else { &ghost };
            let pts = ell_pts(wx, wy, rx, ry, 0.0, 44);
            polyline(&mut pm, &pts, s2(if l <= 2 { 1.9 } else { 1.1 }), paint);
        }
        // the mass point
        fill_circle(&mut pm, s2(wx), s2(wy), s2(5.0), &ink);
        line(&mut pm, s2(wx - 10.0), s2(wy), s2(wx + 10.0), s2(wy), s2(1.1), &ghost);
        line(&mut pm, s2(wx), s2(wy - 10.0), s2(wx), s2(wy + 10.0), s2(1.1), &ghost);
        // test masses on the contours with velocity vectors
        let nm = 3 + rng.below(3);
        for _m in 0..nm {
            let l = 2 + rng.below(nl.saturating_sub(2)).max(1);
            let t = (l as f32 / nl as f32).powf(1.45);
            let rx = rmax * t;
            let ry = rx * 0.52;
            let a = rng.uniform_f32(0.0, TAU);
            let (x, y) = (wx + rx * a.cos(), wy + ry * a.sin());
            fill_circle(&mut pm, s2(x), s2(y), s2(3.0), &ink);
            // tangent direction (ellipse derivative), normalised
            let tvx = -rx * a.sin();
            let tvy = ry * a.cos();
            let tl = (tvx * tvx + tvy * tvy).sqrt().max(1e-6);
            let (vx, vy) = (tvx / tl, tvy / tl);
            line(
                &mut pm,
                s2(x + vx * 5.0),
                s2(y + vy * 5.0),
                s2(x + vx * 17.0),
                s2(y + vy * 17.0),
                s2(1.5),
                &ink,
            );
            line(
                &mut pm,
                s2(x + vx * 16.0 - (vx - vy) * 3.0),
                s2(y + vy * 16.0 - (vy + vx) * 3.0),
                s2(x + vx * 16.0),
                s2(y + vy * 16.0),
                s2(0.9),
                &ink,
            );
            line(
                &mut pm,
                s2(x + vx * 16.0 - (vx + vy) * 3.0),
                s2(y + vy * 16.0 - (vy - vx) * 3.0),
                s2(x + vx * 16.0),
                s2(y + vy * 16.0),
                s2(0.9),
                &ink,
            );
        }
        // the plunging spiral into the accented well
        if wi == acc_w {
            let mut pts: Vec<(f32, f32)> = Vec::new();
            let tau = rng.uniform_f32(1.7, 2.3);
            let mut th = 0.0f32;
            while th < 7.2 {
                let r = rmax * (-th / tau).exp();
                pts.push((wx + r * th.cos(), wy + r * th.sin() * 0.62));
                th += 0.12;
            }
            pts.push((wx, wy));
            let dev: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
            polyline(&mut pm, &dev, s2(2.2), &accent);
            fill_circle(&mut pm, s2(wx), s2(wy), s2(3.2), &accent);
            stroke_circle(&mut pm, s2(wx), s2(wy), s2(8.0), s2(1.5), &accent);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 15. TRANSIT — chord across the star with its light curve
// ---------------------------------------------------------------------------

/// Transit geometry: a limb-ticked star disc with the dotted chord and
/// contact circles, the small planet crossing it in accent; below (right),
/// the light curve dips at ingress and egress, tied to the contacts by
/// dashed drop-lines, with a time axis and depth mark.
fn transit(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (sx, sy) = (172.0, 236.0);
    let rs = 108.0;
    let dy = rng.uniform_f32(-44.0, 44.0); // chord offset
    let chord_y = sy + dy;
    let half = (rs * rs - dy * dy).max(0.0).sqrt();
    let (ix, gx) = (sx - half, sx + half);

    // star disc: wash, limb ticks
    fill_circle(&mut pm, s2(sx), s2(sy), s2(rs), &solid_a(pal.ink, 0.055));
    stroke_circle(&mut pm, s2(sx), s2(sy), s2(rs), s2(3.0), &ink);
    for k in 0..48usize {
        let a = TAU * k as f32 / 48.0;
        let l = if k % 4 == 0 { 11.0 } else { 6.0 };
        line(
            &mut pm,
            s2(sx + (rs + 3.0) * a.cos()),
            s2(sy + (rs + 3.0) * a.sin()),
            s2(sx + (rs + 3.0 + l) * a.cos()),
            s2(sy + (rs + 3.0 + l) * a.sin()),
            s2(1.3),
            &ink,
        );
    }
    // interior limb-darkening arcs
    for k in 0..3usize {
        let rr = rs * (0.36 + 0.22 * k as f32);
        let pts = arc_pts(sx, sy, rr, -PI * 0.08, PI * 1.08, 40);
        polyline(&mut pm, &pts, s2(0.9), &ghost);
    }
    // a few granulation flecks
    for _ in 0..24 {
        let a = rng.uniform_f32(0.0, TAU);
        let r = rs * rng.uniform_f32(0.15, 0.8);
        fill_circle(
            &mut pm,
            s2(sx + r * a.cos()),
            s2(sy + r * a.sin()),
            s2(rng.uniform_f32(1.2, 2.6)),
            &ghost,
        );
    }

    // the chord + contact circles (I and IV)
    dashed_line(&mut pm, ix, chord_y, gx, chord_y, 6.0, 1.5, &ink);
    for (cx2, label_off) in [(ix, -1.0f32), (gx, 1.0)] {
        stroke_circle(&mut pm, s2(cx2), s2(chord_y), s2(4.4), s2(1.2), &ink);
        line(
            &mut pm,
            s2(cx2),
            s2(chord_y - 8.0),
            s2(cx2 + label_off * 6.0),
            s2(chord_y - 16.0),
            s2(0.9),
            &ghost,
        );
    }

    // the transiting planet — accent
    let px = sx + rng.uniform_f32(-half * 0.5, half * 0.2);
    let pr = rng.uniform_f32(9.0, 13.5);
    fill_circle(&mut pm, s2(px), s2(chord_y), s2(pr), &accent);
    stroke_circle(&mut pm, s2(px), s2(chord_y), s2(pr + 4.0), s2(1.4), &ink);

    // light curve panel: baseline + dip
    let (lx, rx2) = (330.0, 546.0);
    let base_y = 196.0;
    let depth = rng.uniform_f32(26.0, 38.0);
    let ax_y = 388.0;
    let t_i = lx + (rx2 - lx) * rng.uniform_f32(0.16, 0.30);
    let t_e = lx + (rx2 - lx) * rng.uniform_f32(0.66, 0.84);
    // out-of-transit baseline
    line(&mut pm, s2(lx), s2(base_y), s2(t_i), s2(base_y), s2(2.4), &ink);
    line(&mut pm, s2(t_e), s2(base_y), s2(rx2), s2(base_y), s2(2.4), &ink);
    // ingress / egress ramps + flat bottom
    line(&mut pm, s2(t_i), s2(base_y), s2(t_i + 10.0), s2(base_y + depth), s2(2.4), &ink);
    line(&mut pm, s2(t_i + 10.0), s2(base_y + depth), s2(t_e - 10.0), s2(base_y + depth), s2(2.4), &ink);
    line(&mut pm, s2(t_e - 10.0), s2(base_y + depth), s2(t_e), s2(base_y), s2(2.4), &ink);
    // depth marker + flux dots
    dashed_line(&mut pm, t_i - 34.0, base_y, t_i - 34.0, base_y + depth, 4.0, 0.9, &ghost);
    fill_circle(&mut pm, s2(t_i - 34.0), s2(base_y), s2(1.8), &ink);
    fill_circle(&mut pm, s2(t_i - 34.0), s2(base_y + depth), s2(1.8), &ink);
    // panel frame + time axis
    stroke_rect(&mut pm, s2(lx - 12.0), s2(base_y - 34.0), s2(rx2 - lx + 24.0), s2(ax_y - base_y + 34.0), s2(1.8), &faint);
    line(&mut pm, s2(lx - 12.0), s2(ax_y), s2(rx2 + 12.0), s2(ax_y), s2(2.2), &ink);
    for i in 0..9usize {
        let x = lx - 12.0 + (rx2 - lx + 24.0) * i as f32 / 8.0;
        let l = if i % 2 == 0 { 9.0 } else { 5.0 };
        line(&mut pm, s2(x), s2(ax_y), s2(x), s2(ax_y + l), s2(1.3), &ink);
    }
    // flux scale inside the panel
    line(&mut pm, s2(lx - 2.0), s2(base_y - 6.0), s2(lx - 2.0), s2(base_y + depth + 6.0), s2(1.2), &faint);
    for j in 0..4usize {
        let yy = base_y - 6.0 + (depth + 12.0) * j as f32 / 3.0;
        line(&mut pm, s2(lx - 8.0), s2(yy), s2(lx - 2.0), s2(yy), s2(1.0), &faint);
    }
    // drop-lines tying contacts to ingress/egress
    dashed_line(&mut pm, ix, chord_y + 14.0, t_i, base_y - 10.0, 9.0, 0.8, &ghost);
    dashed_line(&mut pm, gx, chord_y + 14.0, t_e, base_y - 10.0, 9.0, 0.8, &ghost);

    // bottom scale strip
    line(&mut pm, s2(64.0), s2(540.0), s2(536.0), s2(540.0), s2(2.0), &ink);
    for i in 0..17usize {
        let x = 64.0 + 472.0 * i as f32 / 16.0;
        let l = if i % 4 == 0 { 10.0 } else { 5.0 };
        line(&mut pm, s2(x), s2(540.0), s2(x), s2(540.0 + l), s2(1.2), &ink);
    }
    // comparison star at lower left
    stroke_circle(&mut pm, s2(84.0), s2(468.0), s2(6.5), s2(1.2), &ink);
    spikes(&mut pm, 84.0, 468.0, 9.0, 15.0, 0.9, &ghost);
    pm
}

// ---------------------------------------------------------------------------
// 16. GRAND TOUR — slingshot arcs past the planets
// ---------------------------------------------------------------------------

/// The grand tour: a corner sun (accent, corona-ticked), heliocentric
/// distance arcs and a faint graticule, planets on the arcs ringed by
/// their ephemeris dashes, and the spacecraft's trajectory ruled as
/// slingshot arcs around each flyby — with time ticks along the path.
fn grand_tour(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (sunx, suny) = (84.0, 516.0);
    // graticule for the heliocentric chart
    for i in 0..5usize {
        dashed_line(&mut pm, 96.0 + i as f32 * 104.0, 44.0, 96.0 + i as f32 * 104.0, 548.0, 12.0, 0.7, &ghost);
    }
    for j in 0..5usize {
        dashed_line(&mut pm, 44.0, 96.0 + j as f32 * 104.0, 556.0, 96.0 + j as f32 * 104.0, 12.0, 0.7, &ghost);
    }
    // night wash
    fill_circle(&mut pm, s2(300.0), s2(300.0), s2(190.0), &solid_a(pal.ink, 0.028));

    // heliocentric distance arcs from the corner sun
    for &rr in &[150.0, 245.0, 340.0] {
        let mut pts = Vec::new();
        for i in 0..=48usize {
            let a = -0.35 - 1.25 * i as f32 / 48.0;
            pts.push((sunx + rr * a.cos(), suny + rr * a.sin()));
        }
        draw_clipped(&mut pm, &pts, 1.1, &ghost);
    }
    // the sun at the corner — accent
    fill_circle(&mut pm, s2(sunx), s2(suny), s2(20.0), &accent);
    stroke_circle(&mut pm, s2(sunx), s2(suny), s2(27.0), s2(1.4), &ink);
    for k in 0..10usize {
        let a = -0.3 - 1.3 * k as f32 / 9.0;
        line(
            &mut pm,
            s2(sunx + 31.0 * a.cos()),
            s2(suny + 31.0 * a.sin()),
            s2(sunx + 40.0 * a.cos()),
            s2(suny + 40.0 * a.sin()),
            s2(1.2),
            &ink,
        );
    }

    // planets on the arcs
    let np = 3 + rng.below(2); // 3 or 4 planets
    let mut planets: Vec<(f32, f32)> = Vec::new();
    for i in 0..np {
        let r = [150.0f32, 245.0, 245.0, 340.0][i];
        let a = -0.55 - 0.85 * rng.uniform_f32(0.15, 0.95);
        let (px, py) = (sunx + r * a.cos(), suny + r * a.sin());
        if px < 44.0 || px > 556.0 || py < 44.0 || py > 556.0 {
            // keep every planet on the plate
            planets.push((sunx + r * 0.55, suny - r * 0.42));
            continue;
        }
        planets.push((px, py));
    }
    for (i, &(px, py)) in planets.iter().enumerate() {
        let pr = 8.0 + rng.uniform_f32(0.0, 5.5);
        fill_circle(&mut pm, s2(px), s2(py), s2(pr), &ink);
        stroke_circle(&mut pm, s2(px), s2(py), s2(pr + 6.0), s2(1.1), &faint);
        dashed_circle(&mut pm, px, py, pr + 13.0, 12, 0.9, &ghost);
        if i == 0 {
            // first planet carries a thin ring
            let pts = ell_pts(px, py, pr + 10.0, (pr + 10.0) * 0.34, 0.5, 24);
            polyline(&mut pm, &pts, s2(1.1), &ink);
        }
    }

    // the spacecraft trajectory: slingshot arcs around each planet
    let mut way = vec![(528.0, 76.0)];
    for &(px, py) in &planets {
        way.push((px, py));
    }
    way.push((520.0, 210.0));
    for w in 1..way.len() - 1 {
        let (ax, ay) = way[w - 1];
        let (px, py) = way[w];
        let (bx, by) = way[w + 1];
        let r = ((ax - px).powi(2) + (ay - py).powi(2)).sqrt().max(1.0);
        let a0 = (ay - py).atan2(ax - px);
        let a1 = (by - py).atan2(bx - px);
        // sweep the short way, choosing the direction that clears the planet
        let mut d = a1 - a0;
        while d > PI {
            d -= TAU;
        }
        while d < -PI {
            d += TAU;
        }
        let n = 26usize;
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for k in 0..=n {
            let a = a0 + d * k as f32 / n as f32;
            pts.push((px + r * a.cos(), py + r * a.sin()));
        }
        let dev: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
        polyline(&mut pm, &dev, s2(1.9), &ink);
        // time ticks along the arc
        for k in (0..=n).step_by(5) {
            let (tx, ty) = pts[k];
            let nr = ((tx - px).powi(2) + (ty - py).powi(2)).sqrt().max(1.0);
            line(
                &mut pm,
                s2(tx + (tx - px) / nr * 4.0),
                s2(ty + (ty - py) / nr * 4.0),
                s2(tx + (tx - px) / nr * 10.0),
                s2(ty + (ty - py) / nr * 10.0),
                s2(1.0),
                &faint,
            );
        }
        // swingby marker on the planet
        stroke_circle(&mut pm, s2(px), s2(py), s2(4.0), s2(1.0), &accent);
    }
    // leg labels: dot at the start and open arrowhead at the end
    fill_circle(&mut pm, s2(way[0].0), s2(way[0].1), s2(2.6), &ink);
    let (ex, ey) = way[way.len() - 1];
    let (px, py) = way[way.len() - 2];
    let d = ((ex - px).powi(2) + (ey - py).powi(2)).sqrt().max(1.0);
    let (ux, uy) = ((ex - px) / d, (ey - py) / d);
    for sgn in [-1.0f32, 1.0] {
        line(
            &mut pm,
            s2(ex - ux * 12.0 + sgn * uy * 5.0),
            s2(ey - uy * 12.0 - sgn * ux * 5.0),
            s2(ex),
            s2(ey),
            s2(1.4),
            &ink,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 17. OBSERVATORY — dome slit with the meridian beam
// ---------------------------------------------------------------------------

/// An observatory section: graded night sky, the dome split by its slit
/// with extended rails, the drum wall and door below, pier and telescope
/// tube pointing out through the slit, a dashed meridian beam of
/// starlight striking the instrument — and the observed star in accent.
fn observatory(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.55);
    let accent = solid(pal.accent);

    let (cx, cy) = (300.0, 428.0);
    let slit = -PI / 2.0 + rng.uniform_f32(-0.55, 0.55);
    let gap = 0.17f32;

    // night sky wash above the horizon (graded, faint)
    fill_rect(&mut pm, s2(40.0), s2(40.0), s2(520.0), s2(120.0), &solid_a(pal.ink, 0.012));
    fill_rect(&mut pm, s2(40.0), s2(160.0), s2(520.0), s2(120.0), &solid_a(pal.ink, 0.018));
    fill_rect(&mut pm, s2(40.0), s2(280.0), s2(520.0), s2(148.0), &solid_a(pal.ink, 0.024));

    // dome wall: outer + inner arcs split at the slit
    for &(r, w) in &[(250.0, 3.4f32), (238.0, 1.5)] {
        let a1 = arc_pts(cx, cy, r, PI, slit - gap, 40);
        polyline(&mut pm, &a1, s2(w), &ink);
        let a2 = arc_pts(cx, cy, r, slit + gap, TAU, 40);
        polyline(&mut pm, &a2, s2(w), &ink);
    }
    // slit edge rails extending beyond the wall
    for sgn in [-1.0f32, 1.0] {
        let a = slit + gap * sgn;
        line(
            &mut pm,
            s2(cx + 236.0 * a.cos()),
            s2(cy + 236.0 * a.sin()),
            s2(cx + 268.0 * a.cos()),
            s2(cy + 268.0 * a.sin()),
            s2(2.2),
            &ink,
        );
    }

    // drum wall + base
    line(&mut pm, s2(cx - 250.0), s2(cy), s2(cx - 250.0), s2(538.0), s2(2.4), &ink);
    line(&mut pm, s2(cx + 250.0), s2(cy), s2(cx + 250.0), s2(538.0), s2(2.4), &ink);
    line(&mut pm, s2(cx - 238.0), s2(cy), s2(cx - 238.0), s2(538.0), s2(1.0), &faint);
    line(&mut pm, s2(cx + 238.0), s2(cy), s2(cx + 238.0), s2(538.0), s2(1.0), &faint);
    // springline hatch between the walls
    for i in 0..26usize {
        let x = cx - 244.0 + 488.0 * i as f32 / 25.0;
        line(&mut pm, s2(x), s2(cy + 3.0), s2(x - 4.0), s2(cy + 10.0), s2(0.8), &ghost);
    }
    // ground line + foundation hatch
    line(&mut pm, s2(40.0), s2(538.0), s2(560.0), s2(538.0), s2(2.6), &ink);
    for i in 0..30usize {
        let x = 48.0 + 504.0 * i as f32 / 29.0;
        line(&mut pm, s2(x), s2(541.0), s2(x - 7.0), s2(549.0), s2(0.8), &ghost);
    }
    // door + pier
    stroke_rect(&mut pm, s2(cx - 15.0), s2(538.0), s2(30.0), s2(52.0), s2(1.6), &ink);
    line(&mut pm, s2(cx), s2(486.0), s2(cx), s2(538.0), s2(3.2), &ink);
    line(&mut pm, s2(cx - 14.0), s2(486.0), s2(cx + 14.0), s2(486.0), s2(2.2), &ink);

    // the telescope tube, aimed out through the slit
    let tube_len = 172.0;
    let (tx2, ty2) = (cx + tube_len * slit.cos(), cy + tube_len * slit.sin());
    line(&mut pm, s2(cx), s2(cy - 44.0), s2(tx2), s2(ty2), s2(6.0), &ink);
    line(&mut pm, s2(cx), s2(cy - 44.0), s2(tx2), s2(ty2), s2(1.0), &ghost);
    stroke_rect(&mut pm, s2(cx - 7.0), s2(cy - 52.0), s2(14.0), s2(14.0), s2(1.6), &ink);
    // the objective end
    line(
        &mut pm,
        s2(tx2 + 8.0 * (slit + PI / 2.0).cos()),
        s2(ty2 + 8.0 * (slit + PI / 2.0).sin()),
        s2(tx2 - 8.0 * (slit + PI / 2.0).cos()),
        s2(ty2 - 8.0 * (slit + PI / 2.0).sin()),
        s2(2.6),
        &ink,
    );

    // meridian beam: dashed starlight down through the slit to the pier
    let beam = 0.10f32;
    for sgn in [-1.0f32, 1.0] {
        let a = slit + beam * sgn;
        dashed_line(
            &mut pm,
            cx + 300.0 * a.cos(),
            cy + 300.0 * a.sin(),
            cx + 120.0 * a.cos(),
            cy + 120.0 * a.sin(),
            7.0,
            0.9,
            &ghost,
        );
    }
    for k in 0..5usize {
        let t = 0.35 + 0.5 * k as f32 / 4.0;
        let (bx, by) = (cx + 290.0 * t * slit.cos(), cy + 290.0 * t * slit.sin());
        line(
            &mut pm,
            s2(bx - 6.0 * (slit + PI / 2.0).cos()),
            s2(by - 6.0 * (slit + PI / 2.0).sin()),
            s2(bx + 6.0 * (slit + PI / 2.0).cos()),
            s2(by + 6.0 * (slit + PI / 2.0).sin()),
            s2(0.9),
            &ghost,
        );
    }

    // field stars above the dome
    for _ in 0..22 {
        let x = rng.uniform_f32(52.0, 548.0);
        let y = rng.uniform_f32(52.0, 200.0);
        if ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() < 262.0 {
            continue;
        }
        fill_circle(
            &mut pm,
            s2(x),
            s2(y),
            s2(rng.uniform_f32(0.8, 2.0)),
            &solid_a(pal.ink, rng.uniform_f32(0.3, 0.75)),
        );
    }
    // the observed star in the slit — accent
    let (nx, ny) = (cx + 292.0 * slit.cos(), cy + 292.0 * slit.sin());
    fill_circle(&mut pm, s2(nx), s2(ny), s2(3.4), &accent);
    stroke_circle(&mut pm, s2(nx), s2(ny), s2(7.0), s2(1.0), &ink);
    spikes(&mut pm, nx, ny, 9.0, 17.0, 1.0, &accent);
    pm
}

// ---------------------------------------------------------------------------
// 18. LUNAR LODGES — the 28 xiu strip registers
// ---------------------------------------------------------------------------

/// The Chinese lunar lodges: 28 registers in a 7x4 field, each with its
/// small star figure (3-5 dots joined in hairline), the determinative
/// star spiked and circled, tally dots for the lodge number, and a name
/// bar — one lodge, the accent, ruled with a ring.
fn lunar_lodges(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (cols, rows) = (7usize, 4usize);
    let (gx, gy) = (58.0, 78.0);
    let cw = 71.0;
    let ch = 104.0;
    let acc_cell = rng.below(28);

    // outer frame
    stroke_rect(
        &mut pm,
        s2(gx - 8.0),
        s2(gy - 8.0),
        s2(cols as f32 * cw + 16.0),
        s2(rows as f32 * ch + 16.0),
        s2(2.2),
        &ink,
    );
    // register rules
    for i in 0..=cols {
        let x = gx + cw * i as f32;
        line(
            &mut pm,
            s2(x),
            s2(gy),
            s2(x),
            s2(gy + rows as f32 * ch),
            s2(if i == 0 || i == cols { 1.6 } else { 0.8 }),
            &faint,
        );
    }
    for j in 0..=rows {
        let y = gy + ch * j as f32;
        line(
            &mut pm,
            s2(gx),
            s2(y),
            s2(gx + cols as f32 * cw),
            s2(y),
            s2(if j == 0 || j == rows { 1.6 } else { 0.8 }),
            &faint,
        );
    }

    for idx in 0..28usize {
        let i = idx % cols;
        let j = idx / cols;
        let cx = gx + cw * (i as f32 + 0.5);
        let cy = gy + ch * (j as f32 + 0.45);
        // the lodge figure: a small star walk
        let nf = 3 + rng.below(3);
        let mut fx = cx + rng.uniform_f32(-14.0, 14.0);
        let mut fy = cy - 10.0 + rng.uniform_f32(-6.0, 6.0);
        let mut dir = rng.uniform_f32(0.0, TAU);
        let mut fig: Vec<(f32, f32)> = Vec::new();
        for _ in 0..nf {
            fig.push((fx, fy));
            dir += rng.uniform_f32(-1.1, 1.1);
            fx = (fx + rng.uniform_f32(10.0, 18.0) * dir.cos()).clamp(cx - 24.0, cx + 24.0);
            fy = (fy + rng.uniform_f32(10.0, 18.0) * dir.sin()).clamp(cy - 26.0, cy + 18.0);
        }
        let fig_pts: Vec<(f32, f32)> = fig.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
        polyline(&mut pm, &fig_pts, s2(0.9), &ghost);
        let is_acc = idx == acc_cell;
        for (k, &(x, y)) in fig.iter().enumerate() {
            if k == 0 {
                // determinative star
                fill_circle(&mut pm, s2(x), s2(y), s2(2.8), if is_acc { &accent } else { &ink });
                spikes(&mut pm, x, y, 4.5, 9.5, 0.9, if is_acc { &accent } else { &ink });
                if is_acc {
                    stroke_circle(&mut pm, s2(x), s2(y), s2(7.0), s2(1.2), &accent);
                }
            } else {
                fill_circle(&mut pm, s2(x), s2(y), s2(1.8), &ink);
            }
        }
        // name bar under the figure
        let bw = 16.0 + 6.0 * (idx % 3) as f32;
        line(
            &mut pm,
            s2(cx - bw * 0.5),
            s2(cy + 28.0),
            s2(cx + bw * 0.5),
            s2(cy + 28.0),
            s2(3.2),
            if is_acc { &accent } else { &ink },
        );
        // lodge-number tally dots down the left edge
        let nd = idx % 5 + 1;
        for k in 0..nd {
            fill_circle(
                &mut pm,
                s2(gx + cw * i as f32 + 5.0),
                s2(gy + ch * j as f32 + 8.0 + 4.5 * k as f32),
                s2(1.1),
                &ghost,
            );
        }
        // register index dot
        fill_circle(&mut pm, s2(cx), s2(gy + ch * (j + 1) as f32 - 7.0), s2(1.3), &ghost);
    }

    // heading band: tick row + 28 count dots above the frame
    for i in 0..15usize {
        let x = gx + (cols as f32 * cw) * i as f32 / 14.0;
        line(&mut pm, s2(x), s2(52.0), s2(x), s2(58.0 + if i % 7 == 0 { 4.0 } else { 0.0 }), s2(1.0), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 19. ARMILLARY — the ring cage with ecliptic band
// ---------------------------------------------------------------------------

/// An armillary sphere: horizon, equator, meridian and tropic rings as
/// nested ellipses, the polar axis with capped ends, and the tilted
/// ecliptic band — twin rails hatched between, carrying degree dots —
/// ruled in accent around the central earth.
fn armillary(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (cx, cy) = (300.0, 296.0);
    let tilt = rng.uniform_f32(-0.28, 0.28);

    // night wash
    fill_circle(&mut pm, s2(cx), s2(cy), s2(252.0), &solid_a(pal.ink, 0.03));

    // meridian ring (the great circle facing us) + horizon
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(222.0), s2(2.2), &ink);
    let hor = ell_pts(cx, cy, 252.0, 96.0, tilt, 60);
    polyline(&mut pm, &hor, s2(2.4), &ink);
    // equator
    let eq = ell_pts(cx, cy, 212.0, 78.0, tilt * 0.7, 56);
    polyline(&mut pm, &eq, s2(1.8), &ink);
    // tropics
    for sgn in [-1.0f32, 1.0] {
        let tp = ell_pts(cx, cy + sgn * 56.0, 158.0, 50.0, tilt * 0.7, 48);
        polyline(&mut pm, &tp, s2(1.1), &faint);
    }
    // colures (ghost cross-rings)
    let col = ell_pts(cx, cy, 222.0, 74.0, tilt + PI / 2.0, 56);
    polyline(&mut pm, &col, s2(0.9), &ghost);

    // the ecliptic band: twin rails + hatch + degree dots (accent)
    let ec_a = 196.0;
    let ec_b = 72.0;
    let ec_rot = tilt + rng.uniform_f32(0.30, 0.52);
    let ec_off = 5.5f32;
    let (nx, ny) = (-(ec_b * 0.0 + 1.0), 0.0); // placeholder, replaced below
    let _ = (nx, ny);
    for sgn in [-1.0f32, 1.0] {
        // rails offset perpendicular to the band's long axis
        let (c, s) = (ec_rot.cos(), ec_rot.sin());
        let ox = -s * ec_off * sgn;
        let oy = c * ec_off * sgn;
        let pts = ell_pts(cx + ox, cy + oy, ec_a, ec_b, ec_rot, 56);
        polyline(&mut pm, &pts, s2(1.5), &accent);
    }
    // hatch ticks across the band, following the ellipse
    let n_h = 34usize;
    for k in 0..n_h {
        let t = TAU * k as f32 / n_h as f32;
        let (ex, ey) = (ec_a * t.cos(), ec_b * t.sin());
        let (c, s) = (ec_rot.cos(), ec_rot.sin());
        let (px2, py2) = (cx + ex * c - ey * s, cy + ex * s + ey * c);
        // perpendicular direction at the ellipse point, rotated
        let (dvx, dvy) = (-ec_b * t.sin(), ec_a * t.cos());
        let dl = (dvx * dvx + dvy * dvy).sqrt().max(1e-6);
        let (ux, uy) = ((dvx * c - dvy * s) / dl, (dvx * s + dvy * c) / dl);
        if k % 4 == 0 {
            // degree dot on the band centreline
            fill_circle(&mut pm, s2(px2), s2(py2), s2(1.8), &accent);
        }
        line(
            &mut pm,
            s2(px2 - ux * ec_off),
            s2(py2 - uy * ec_off),
            s2(px2 + ux * ec_off),
            s2(py2 + uy * ec_off),
            s2(0.8),
            &ghost,
        );
    }

    // the polar axis with capped ends
    let ax_ang = tilt + PI / 2.0 + 0.22;
    let (axx, axy) = (ax_ang.cos(), ax_ang.sin());
    line(
        &mut pm,
        s2(cx - 232.0 * axx),
        s2(cy - 232.0 * axy),
        s2(cx + 232.0 * axx),
        s2(cy + 232.0 * axy),
        s2(1.8),
        &ink,
    );
    for sgn in [-1.0f32, 1.0] {
        let (px2, py2) = (cx + 232.0 * axx * sgn, cy + 232.0 * axy * sgn);
        fill_circle(&mut pm, s2(px2), s2(py2), s2(3.4), &ink);
        stroke_circle(&mut pm, s2(px2), s2(py2), s2(6.4), s2(1.0), &faint);
    }

    // the earth at the centre
    fill_circle(&mut pm, s2(cx), s2(cy), s2(7.0), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(11.5), s2(1.2), &faint);
    for k in 0..8usize {
        let a = TAU * k as f32 / 8.0;
        line(
            &mut pm,
            s2(cx + 13.5 * a.cos()),
            s2(cy + 13.5 * a.sin()),
            s2(cx + 18.5 * a.cos()),
            s2(cy + 18.5 * a.sin()),
            s2(0.9),
            &ghost,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 20. MOON CALENDAR — waxing field of phase cells
// ---------------------------------------------------------------------------

/// A lunar month as a field of cells: each day a small moon with its
/// outline, meridian and terminator, hatching toward the lit side; day
/// dots and week marks around the grid, a date scale below with 29
/// ticks — and the full moon ringed in accent.
fn moon_calendar(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let cols = 7usize;
    let rows = 4usize;
    let ndays = 29usize; // the lunar month
    let (gx, gy) = (70.0, 78.0);
    let cw = 66.0;
    let ch = 96.0;
    let acc_day = 14 + rng.below(2); // the full moon
    let phase0 = rng.uniform_f32(0.0, TAU);

    // grid frame + rules
    stroke_rect(
        &mut pm,
        s2(gx),
        s2(gy),
        s2(cols as f32 * cw),
        s2(rows as f32 * ch),
        s2(2.0),
        &ink,
    );
    for i in 1..cols {
        let x = gx + cw * i as f32;
        line(&mut pm, s2(x), s2(gy), s2(x), s2(gy + rows as f32 * ch), s2(0.8), &faint);
    }
    for j in 1..rows {
        let y = gy + ch * j as f32;
        line(&mut pm, s2(gx), s2(y), s2(gx + cols as f32 * cw), s2(y), s2(0.8), &faint);
    }

    for idx in 0..ndays {
        let i = idx % cols;
        let j = idx / cols;
        let x0 = gx + cw * i as f32;
        let y0 = gy + ch * j as f32;
        let (mx, my) = (x0 + cw * 0.5, y0 + ch * 0.5);
        let r = 19.0;
        let ph = phase0 + TAU * idx as f32 / 29.5;
        let b = r * ph.cos();
        // the moon: outline, meridian, terminator
        stroke_circle(&mut pm, s2(mx), s2(my), s2(r), s2(1.4), &ink);
        line(&mut pm, s2(mx), s2(my - r), s2(mx), s2(my + r), s2(0.7), &ghost);
        let term: Vec<(f32, f32)> = (0..=16usize)
            .map(|k| {
                let t = -1.0 + 2.0 * k as f32 / 16.0;
                (s2(mx + b * (1.0 - t * t).sqrt()), s2(my + r * t))
            })
            .collect();
        polyline(&mut pm, &term, s2(1.2), &ink);
        // hatch toward the lit side
        let lit = if b >= 0.0 { 1.0 } else { -1.0 };
        for h in 0..4usize {
            let t = -0.62 + 0.41 * h as f32;
            let xe = b * (1.0 - t * t).sqrt();
            let xg = r * (1.0 - t * t).sqrt() * lit;
            line(
                &mut pm,
                s2(mx + if lit > 0.0 { xe.max(0.0) } else { xe.min(0.0) }),
                s2(my + r * t),
                s2(mx + xg),
                s2(my + r * t),
                s2(0.7),
                &faint,
            );
        }
        // day tick, top-left
        line(&mut pm, s2(x0 + 8.0), s2(y0 + 8.0), s2(x0 + 14.0), s2(y0 + 8.0), s2(1.3), &ink);
        if idx % 2 == 0 {
            fill_circle(&mut pm, s2(x0 + 18.0), s2(y0 + 8.0), s2(1.3), &ghost);
        }
        // lunar day dots down the cell's left edge
        let ddot = idx % 7;
        for k in 0..ddot {
            fill_circle(&mut pm, s2(x0 + 10.0), s2(y0 + 24.0 + k as f32 * 7.0), s2(1.0), &ghost);
        }
        // the full moon — accent
        if idx == acc_day {
            stroke_circle(&mut pm, s2(mx), s2(my), s2(r + 7.0), s2(1.8), &accent);
            fill_circle(&mut pm, s2(mx), s2(my), s2(2.6), &accent);
        }
    }

    // week marks above
    for c in 0..cols {
        let x = gx + cw * (c as f32 + 0.5);
        fill_circle(&mut pm, s2(x), s2(48.0), s2(2.0), &ink);
        line(&mut pm, s2(x), s2(52.0), s2(x), s2(58.0), s2(1.0), &ghost);
    }
    // date scale below
    line(&mut pm, s2(gx), s2(532.0), s2(gx + cw * cols as f32), s2(532.0), s2(1.6), &ink);
    for i in 0..29usize {
        let x = gx + cw * cols as f32 * i as f32 / 28.0;
        let l = if i % 7 == 0 { 9.0 } else { 4.5 };
        line(&mut pm, s2(x), s2(532.0), s2(x), s2(532.0 + l), s2(1.0), &ink);
        if i % 7 == 0 {
            fill_circle(&mut pm, s2(x + 8.9), s2(532.0), s2(1.6), &ghost);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 21. RADIOTELESCOPE — dish array with a correlation baseline web
// ---------------------------------------------------------------------------

/// A desert interferometer: A-frame dishes on hairline pylons, all aiming
/// at a radio source whose wavefronts arrive as faint arcs; every focus
/// pair is correlated as a ghost baseline, the longest one ruled heavier.
fn radiotelescope(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.45), 0.65);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);
    let ground = rng.uniform_f32(452.0, 482.0);

    // night sky wash + field stars
    fill_rect(
        &mut pm,
        s2(44.0),
        s2(44.0),
        s2(512.0),
        s2((ground - 44.0).max(20.0)),
        &solid_a(pal.ink, 0.035),
    );
    for _ in 0..26 {
        let x = rng.uniform_f32(52.0, 548.0);
        let y = rng.uniform_f32(52.0, (ground - 100.0).max(80.0));
        fill_circle(
            &mut pm,
            s2(x),
            s2(y),
            s2(rng.uniform_f32(0.7, 1.7)),
            &solid_a(pal.ink, rng.uniform_f32(0.25, 0.6)),
        );
    }

    // radio source + arriving wavefronts (the accent moment)
    let (sx, sy) = (rng.uniform_f32(190.0, 410.0), rng.uniform_f32(72.0, 116.0));
    for k in 0..4usize {
        let r = 118.0 + 64.0 * k as f32;
        let pts = arc_pts(sx, sy, r, PI * 0.32, PI * 0.80, 46);
        polyline(&mut pm, &pts, s2(1.1), &faint);
    }
    fill_circle(&mut pm, s2(sx), s2(sy), s2(3.0), &accent);
    stroke_circle(&mut pm, s2(sx), s2(sy), s2(7.5), s2(1.0), &ghost);
    spikes(&mut pm, sx, sy, 9.0, 18.0, 1.0, &accent);

    // the array: tilted parabolic dishes on A-frame pylons
    let n = rng.int(6, 9) as usize; // 6..=8 dishes
    let mut foci: Vec<(f32, f32)> = Vec::new();
    for i in 0..n {
        let x = 92.0 + 444.0 * i as f32 / (n as f32 - 1.0) + rng.uniform_f32(-10.0, 10.0);
        let w = rng.uniform_f32(38.0, 72.0);
        let h = w * rng.uniform_f32(0.95, 1.3);
        let vy = ground - h;
        let aim = (sy - vy).atan2(sx - x);
        let theta = aim + PI / 2.0;
        let c = 0.88 / w;
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(21);
        for t in 0..=20usize {
            let u = -w * 0.5 + w * t as f32 / 20.0;
            let v = c * u * u;
            pts.push((
                s2(x + u * theta.cos() + v * theta.sin()),
                s2(vy + u * theta.sin() - v * theta.cos()),
            ));
        }
        polyline(&mut pm, &pts, s2(2.4), &ink);
        fill_rect(&mut pm, s2(x - 3.2), s2(vy - 3.2), s2(6.4), s2(6.4), &ink);
        for sgn in [-1.0f32, 1.0] {
            line(
                &mut pm,
                s2(x),
                s2(vy + 3.0),
                s2(x + sgn * w * 0.34),
                s2(ground),
                s2(1.5),
                &ink,
            );
        }
        line(
            &mut pm,
            s2(x - w * 0.30),
            s2(vy + h * 0.42),
            s2(x + w * 0.30),
            s2(vy + h * 0.42),
            s2(0.9),
            &faint,
        );
        // feed strut to the focus
        let f = w * 0.55;
        let (fx, fy) = (x + f * aim.cos(), vy + f * aim.sin());
        line(&mut pm, s2(x), s2(vy), s2(fx), s2(fy), s2(1.1), &ink);
        fill_circle(&mut pm, s2(fx), s2(fy), s2(2.0), &ink);
        foci.push((fx, fy));
    }

    // baseline web: every pair correlated, the longest ruled heavier
    let mut best = (0usize, 1usize, 0.0f32);
    for i in 0..foci.len() {
        for j in (i + 1)..foci.len() {
            let d = ((foci[i].0 - foci[j].0).powi(2) + (foci[i].1 - foci[j].1).powi(2)).sqrt();
            if d > best.2 {
                best = (i, j, d);
            }
        }
    }
    for i in 0..foci.len() {
        for j in (i + 1)..foci.len() {
            let (x0, y0) = foci[i];
            let (x1, y1) = foci[j];
            let d = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
            if d < 70.0 {
                continue;
            }
            if (i == best.0 && j == best.1) || (i == best.1 && j == best.0) {
                line(&mut pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(1.7), &ink);
                let (mx, my) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
                fill_circle(&mut pm, s2(mx), s2(my), s2(2.2), &ink);
                stroke_circle(&mut pm, s2(mx), s2(my), s2(5.0), s2(0.9), &ghost);
            } else {
                line(&mut pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(0.7), &ghost);
            }
        }
    }

    // desert floor + hatch
    let gpts: Vec<(f32, f32)> = (0..=16usize)
        .map(|k| {
            (
                s2(44.0 + 512.0 * k as f32 / 16.0),
                s2(ground + (rng.f64().sin() * 2.0) as f32),
            )
        })
        .collect();
    polyline(&mut pm, &gpts, s2(2.4), &ink);
    for i in 0..26usize {
        let x = 54.0 + 492.0 * i as f32 / 25.0;
        line(&mut pm, s2(x), s2(ground + 3.0), s2(x - 6.0), s2(ground + 11.0), s2(0.9), &ghost);
    }
    // control shed at the array's end
    stroke_rect(&mut pm, s2(50.0), s2(ground - 24.0), s2(30.0), s2(24.0), s2(1.4), &ink);
    let roof = [
        (s2(46.0), s2(ground - 24.0)),
        (s2(65.0), s2(ground - 36.0)),
        (s2(84.0), s2(ground - 24.0)),
    ];
    polyline(&mut pm, &roof, s2(1.6), &ink);
    line(&mut pm, s2(65.0), s2(ground), s2(65.0), s2(ground - 11.0), s2(1.0), &faint);
    pm
}

// ---------------------------------------------------------------------------
// 22. VOYAGER — stacked frequency dials of the plasma-wave receiver
// ---------------------------------------------------------------------------

/// Stacked frequency dials, one per epoch: each a rule with a logarithmic
/// tick field, a sparkline trace and a needle; the needles are strung
/// into a single tuning curve, the golden record hums at lower-left, and
/// one dial reads out in accent.
fn voyager(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.45), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let rows = rng.int(8, 11) as usize; // 8..=10 dials
    let (y0, y1) = (74.0, 506.0);
    let step = (y1 - y0) / (rows as f32 - 1.0);
    let (lx, rx) = (118.0, 544.0);
    let acc_row = rng.below(rows);

    // epoch rail (launch clock) at the left
    dashed_line(&mut pm, 64.0, y0 - 10.0, 64.0, y1 + 10.0, 6.0, 0.9, &ghost);

    let mut tips: Vec<(f32, f32)> = Vec::new();
    for k in 0..rows {
        let y = y0 + step * k as f32;
        let (rp, rw) = if k == acc_row { (&accent, 2.6f32) } else { (&ink, 1.9f32) };
        // leader from the epoch rail
        dashed_line(&mut pm, 64.0, y, lx - 14.0, y, 5.0, 0.8, &faint);
        line(&mut pm, s2(58.0), s2(y), s2(64.0), s2(y), s2(1.1), &ink);
        fill_circle(&mut pm, s2(64.0), s2(y), s2(1.5), &ghost);
        // the dial rule
        line(&mut pm, s2(lx), s2(y), s2(rx), s2(y), s2(rw), rp);
        // logarithmic tick field, crowding at the low end
        let nt = rng.int(26, 44) as usize;
        for i in 0..nt {
            let t = i as f32 / (nt as f32 - 1.0);
            let x = lx + (rx - lx) * t * t;
            let h = if i % 5 == 0 { 7.0 } else { 3.2 };
            line(&mut pm, s2(x), s2(y - h), s2(x), s2(y), s2(1.0), rp);
        }
        // sparkline trace riding above the rule
        let sa = rng.uniform_f32(3.0, 7.5);
        let sl = rng.uniform_f32(46.0, 110.0);
        let sph = rng.uniform_f32(0.0, TAU);
        let spts: Vec<(f32, f32)> = (0..=44usize)
            .map(|i| {
                let t = i as f32 / 44.0;
                let x = lx + (rx - lx) * t;
                let env = (t * (1.0 - t) * 4.0).max(0.0);
                (s2(x), s2(y - 10.0 - sa * env * (TAU * x / sl + sph).sin()))
            })
            .collect();
        polyline(&mut pm, &spts, s2(0.95), &faint);
        // needle
        let u = rng.uniform_f32(0.06, 0.94);
        let nx = lx + (rx - lx) * u;
        line(&mut pm, s2(nx), s2(y - 14.0), s2(nx), s2(y + 14.0), s2(2.0), rp);
        fill_circle(&mut pm, s2(nx), s2(y), s2(2.6), rp);
        stroke_circle(&mut pm, s2(nx), s2(y), s2(6.5), s2(0.9), &faint);
        tips.push((nx, y));
    }
    // the tuning curve strung through every needle
    let cpts: Vec<(f32, f32)> = tips.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
    polyline(&mut pm, &cpts, s2(1.6), &ink);

    // bottom frequency scale
    line(&mut pm, s2(lx), s2(544.0), s2(rx), s2(544.0), s2(2.2), &ink);
    for i in 0..25usize {
        let x = lx + (rx - lx) * i as f32 / 24.0;
        let l = if i % 4 == 0 { 8.0 } else { 4.0 };
        line(&mut pm, s2(x), s2(544.0), s2(x), s2(544.0 + l), s2(1.1), &ink);
    }
    // golden-record grooves at the lower-left margin
    for k in 0..4usize {
        let r = 7.0 + 6.5 * k as f32;
        let pts = arc_pts(92.0, 548.0, r, PI * 0.15, PI * 0.95, 20);
        polyline(&mut pm, &pts, s2(1.0), &ghost);
    }
    fill_circle(&mut pm, s2(92.0), s2(548.0), s2(2.2), &ink);
    stroke_circle(&mut pm, s2(92.0), s2(548.0), s2(4.6), s2(1.0), &faint);
    pm
}

// ---------------------------------------------------------------------------
// 23. HOROSCOPE WHEEL — nativity wheel with aspect lines
// ---------------------------------------------------------------------------

/// A nativity wheel: zodiac rim in twelve bands, planets ringed inside,
/// and the aspect web — every pair a ghost thread, the true aspects
/// (trine, square, sextile, opposition, conjunction) ruled strong — with
/// the ascendant axis cutting through in accent.
fn horoscope_wheel(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let thread = solid_a(pal.muted, 0.24);
    let accent = solid(pal.accent);

    let (cx, cy) = (300.0, 300.0);
    let r_rim = 246.0;
    let r_sign = 208.0;
    let r_pl = 188.0;
    let r_ch = 156.0;

    fill_circle(&mut pm, s2(cx), s2(cy), s2(r_rim - 2.0), &solid_a(pal.ink, 0.035));

    // rim + sign bands
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(r_rim), s2(2.8), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(r_sign), s2(1.0), &faint);
    let a0 = rng.uniform_f32(0.0, TAU);
    for i in 0..12usize {
        let a = a0 + TAU * i as f32 / 12.0;
        line(
            &mut pm,
            s2(cx + r_sign * a.cos()),
            s2(cy + r_sign * a.sin()),
            s2(cx + r_rim * a.cos()),
            s2(cy + r_rim * a.sin()),
            s2(1.1),
            &faint,
        );
        // band glyph: three ticks and a dot
        let mid = a0 + TAU * (i as f32 + 0.5) / 12.0;
        for k in 0..3usize {
            let aa = mid + (k as f32 - 1.0) * 0.045;
            line(
                &mut pm,
                s2(cx + (r_sign + 9.0) * aa.cos()),
                s2(cy + (r_sign + 9.0) * aa.sin()),
                s2(cx + (r_sign + 17.0) * aa.cos()),
                s2(cy + (r_sign + 17.0) * aa.sin()),
                s2(1.1),
                &ink,
            );
        }
        fill_circle(
            &mut pm,
            s2(cx + (r_sign + 26.0) * mid.cos()),
            s2(cy + (r_sign + 26.0) * mid.sin()),
            s2(1.4),
            &ghost,
        );
    }
    // degree ticks on the rim
    for i in 0..72usize {
        let a = a0 + TAU * i as f32 / 72.0;
        let l = if i % 6 == 0 { 8.0 } else { 4.0 };
        line(
            &mut pm,
            s2(cx + (r_rim - l) * a.cos()),
            s2(cy + (r_rim - l) * a.sin()),
            s2(cx + r_rim * a.cos()),
            s2(cy + r_rim * a.sin()),
            s2(0.9),
            &faint,
        );
    }

    // planets on their longitudes
    let n_pl = rng.int(9, 13) as usize; // 9..=12
    let mut lons: Vec<f32> = Vec::new();
    for _ in 0..n_pl {
        lons.push(rng.uniform_f32(0.0, TAU));
    }
    for (i, &lo) in lons.iter().enumerate() {
        let (px, py) = (cx + r_pl * lo.cos(), cy + r_pl * lo.sin());
        fill_circle(&mut pm, s2(px), s2(py), s2(3.2), &ink);
        line(
            &mut pm,
            s2(cx + (r_pl + 6.0) * lo.cos()),
            s2(cy + (r_pl + 6.0) * lo.sin()),
            s2(cx + (r_sign - 4.0) * lo.cos()),
            s2(cy + (r_sign - 4.0) * lo.sin()),
            s2(1.0),
            &faint,
        );
        for k in 0..(i % 3) {
            let aa = lo + PI / 2.0;
            fill_circle(
                &mut pm,
                s2(px + (6.0 + 5.0 * k as f32) * aa.cos()),
                s2(py + (6.0 + 5.0 * k as f32) * aa.sin()),
                s2(1.1),
                &ghost,
            );
        }
    }

    // the aspect web
    let aspects = [0.0f32, PI / 3.0, PI / 2.0, 2.0 * PI / 3.0, PI];
    for i in 0..lons.len() {
        for j in (i + 1)..lons.len() {
            let (ax, ay) = (cx + r_ch * lons[i].cos(), cy + r_ch * lons[i].sin());
            let (bx, by) = (cx + r_ch * lons[j].cos(), cy + r_ch * lons[j].sin());
            let mut d = (lons[i] - lons[j]).abs();
            d = d % TAU;
            if d > PI {
                d = TAU - d;
            }
            let mut kind = -1i32;
            for (k, &asp) in aspects.iter().enumerate() {
                if (d - asp).abs() < 0.12 {
                    kind = k as i32;
                }
            }
            match kind {
                3 => {
                    // trine: the strong chord
                    line(&mut pm, s2(ax), s2(ay), s2(bx), s2(by), s2(2.2), &ink);
                }
                2 => {
                    // square: double-ruled
                    let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt().max(1.0);
                    let (ux, uy) = (-(by - ay) / len, (bx - ax) / len);
                    for sgn in [-1.0f32, 1.0] {
                        line(
                            &mut pm,
                            s2(ax + ux * 1.9 * sgn),
                            s2(ay + uy * 1.9 * sgn),
                            s2(bx + ux * 1.9 * sgn),
                            s2(by + uy * 1.9 * sgn),
                            s2(1.4),
                            &ink,
                        );
                    }
                }
                1 => {
                    // sextile: dotted
                    dashed_line(&mut pm, ax, ay, bx, by, 6.5, 1.3, &ink);
                }
                4 => {
                    // opposition: dashed through the middle of the figure
                    let (ax, ay) = (cx + r_pl * lons[i].cos(), cy + r_pl * lons[i].sin());
                    let (bx, by) = (cx + r_pl * lons[j].cos(), cy + r_pl * lons[j].sin());
                    dashed_line(&mut pm, ax, ay, bx, by, 8.0, 1.7, &ink);
                }
                0 => {
                    // conjunction: a linking arc
                    let (mut s0, mut s1) = (lons[i], lons[j]);
                    if ((s1 - s0) % TAU + TAU) % TAU > PI {
                        s0 = lons[j];
                        s1 = lons[i];
                    }
                    let pts = arc_pts(cx, cy, r_ch, s0, s1, 24);
                    polyline(&mut pm, &pts, s2(1.6), &ink);
                }
                _ => {
                    // minor thread of the full graph
                    line(&mut pm, s2(ax), s2(ay), s2(bx), s2(by), s2(0.7), &thread);
                }
            }
        }
    }

    // ascendant axis in accent (with the MC axis ghosted perpendicular)
    let asc = rng.uniform_f32(0.0, TAU);
    for sgn in [-1.0f32, 1.0] {
        let ex = cx + 232.0 * asc.cos() * sgn;
        let ey = cy + 232.0 * asc.sin() * sgn;
        line(&mut pm, s2(cx), s2(cy), s2(ex), s2(ey), s2(1.5), &accent);
        stroke_circle(&mut pm, s2(ex), s2(ey), s2(4.2), s2(1.3), &accent);
    }
    for sgn in [-1.0f32, 1.0] {
        let ex = cx + 226.0 * (asc + PI / 2.0).cos() * sgn;
        let ey = cy + 226.0 * (asc + PI / 2.0).sin() * sgn;
        dashed_line(&mut pm, cx, cy, ex, ey, 7.0, 0.9, &ghost);
    }
    // earth at the centre of it all
    fill_circle(&mut pm, s2(cx), s2(cy), s2(5.5), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(10.5), s2(1.1), &faint);
    pm
}

// ---------------------------------------------------------------------------
// 24. SPACECRAFT — ground tracks over a graticule
// ---------------------------------------------------------------------------

/// An orbit atlas sheet: a graticule frame with dashed parallels and a
/// solid equator, ground tracks swinging across it — ascending nodes
/// filled, descending open — while two spacecraft ride their tracks with
/// dashed coverage footprints, the accented one sweeping widest.
fn spacecraft(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let ghost = solid_a(pal.muted, 0.5);
    let accent = solid(pal.accent);

    let (fx, fy, fw, fh) = (70.0, 80.0, 460.0, 440.0);
    let eq = fy + fh * 0.5;

    fill_rect(&mut pm, s2(fx), s2(fy), s2(fw), s2(fh), &solid_a(pal.ink, 0.03));
    stroke_rect(&mut pm, s2(fx), s2(fy), s2(fw), s2(fh), s2(2.4), &ink);
    for j in 1..5usize {
        let y = fy + fh * j as f32 / 5.0;
        if (y - eq).abs() > 1.0 {
            dashed_line(&mut pm, fx, y, fx + fw, y, 9.0, 0.8, &ghost);
        }
    }
    for k in 1..8usize {
        let x = fx + fw * k as f32 / 8.0;
        dashed_line(&mut pm, x, fy, x, fy + fh, 9.0, 0.8, &ghost);
    }
    line(&mut pm, s2(fx), s2(eq), s2(fx + fw), s2(eq), s2(1.6), &faint);
    // faint field stars inside the map
    for _ in 0..18 {
        let x = rng.uniform_f32(fx + 8.0, fx + fw - 8.0);
        let y = rng.uniform_f32(fy + 8.0, fy + fh - 8.0);
        if (y - eq).abs() < 6.0 {
            continue;
        }
        fill_circle(
            &mut pm,
            s2(x),
            s2(y),
            s2(rng.uniform_f32(0.6, 1.5)),
            &solid_a(pal.ink, rng.uniform_f32(0.25, 0.55)),
        );
    }

    // ground tracks
    let nt = rng.int(3, 6) as usize; // 3..=5 tracks
    let mut tracks: Vec<Vec<(f32, f32)>> = Vec::new();
    for t in 0..nt {
        let amp = rng.uniform_f32(56.0, 126.0);
        let lam = rng.uniform_f32(190.0, 340.0);
        let ph = rng.uniform_f32(0.0, TAU);
        let drift = rng.uniform_f32(-0.16, 0.16);
        let mut lpts: Vec<(f32, f32)> = Vec::with_capacity(73);
        for k in 0..=72usize {
            let x = fx + 4.0 + (fw - 8.0) * k as f32 / 72.0;
            let y = (eq + amp * (TAU * (x - fx) / lam + ph).sin() + drift * (x - 300.0))
                .clamp(fy + 14.0, fy + fh - 14.0);
            lpts.push((x, y));
        }
        let paint = if t == 0 {
            &ink
        } else {
            &solid(lerp(pal.ink, pal.muted, 0.3))
        };
        let w = if t == 0 { 1.9 } else { 1.4 };
        let dev: Vec<(f32, f32)> = lpts.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
        polyline(&mut pm, &dev, s2(w), paint);
        // equator crossings: ascending filled, descending open
        for k in 1..lpts.len() {
            let (xa, ya) = lpts[k - 1];
            let (xb, yb) = lpts[k];
            if (ya - eq) * (yb - eq) < 0.0 {
                let t2 = (eq - ya) / (yb - ya + 1e-9);
                let x = xa + (xb - xa) * t2;
                if yb < ya {
                    fill_circle(&mut pm, s2(x), s2(eq), s2(2.0), &ink);
                } else {
                    stroke_circle(&mut pm, s2(x), s2(eq), s2(2.4), s2(1.1), &ink);
                }
            }
        }
        tracks.push(lpts);
    }

    // spacecraft riding the first two tracks
    for (t, track) in tracks.iter().enumerate().take(2) {
        if track.len() < 20 {
            continue;
        }
        let idx = (10 + rng.below(track.len() - 15)).min(track.len() - 1);
        let (px, py) = track[idx];
        let is_acc = t == 0;
        let (bp, pp) = if is_acc { (&accent, &accent) } else { (&ink, &ghost) };
        // nadir line down to the sub-point
        dashed_line(&mut pm, px, py - 34.0, px, py - 5.0, 4.5, 0.9, pp);
        fill_circle(&mut pm, s2(px), s2(py), s2(1.8), bp);
        // coverage footprint at the sub-point
        let fr = if is_acc {
            rng.uniform_f32(44.0, 58.0)
        } else {
            rng.uniform_f32(34.0, 44.0)
        };
        let dashes = ((fr / 3.2) as i64).clamp(10, 20);
        if is_acc {
            dashed_circle(&mut pm, px, py, fr, dashes, 1.2, &accent);
        } else {
            dashed_circle(&mut pm, px, py, fr, dashes, 1.0, &ghost);
        }
        // the satellite itself, above its ground point
        let (gx, gy) = (px, py - 46.0);
        fill_rect(&mut pm, s2(gx - 4.0), s2(gy - 3.0), s2(8.0), s2(6.0), bp);
        fill_rect(&mut pm, s2(gx - 17.0), s2(gy - 1.8), s2(10.0), s2(3.6), bp);
        fill_rect(&mut pm, s2(gx + 7.0), s2(gy - 1.8), s2(10.0), s2(3.6), bp);
        line(&mut pm, s2(gx), s2(gy + 3.0), s2(gx), s2(gy + 9.0), s2(1.0), bp);
        stroke_circle(&mut pm, s2(gx), s2(gy + 11.5), s2(2.4), s2(1.0), bp);
    }

    // margin rulers: latitude ticks left, longitude ticks below
    for j in 0..=10usize {
        let y = fy + fh * j as f32 / 10.0;
        let l = if j == 5 { 9.0 } else { 5.0 };
        line(&mut pm, s2(fx - l), s2(y), s2(fx), s2(y), s2(1.1), &ink);
    }
    for k in 0..=10usize {
        let x = fx + fw * k as f32 / 10.0;
        let l = if k == 5 { 9.0 } else { 5.0 };
        line(&mut pm, s2(x), s2(fy + fh), s2(x), s2(fy + fh + l), s2(1.1), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 25. NEBULA MAP — deep field with exposure steps
// ---------------------------------------------------------------------------

/// A deep-field plate in stepped exposures: five panels, each deeper look
/// revealing more and fainter stars, until faint fuzzies surface in the
/// deepest frames — one of them ringed in accent: the discovery.
fn nebula_map(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let ghost = solid_a(pal.muted, 0.5);
    let faint = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.7);
    let accent = solid(pal.accent);

    let panels = 5usize;
    let (px0, pw, gap) = (56.0, 92.0, 8.0);
    let (top, bot) = (66.0, 494.0);
    // the discovery's position, fixed in the deepest panel
    let acc_fx = px0 + (pw + gap) * 4.0 + rng.uniform_f32(18.0, pw - 18.0);
    let acc_fy = rng.uniform_f32(96.0, bot - 60.0);
    for i in 0..panels {
        let x = px0 + (pw + gap) * i as f32;
        stroke_rect(&mut pm, s2(x), s2(top), s2(pw), s2(bot - top), s2(1.6), &ink);
        // star count ramps with exposure; magnitudes bias fainter
        let n = (14.0 * 1.85f32.powi(i as i32)).round() as usize; // 14..=164
        for _ in 0..n {
            let ux = rng.uniform_f32(x + 6.0, x + pw - 6.0);
            let uy = rng.uniform_f32(top + 6.0, bot - 6.0);
            let m = rng.f64();
            let bias = 1.0 - 0.20 * i as f32;
            let r = ((0.7 + 2.3 * (m * m) as f32) * bias).max(0.55);
            let c = if rng.bernoulli(0.25) { pal.muted } else { pal.ink };
            fill_circle(
                &mut pm,
                s2(ux),
                s2(uy),
                s2(r),
                &solid_a(c, rng.uniform_f32(0.3, 0.95)),
            );
        }
        // faint fuzzies surface from the third panel
        if i >= 2 {
            let nf = i - 1;
            for f in 0..nf {
                let is_acc = i == 4 && f == 0;
                let fr = if is_acc {
                    rng.uniform_f32(20.0, 30.0)
                } else {
                    rng.uniform_f32(15.0, 28.0)
                };
                let fx = if is_acc {
                    acc_fx
                } else {
                    rng.uniform_f32(x + 16.0, x + pw - 16.0)
                };
                let fy = if is_acc {
                    acc_fy
                } else {
                    rng.uniform_f32(92.0, bot - 44.0)
                };
                fill_circle(&mut pm, s2(fx), s2(fy), s2(fr), &solid_a(pal.ink, 0.055));
                fill_circle(&mut pm, s2(fx), s2(fy), s2(fr * 0.45), &solid_a(pal.ink, 0.05));
                fill_circle(&mut pm, s2(fx), s2(fy), s2(1.6), &ink);
                stroke_circle(&mut pm, s2(fx), s2(fy), s2(fr * 0.62), s2(0.8), &ghost);
                let nh = 4 + (fr as usize) / 8;
                for _ in 0..nh {
                    let a = rng.uniform_f32(0.0, TAU);
                    let rr = fr * rng.uniform_f32(0.7, 0.95);
                    fill_circle(
                        &mut pm,
                        s2(fx + rr * a.cos()),
                        s2(fy + rr * a.sin()),
                        s2(rng.uniform_f32(0.7, 1.4)),
                        &solid_a(pal.ink, 0.5),
                    );
                }
                if is_acc {
                    stroke_circle(
                        &mut pm,
                        s2(fx),
                        s2(fy),
                        s2(fr * 0.62 + 8.0),
                        s2(1.5),
                        &accent,
                    );
                    spikes(&mut pm, fx, fy, fr * 0.62 + 12.0, fr * 0.62 + 22.0, 1.2, &accent);
                }
            }
        }
    }
    // exposure-step bars + baseline
    let base_y = 560.0;
    line(
        &mut pm,
        s2(px0),
        s2(base_y),
        s2(px0 + (pw + gap) * 4.0 + pw),
        s2(base_y),
        s2(1.8),
        &ink,
    );
    for i in 0..panels {
        let x = px0 + (pw + gap) * i as f32;
        let h = 12.0 * 1.45f32.powi(i as i32); // 12..=53
        fill_rect(
            &mut pm,
            s2(x + pw * 0.5 - 8.0),
            s2(base_y - h),
            s2(16.0),
            s2(h),
            &ink,
        );
        // exposure ticks under each bar
        for k in 0..=i {
            let tx = x + pw * 0.5 - 7.0 + 3.5 * k as f32;
            line(&mut pm, s2(tx), s2(base_y + 5.0), s2(tx), s2(base_y + 10.0), s2(0.9), &faint);
        }
    }
    // top hairline + panel index dots
    dashed_line(
        &mut pm,
        px0,
        50.0,
        px0 + (pw + gap) * 4.0 + pw,
        50.0,
        7.0,
        0.9,
        &ghost,
    );
    for i in 0..panels {
        let x = px0 + (pw + gap) * i as f32 + pw * 0.5;
        fill_circle(&mut pm, s2(x), s2(44.0), s2(1.6), &ghost);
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
