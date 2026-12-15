//! FAMILY: wave — oscillation & sound.
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * periodic motion as draftsmanship: harmonics stacked, waves ruled,
//!     every plate annotated like an instrument chart (rulers, ticks,
//!     registration marks, one measured dimension)
//!   * tone carries frequency: heavier ink for slower/lower motion,
//!     hairlines for fine oscillation; translucent washes for amplitude
//!   * one accent moment per plate — the live crest, the brightest fringe,
//!     the loudest pipe — everything else stays ink/muted
//!   * figure-ground clarity: a wave figure claims the plate, the paper
//!     breathes around it
//!
//! Every engine is a DISTINCT algorithm (not a parameter tweak of another
//! engine in this file) and draws seeded variation from the Pcg64 stream
//! so different books get different oscillations.

use crate::canvas::{
    contour_segments, fill_circle, fill_rect, fill_rounded_rect, line, polyline,
    solid, solid_a, stroke_circle, stroke_rect,
};
use crate::palette::{lerp, Palette, Rgb};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2};
use tiny_skia::Pixmap;

// const FAMILY: &str = "wave";
// const FAMILY_LABEL: &str = "OSCILLATION & SOUND";

pub static DEFS: &[EngineDef] = &[
        EngineDef {
            name: "wave_harmonograph_pair",
            label: "HARMONOGRAPH PAIR - PHASE MIRRORED",
            families: &["rye", "sepia", "bone"],
            draw: harmonograph_pair,
        },
        EngineDef {
            name: "wave_standing",
            label: "STANDING WAVES - NODE LOCK",
            families: &["coldblue", "glacier", "salt"],
            draw: standing,
        },
        EngineDef {
            name: "wave_chladni",
            label: "CHLADNI PLATE - SAND FIGURES",
            families: &["sepia", "rye", "warmgray"],
            draw: chladni,
        },
        EngineDef {
            name: "wave_interference_grid",
            label: "TWO-SLIT FIELD - FRINGE SCREEN",
            families: &["ice", "coldblue", "salt"],
            draw: interference_grid,
        },
        EngineDef {
            name: "wave_beats",
            label: "BEAT PATTERN - ENVELOPE LACE",
            families: &["destijl", "carnelian", "bone"],
            draw: beats,
        },
        EngineDef {
            name: "wave_fourier",
            label: "FOURIER SERIES - SQUARE BUILDUP",
            families: &["indigo", "ultramarine", "night"],
            draw: fourier,
        },
        EngineDef {
            name: "wave_envelope_stack",
            label: "ENVELOPE STACK - AD SUSTAIN",
            families: &["forest", "moss", "meadow"],
            draw: envelope_stack,
        },
        EngineDef {
            name: "wave_spectrogram",
            label: "SPECTROGRAM RIDGE - FORMANT RIVERS",
            families: &["abyss", "night", "indigo"],
            draw: spectrogram,
        },
        EngineDef {
            name: "wave_oscilloscope",
            label: "SCOPE TRACES - TRIGGERED SWEEP",
            families: &["night", "abyss", "charcoal"],
            draw: oscilloscope,
        },
        EngineDef {
            name: "wave_ripple_pond",
            label: "POND RIPPLES - RAINDROP NESTING",
            families: &["glacier", "ice", "salt"],
            draw: ripple_pond,
        },
        EngineDef {
            name: "wave_lissajous_bow",
            label: "LISSAJOUS BOW - SINGLE FIGURE",
            families: &["destijl", "oxblood", "plum"],
            draw: lissajous_bow,
        },
        EngineDef {
            name: "wave_dispersion",
            label: "DISPERSION FAN - WAVEGROUP SPREAD",
            families: &["coldblue", "glacier", "ice"],
            draw: dispersion,
        },
        EngineDef {
            name: "wave_breaking",
            label: "BREAKING WAVE - CREST CURL",
            families: &["glacier", "abyss", "night"],
            draw: breaking,
        },
        EngineDef {
            name: "wave_harmonic_rose",
            label: "HARMONIC ROSE - RADIUS MODULATION",
            families: &["plum", "sakura", "oxblood"],
            draw: harmonic_rose,
        },
        EngineDef {
            name: "wave_metronome",
            label: "METRONOME FIELD - PENDULUM PHASE",
            families: &["sepia", "rye", "warmgray"],
            draw: metronome,
        },
        EngineDef {
            name: "wave_doppler",
            label: "DOPPLER FRONTS - MOVING SOURCE",
            families: &["salt", "ice", "indigo"],
            draw: doppler,
        },
        EngineDef {
            name: "wave_organ",
            label: "ORGAN PIPE - STANDING COLUMNS",
            families: &["charcoal", "night", "oxblood"],
            draw: organ,
        },
        EngineDef {
            name: "wave_string_modes",
            label: "STRING VIBRATION MODES - BOWED",
            families: &["carnelian", "oxblood", "sepia"],
            draw: string_modes,
        },
        EngineDef {
            name: "wave_tide",
            label: "TIDE CHART - SEMIDIURNAL CURVES",
            families: &["coldblue", "glacier", "salt"],
            draw: tide,
        },
        EngineDef {
            name: "wave_seiche",
            label: "SEICHE SLOSH - BASIN MODES",
            families: &["glacier", "coldblue", "indigo"],
            draw: seiche,
        },
        EngineDef {
            name: "wave_soliton",
            label: "SOLITON TRAIN - KDV PULSES",
            families: &["coldblue", "abyss", "indigo"],
            draw: soliton,
        },
        EngineDef {
            name: "wave_pure_sine",
            label: "WHISTLE TONE - PURE SINE DRAFT",
            families: &["ivory", "bone", "salt"],
            draw: pure_sine,
        },
        EngineDef {
            name: "wave_helmholtz",
            label: "HELMHOLTZ RESONANCE - AIR SPRING",
            families: &["verdigris", "sepia", "rye"],
            draw: helmholtz,
        },
        EngineDef {
            name: "wave_modulation",
            label: "AM/FM PLATES - SIDE BANDS",
            families: &["ultramarine", "indigo", "night"],
            draw: modulation,
        },
        EngineDef {
            name: "wave_click_track",
            label: "CLICK GRID - TEMPO MAP",
            families: &["bone", "salt", "noir"],
            draw: click_track,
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

// ---------------------------------------------------------------------------
// 1. HARMONOGRAPH PAIR — two pendulum figures, the right one a phase mirror
//    of the left and ghosted; the ink figure dies into an accent trail.
//    (Distinct from the classic single damped harmonograph: a mirrored
//    specimen-comparison plate.)
// ---------------------------------------------------------------------------

fn harmonograph_pair(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let ghost = solid_a(pal.muted, 0.5);
    let acc = solid(pal.accent);
    let fx = rng.uniform_f32(2.0, 3.6);
    let mut fy = rng.uniform_f32(2.0, 3.6);
    if (fy - fx).abs() < 0.4 {
        fy += 0.6;
    }
    let px = rng.uniform_f32(0.0, TAU);
    let py = rng.uniform_f32(0.0, TAU);
    let damp = rng.uniform_f32(0.55, 1.15);
    let r = rng.uniform_f32(102.0, 126.0);
    let cy = 292.0 + rng.uniform_f32(-14.0, 14.0);
    let turns = rng.uniform_f32(5.0, 8.0);
    let n = 2400usize;
    for (cx, mirror, is_ghost) in [(192.0f32, false, false), (408.0f32, true, true)] {
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(n);
        for i in 0..n {
            let t = turns * TAU * (i as f32) / (n as f32);
            let d = (-damp * t / (turns * TAU)).exp();
            let sg = if mirror { -1.0 } else { 1.0 };
            let x = cx + sg * r * (fx * t + px).sin() * d;
            let y = cy + r * (fy * t + py).sin() * d;
            pts.push((x, y));
        }
        if is_ghost {
            polyline(&mut pm, &sp(&pts), s2(1.25), &ghost);
        } else {
            polyline(&mut pm, &sp(&pts), s2(1.8), &ink);
            // accent: where the pendulum finally dies
            let tail: Vec<(f32, f32)> = pts[n - 150..].to_vec();
            polyline(&mut pm, &sp(&tail), s2(2.3), &acc);
        }
    }
    // dashed mirror axis between the two figures
    let div: Vec<(f32, f32)> = (0..=20)
        .map(|i| (300.0, 150.0 + 290.0 * i as f32 / 20.0))
        .collect();
    dashed(&mut pm, &div, 1.0, pal.muted, 0.4, 3, 3);
    // registration corners around the pair block
    for &(cxx, cyy) in &[(70.0, 134.0), (530.0, 134.0), (70.0, 450.0), (530.0, 450.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 14.0, pal.muted, 0.7);
    }
    // baseline with end ticks under each figure
    let late = solid_a(pal.muted, 0.65);
    for cxx in [192.0f32, 408.0f32] {
        let yb = 450.0;
        line(&mut pm, s2(cxx - 44.0), s2(yb), s2(cxx + 44.0), s2(yb), s2(1.2), &late);
        for e in [-44.0f32, 44.0] {
            line(&mut pm, s2(cxx + e), s2(yb - 4.0), s2(cxx + e), s2(yb + 4.0), s2(1.0), &late);
        }
        fill_circle(&mut pm, s2(cxx), s2(yb), s2(1.8), &late);
    }
    pm
}

// ---------------------------------------------------------------------------
// 2. STANDING WAVES — mode shapes locked between end pins; dashed envelope,
//    solid instantaneous shape, node dots, accent antinode crests on one row.
// ---------------------------------------------------------------------------

fn standing(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let rows = 6usize;
    let x0 = 92.0;
    let x1 = 508.0;
    let w = x1 - x0;
    let top = 116.0;
    let bot = 482.0;
    let step = (bot - top) / (rows as f32 - 1.0);
    let acc_row = rng.below(rows);
    for i in 0..rows {
        let nmode = i + 1;
        let yc = top + step * i as f32;
        let amp = (46.0 - 3.5 * i as f32) * rng.uniform_f32(0.9, 1.1);
        let psi = rng.uniform_f32(0.0, TAU);
        let base = solid_a(pal.muted, 0.3);
        line(&mut pm, s2(x0 - 14.0), s2(yc), s2(x1 + 14.0), s2(yc), s2(0.9), &base);
        // dashed envelopes
        let env: Vec<(f32, f32)> = (0..=140)
            .map(|k| {
                let u = k as f32 / 140.0;
                (x0 + u * w, yc - amp * (nmode as f32 * PI * u).sin())
            })
            .collect();
        dashed(&mut pm, &env, 1.25, pal.muted, 0.6, 5, 4);
        let env2: Vec<(f32, f32)> = env.iter().map(|&(x, y)| (x, 2.0 * yc - y)).collect();
        dashed(&mut pm, &env2, 1.25, pal.muted, 0.6, 5, 4);
        // instantaneous shape
        let pts: Vec<(f32, f32)> = (0..=160)
            .map(|k| {
                let u = k as f32 / 160.0;
                (x0 + u * w, yc - amp * (nmode as f32 * PI * u).sin() * psi.cos())
            })
            .collect();
        polyline(&mut pm, &sp(&pts), s2(3.0), &ink);
        // node dots
        for k in 1..nmode {
            let u = k as f32 / nmode as f32;
            fill_circle(&mut pm, s2(x0 + u * w), s2(yc), s2(2.9), &ink);
        }
        // antinode crests — accent on one row only
        for k in 0..nmode {
            let u = (k as f32 + 0.5) / nmode as f32;
            let paint = if i == acc_row { &acc } else { &ink };
            let pv = solid_a(pal.ink, 0.3);
            line(&mut pm, s2(x0 + u * w), s2(yc - amp), s2(x0 + u * w), s2(yc + amp), s2(1.1), &pv);
            fill_circle(&mut pm, s2(x0 + u * w), s2(yc - amp), s2(2.4), paint);
        }
        // end pins
        fill_circle(&mut pm, s2(x0), s2(yc), s2(3.0), &ink);
        fill_circle(&mut pm, s2(x1), s2(yc), s2(3.0), &ink);
        // mode tally at the left margin
        for k in 0..nmode {
            let yy = yc - 8.0 + (k as f32 - (nmode as f32 - 1.0) / 2.0) * 9.0;
            fill_circle(&mut pm, s2(66.0), s2(yy), s2(1.6), &ink);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 3. CHLADNI PLATE — sand accumulating on the nodal lines of a vibrated
//    plate: faint nodal contours under a field of jittered sand dots,
//    bolted corners, one plate border. Sand density ~ proximity to a node.
// ---------------------------------------------------------------------------

fn chladni(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let g = 176usize;
    let (x0, y0, x1, y1) = (84.0f32, 84.0f32, 516.0f32, 516.0f32);
    let mut ms = [0i32; 3];
    let mut ns = [0i32; 3];
    let mut ws = [0f32; 3];
    for k in 0..3 {
        ms[k] = 1 + rng.below(5) as i32;
        ns[k] = 1 + rng.below(5) as i32;
        if k > 0 && ms[k] == ms[k - 1] && ns[k] == ns[k - 1] {
            ms[k] = 6 - ms[k];
        }
        ws[k] = rng.uniform_f32(0.55, 1.0) * if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
    }
    let mut field = vec![0f32; g * g];
    let mut zmax = 1e-9f32;
    for j in 0..g {
        let v = j as f32 / (g - 1) as f32;
        for i in 0..g {
            let u = i as f32 / (g - 1) as f32;
            let mut z = 0f32;
            for k in 0..3 {
                z += ws[k]
                    * (ms[k] as f32 * PI * u).cos()
                    * (ns[k] as f32 * PI * v).cos();
            }
            field[j * g + i] = z;
            zmax = zmax.max(z.abs());
        }
    }
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    stroke_rect(&mut pm, s2(x0), s2(y0), s2(x1 - x0), s2(y1 - y0), s2(2.0), &ink);
    // faint nodal lines under the sand
    let segs = contour_segments(&field, g, g, 0.0);
    let cl = solid_a(pal.ink, 0.32);
    let sc = |gg: f32| x0 + gg / (g - 1) as f32 * (x1 - x0);
    for (a, b, c, d) in &segs {
        line(
            &mut pm,
            s2(sc(*a)),
            s2(sc(*b)),
            s2(sc(*c)),
            s2(sc(*d)),
            s2(0.9),
            &cl,
        );
    }
    // sand: dots near the nodal set, denser the closer to zero
    let thr = 0.11 * zmax;
    for j in 0..g {
        for i in 0..g {
            let z = field[j * g + i].abs();
            if z < thr {
                let u = i as f32 / (g - 1) as f32;
                let v = j as f32 / (g - 1) as f32;
                let jx = rng.uniform_f32(-1.1, 1.1);
                let jy = rng.uniform_f32(-1.1, 1.1);
                let a = 0.25 + 0.7 * (1.0 - z / thr);
                let p = solid_a(pal.ink, a);
                fill_circle(
                    &mut pm,
                    s2(x0 + u * (x1 - x0) + jx),
                    s2(y0 + v * (y1 - y0) + jy),
                    s2(0.85 + rng.uniform_f32(0.0, 0.5)),
                    &p,
                );
            }
        }
    }
    // corner bolts
    for &(bx, by) in &[
        (x0 + 19.0, y0 + 19.0),
        (x1 - 19.0, y0 + 19.0),
        (x0 + 19.0, y1 - 19.0),
        (x1 - 19.0, y1 - 19.0),
    ] {
        stroke_circle(&mut pm, s2(bx), s2(by), s2(8.0), s2(1.5), &acc);
        fill_circle(&mut pm, s2(bx), s2(by), s2(1.8), &acc);
    }
    pm
}

// ---------------------------------------------------------------------------
// 4. TWO-SLIT FIELD — incident plane waves, an inked double-slit barrier,
//    muted wavefront arcs, hyperbolic fringe maxima, and a measuring screen
//    with intensity ticks at the right edge.
// ---------------------------------------------------------------------------

fn interference_grid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let bx = 210.0 + rng.uniform_f32(-14.0, 14.0);
    let sy1 = 252.0 + rng.uniform_f32(-16.0, 6.0);
    let sy2 = 348.0 + rng.uniform_f32(-6.0, 16.0);
    let (top, bot) = (126.0f32, 474.0f32);
    // incident plane waves (left field)
    let mut x = 78.0;
    let mut k = 0;
    while x < bx - 12.0 {
        let a = 0.42 - 0.2 * ((k % 3) as f32) / 3.0;
        let p = solid_a(pal.muted, a);
        line(&mut pm, s2(x), s2(top + 26.0), s2(x), s2(bot - 26.0), s2(1.1), &p);
        x += 13.0;
        k += 1;
    }
    // wavefront arcs from each slit
    for &sy in &[sy1, sy2] {
        let mut r = 26.0;
        let mut i = 0;
        while r < 340.0 {
            let alpha = (0.5 - i as f32 * 0.045).max(0.1);
            let p = solid_a(pal.muted, alpha);
            let pts = arc_pts(bx, sy, r, -1.35, 1.35, 48);
            polyline(&mut pm, &sp(&pts), s2(1.15), &p);
            r += 27.0 + i as f32 * 2.0;
            i += 1;
        }
    }
    // barrier (two gaps)
    fill_rect(&mut pm, s2(bx - 4.0), s2(top), s2(8.0), s2(sy1 - 12.0 - top), &ink);
    fill_rect(
        &mut pm,
        s2(bx - 4.0),
        s2(sy1 + 12.0),
        s2(8.0),
        s2((sy2 - 12.0) - (sy1 + 12.0)),
        &ink,
    );
    fill_rect(&mut pm, s2(bx - 4.0), s2(sy2 + 12.0), s2(8.0), s2(bot - (sy2 + 12.0)), &ink);
    // slit center ticks
    let tick = solid_a(pal.ink, 0.8);
    for &sy in &[sy1, sy2] {
        line(&mut pm, s2(bx - 11.0), s2(sy), s2(bx + 11.0), s2(sy), s2(1.2), &tick);
    }
    // hyperbolic fringes |r1 - r2| = m*lambda
    let f = sy2 - sy1;
    let syc = (sy1 + sy2) / 2.0;
    let lam = f * rng.uniform_f32(0.20, 0.30);
    let mmax = ((f / lam).floor() as i32).min(5).max(1);
    // m = 0: the straight central maximum, accented
    line(&mut pm, s2(bx + 10.0), s2(syc), s2(524.0), s2(syc), s2(2.0), &acc);
    for m in 1..=mmax {
        let c = m as f32 * lam;
        let a2 = (c / 2.0) * (c / 2.0);
        let b2 = (f / 2.0) * (f / 2.0) - a2;
        if b2 <= 1.0 {
            continue;
        }
        let mut pts = Vec::new();
        let mut dy = -170.0;
        while dy <= 170.0 {
            let xo = (c / 2.0) * (1.0 + dy * dy / b2).sqrt();
            pts.push((bx + xo, syc + dy));
            dy += 5.0;
        }
        let wfr = if m == 1 { 1.8 } else { 1.35 };
        polyline(&mut pm, &sp(&pts), s2(wfr), &ink);
    }
    // measuring screen with intensity ticks
    let scr = solid_a(pal.ink, 0.85);
    line(&mut pm, s2(536.0), s2(top), s2(536.0), s2(bot), s2(2.2), &scr);
    let mut yy = top;
    while yy <= bot {
        let r1 = ((536.0 - bx) * (536.0 - bx) + (yy - sy1) * (yy - sy1)).sqrt();
        let r2 = ((536.0 - bx) * (536.0 - bx) + (yy - sy2) * (yy - sy2)).sqrt();
        let inten = (PI * (r1 - r2) / lam).cos().powi(2);
        let tl = 4.0 + 13.0 * inten;
        let paint = if inten > 0.85 { &acc } else { &scr };
        line(&mut pm, s2(536.0 - tl), s2(yy), s2(536.0), s2(yy), s2(1.3), paint);
        yy += 6.0;
    }
    pm
}

// ---------------------------------------------------------------------------
// 5. BEAT PATTERN — two close frequencies summed: carrier in ink inside an
//    accent envelope, the interior combed with a translucent lace fill,
//    beat nodes dropped to a ruler below.
// ---------------------------------------------------------------------------

fn beats(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let x0 = 64.0;
    let x1 = 536.0;
    let w = x1 - x0;
    let cy = 300.0;
    let nbeat = rng.uniform_f32(2.1, 3.1);
    let df = 2.0 * PI * nbeat / w;
    let fc = rng.uniform_f32(0.10, 0.14);
    let a = rng.uniform_f32(62.0, 78.0);
    // lace fill: vertical hairlines clipped to the envelope
    let mut x = x0;
    while x <= x1 {
        let e = 2.0 * a * (df * (x - x0) / 2.0).cos().abs();
        let p = solid_a(pal.muted, 0.2);
        line(&mut pm, s2(x), s2(cy - e), s2(x), s2(cy + e), s2(1.0), &p);
        x += 3.4;
    }
    // envelope
    for sgn in [-1.0f32, 1.0] {
        let pts: Vec<(f32, f32)> = (0..=200)
            .map(|k| {
                let xx = x0 + w * k as f32 / 200.0;
                let e = 2.0 * a * (df * (xx - x0) / 2.0).cos().abs();
                (xx, cy + sgn * e)
            })
            .collect();
        polyline(&mut pm, &sp(&pts), s2(2.3), &acc);
    }
    // carrier
    let car: Vec<(f32, f32)> = (0..=600)
        .map(|k| {
            let xx = x0 + w * k as f32 / 600.0;
            (
                xx,
                cy + a * ((fc * (xx - x0)).sin() + ((fc + df) * (xx - x0)).sin()),
            )
        })
        .collect();
    polyline(&mut pm, &sp(&car), s2(1.6), &ink);
    // centre axis
    let axis: Vec<(f32, f32)> = (0..=40)
        .map(|k| (x0 + w * k as f32 / 40.0, cy))
        .collect();
    dashed(&mut pm, &axis, 0.9, pal.muted, 0.5, 4, 4);
    // beat nodes dropped to the ruler
    let drop = solid_a(pal.muted, 0.5);
    let mut k = 0;
    loop {
        let xn = x0 + PI * (1.0 + 2.0 * k as f32) / df;
        if xn > x1 - 6.0 || k > 8 {
            break;
        }
        fill_circle(&mut pm, s2(xn), s2(cy), s2(2.4), &acc);
        line(&mut pm, s2(xn), s2(cy + 10.0), s2(xn), s2(466.0), s2(0.9), &drop);
        fill_circle(&mut pm, s2(xn), s2(468.0), s2(1.8), &drop);
        k += 1;
    }
    // ruler
    line(&mut pm, s2(x0), s2(472.0), s2(x1), s2(472.0), s2(1.5), &ink);
    // amplitude dimension at the left edge (measured drafting style)
    let xd = x0 + 10.0;
    let dim = solid_a(pal.muted, 0.7);
    line(&mut pm, s2(xd), s2(cy - 2.0 * a), s2(xd), s2(cy), s2(1.0), &dim);
    for &(yy, dir) in &[(cy - 2.0 * a, -1.0f32), (cy, 1.0f32)] {
        line(&mut pm, s2(xd - 5.0), s2(yy), s2(xd + 5.0), s2(yy), s2(1.0), &dim);
        let ang = if dir < 0.0 { -PI / 2.0 } else { PI / 2.0 };
        arrow_head(&mut pm, xd, yy, ang, 7.0, 1.0, pal.muted);
    }
    pm
}

// ---------------------------------------------------------------------------
// 6. FOURIER SERIES — partial sums of a square wave, N = 1,3,5,7,9,11
//    stacked as instrument rows; the final partial accented over the dashed
//    ideal square, harmonic-amplitude ticks at the right margin.
// ---------------------------------------------------------------------------

fn fourier(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let rows = 6usize;
    let x0 = 96.0;
    let x1 = 504.0;
    let w = x1 - x0;
    let top = 116.0;
    let step = 372.0 / 5.0;
    let amp = 27.0 * rng.uniform_f32(0.94, 1.06);
    for i in 0..rows {
        let yc = top + step * i as f32;
        let is_last = i == rows - 1;
        let base = solid_a(pal.muted, 0.35);
        line(&mut pm, s2(x0 - 12.0), s2(yc), s2(x1 + 12.0), s2(yc), s2(0.9), &base);
        // discontinuity guides (interior jumps of the 3-period square)
        for d in 1..3 {
            let xd = x0 + w * d as f32 / 3.0;
            let g = solid_a(pal.muted, 0.22);
            line(&mut pm, s2(xd), s2(yc - amp - 14.0), s2(xd), s2(yc + amp + 14.0), s2(0.9), &g);
        }
        // partial sum
        let pts: Vec<(f32, f32)> = (0..=240)
            .map(|k| {
                let xx = x0 + w * k as f32 / 240.0;
                let phi = 2.0 * PI * 3.0 * (k as f32) / 240.0;
                let mut s = 0.0f32;
                for t in 0..=i {
                    let kk = (1 + 2 * t) as f32;
                    s += (kk * phi).sin() / kk;
                }
                (xx, yc - amp * 4.0 / PI * s)
            })
            .collect();
        if is_last {
            polyline(&mut pm, &sp(&pts), s2(2.2), &acc);
            // the ideal square, dashed, behind the accent partial
            let sq: Vec<(f32, f32)> = (0..=240)
                .map(|k| {
                    let xx = x0 + w * k as f32 / 240.0;
                    let phi = 2.0 * PI * 3.0 * (k as f32) / 240.0;
                    let s = if phi.sin() >= 0.0 { 1.0 } else { -1.0 };
                    (xx, yc - amp * s)
                })
                .collect();
            dashed(&mut pm, &sq, 1.1, pal.muted, 0.5, 4, 3);
        } else {
            polyline(&mut pm, &sp(&pts), s2(1.5), &ink);
        }
        // harmonic amplitude ticks at the right margin
        for t in 0..=i {
            let kk = (1 + 2 * t) as f32;
            let tl = 22.0 / kk;
            let yy = yc - (t as f32 - i as f32 / 2.0) * 6.0;
            line(&mut pm, s2(x1 + 10.0), s2(yy), s2(x1 + 10.0 + tl), s2(yy), s2(1.2), &ink);
        }
        // row pin
        fill_circle(&mut pm, s2(x0 - 4.0), s2(yc), s2(2.2), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 7. ENVELOPE STACK — ADSR amplitude envelopes of many notes, organ-stop
//    style: attack/decay/sustain/release outlines per lane, sustain level
//    dashed, note-duration bars beneath, time ruler below. The loudest
//    stop is accented.
// ---------------------------------------------------------------------------

fn envelope_stack(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let rows = 9 + rng.below(3);
    let x0 = 84.0;
    let xw = 436.0;
    let top = 104.0;
    let bot = 488.0;
    let lane = (bot - top) / rows as f32;
    let loudest = rng.below(rows);
    for i in 0..rows {
        let yb = top + lane * (i as f32 + 0.72);
        let peak = lane * rng.uniform_f32(0.52, 0.84);
        let sus = peak * rng.uniform_f32(0.35, 0.75);
        let dur = rng.uniform_f32(0.62, 1.0);
        let xe = x0 + dur * xw;
        let att = rng.uniform_f32(0.06, 0.16);
        let dec = rng.uniform_f32(0.08, 0.2);
        let rel = rng.uniform_f32(0.07, 0.18);
        let ax = x0 + att * xw;
        let dx = ax + dec * xw;
        let rx = xe - rel * xw;
        let env = vec![(x0, yb), (ax, yb - peak), (dx, yb - sus), (rx, yb - sus), (xe, yb)];
        let paint = if i == loudest { &acc } else { &ink };
        let lw = if i == loudest { 2.6 } else { 2.0 };
        polyline(&mut pm, &sp(&env), s2(lw), paint);
        // sustain-level reference dash
        let susline: Vec<(f32, f32)> = (0..=20)
            .map(|k| (ax + (rx - ax) * k as f32 / 20.0, yb - sus))
            .collect();
        dashed(&mut pm, &susline, 1.0, pal.muted, 0.45, 4, 4);
        // note-duration bar
        let bar = solid_a(pal.ink, 0.75);
        fill_rect(&mut pm, s2(x0), s2(yb + 6.0), s2((xe - x0).max(6.0)), s2(3.0), &bar);
        // onset tick
        let on = solid_a(pal.muted, 0.5);
        line(&mut pm, s2(x0), s2(yb + 2.0), s2(x0), s2(yb - peak - 8.0), s2(1.0), &on);
        // peak dot + release pin
        fill_circle(&mut pm, s2(ax), s2(yb - peak), s2(2.6), paint);
        fill_circle(&mut pm, s2(xe), s2(yb), s2(2.0), &ink);
    }
    // time ruler
    let ruler = solid_a(pal.ink, 0.8);
    line(&mut pm, s2(x0), s2(510.0), s2(x0 + xw), s2(510.0), s2(1.4), &ruler);
    for k in 0..=8 {
        let xx = x0 + xw * k as f32 / 8.0;
        let tl = if k % 4 == 0 { 8.0 } else { 4.0 };
        line(&mut pm, s2(xx), s2(510.0), s2(xx), s2(510.0 - tl), s2(1.1), &ruler);
    }
    // amplitude scale at the left margin
    for k in 0..=3 {
        let yy = 488.0 - 384.0 * k as f32 / 3.0;
        line(&mut pm, s2(66.0), s2(yy), s2(74.0), s2(yy), s2(1.0), &ruler);
    }
    pm
}

// ---------------------------------------------------------------------------
// 8. SPECTROGRAM RIDGE — a dark spectrogram: wandering formant rivers as
//    thick translucent bands (one accented), faint harmonic combs as time
//    columns, frequency gridlines and time ticks.
// ---------------------------------------------------------------------------

fn spectrogram(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let x0 = 70.0;
    let x1 = 530.0;
    let y0 = 104.0;
    let y1 = 500.0;
    // frequency gridlines
    let grid = solid_a(pal.muted, 0.25);
    for k in 0..=5 {
        let yy = y0 + (y1 - y0) * k as f32 / 5.0;
        line(&mut pm, s2(x0), s2(yy), s2(x1), s2(yy), s2(0.8), &grid);
    }
    // time ticks
    let mut x = x0;
    while x <= x1 {
        line(&mut pm, s2(x), s2(y0 - 6.0), s2(x), s2(y0), s2(0.9), &grid);
        line(&mut pm, s2(x), s2(y1), s2(x), s2(y1 + 6.0), s2(0.9), &grid);
        x += 57.0;
    }
    // harmonic combs: faint time columns, brighter pulses
    let mut x = x0 + 5.0;
    let mut i = 0usize;
    while x < x1 {
        let a = if i % 4 == 0 { 0.24 } else { 0.09 };
        let comb = solid_a(pal.ink, a);
        line(&mut pm, s2(x), s2(y0), s2(x), s2(y1), s2(1.0), &comb);
        if i % 4 == 0 {
            fill_circle(&mut pm, s2(x), s2(y1 + 10.0), s2(2.0), &comb);
        }
        x += 11.0;
        i += 1;
    }
    // formant rivers
    let nb = 3 + rng.below(2);
    let ybase = [158.0f32, 252.0, 344.0, 428.0];
    for b in 0..nb {
        let yb = ybase[b] + rng.uniform_f32(-14.0, 14.0);
        let a1 = rng.uniform_f32(10.0, 26.0);
        let a2 = rng.uniform_f32(8.0, 20.0);
        let w1 = rng.uniform_f32(0.010, 0.020);
        let w2 = rng.uniform_f32(0.025, 0.050);
        let p1 = rng.uniform_f32(0.0, TAU);
        let p2 = rng.uniform_f32(0.0, TAU);
        let pts: Vec<(f32, f32)> = (0..=120)
            .map(|k| {
                let xx = x0 + (x1 - x0) * k as f32 / 120.0;
                let yy = (yb + a1 * (w1 * xx + p1).sin() + a2 * (w2 * xx + p2).sin())
                    .clamp(y0 + 12.0, y1 - 12.0);
                (xx, yy)
            })
            .collect();
        let thick = rng.uniform_f32(7.0, 11.0);
        if b == 0 {
            // the singing formant
            let p = solid_a(pal.accent, 0.42);
            polyline(&mut pm, &sp(&pts), s2(thick), &p);
            let hi = rng.below(120);
            let acc = solid(pal.accent);
            fill_circle(&mut pm, s2(pts[hi].0), s2(pts[hi].1), s2(3.2), &acc);
        } else {
            let c = lerp(pal.ink, pal.muted, 0.35);
            let p = solid_a(c, 0.34);
            polyline(&mut pm, &sp(&pts), s2(thick), &p);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 9. SCOPE TRACES — an oscilloscope screen: graticule with crosshair ticks,
//    several triggered sweeps (all starting phase-locked at the left), one
//    beam accented, beam dots at the ends, trigger marker at the edge.
// ---------------------------------------------------------------------------

fn oscilloscope(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let x0 = 84.0;
    let y0 = 116.0;
    let x1 = 516.0;
    let y1 = 484.0;
    // graticule
    let grid = solid_a(pal.muted, 0.28);
    for c in 0..=10 {
        let xx = x0 + (x1 - x0) * c as f32 / 10.0;
        line(&mut pm, s2(xx), s2(y0), s2(xx), s2(y1), s2(0.8), &grid);
    }
    for r in 0..=8 {
        let yy = y0 + (y1 - y0) * r as f32 / 8.0;
        line(&mut pm, s2(x0), s2(yy), s2(x1), s2(yy), s2(0.8), &grid);
    }
    // center axes with calibration ticks
    let ax = solid_a(pal.muted, 0.5);
    line(&mut pm, s2(x0), s2(300.0), s2(x1), s2(300.0), s2(1.0), &ax);
    line(&mut pm, s2(300.0), s2(y0), s2(300.0), s2(y1), s2(1.0), &ax);
    for c in 0..=10 {
        let xx = x0 + (x1 - x0) * c as f32 / 10.0;
        line(&mut pm, s2(xx), s2(297.0), s2(xx), s2(303.0), s2(0.9), &ax);
    }
    for r in 0..=8 {
        let yy = y0 + (y1 - y0) * r as f32 / 8.0;
        line(&mut pm, s2(297.0), s2(yy), s2(303.0), s2(yy), s2(0.9), &ax);
    }
    // screen frame
    let frame = solid(pal.ink);
    stroke_rect(&mut pm, s2(x0), s2(y0), s2(x1 - x0), s2(y1 - y0), s2(1.8), &frame);
    // traces, all triggered (phase-locked at the left edge)
    let ntr = 4 + rng.below(4);
    let acc_i = rng.below(ntr);
    for t in 0..ntr {
        let cyc = rng.uniform_f32(2.5, 6.5);
        let amp = rng.uniform_f32(50.0, 130.0);
        let off = rng.uniform_f32(-26.0, 26.0);
        let shape = rng.below(3);
        let pts: Vec<(f32, f32)> = (0..=300)
            .map(|k| {
                let xx = x0 + (x1 - x0) * k as f32 / 300.0;
                let u = k as f32 / 300.0;
                let ph = TAU * cyc * u;
                let v = match shape {
                    0 => ph.sin(),
                    1 => 0.8 * ph.sin() + 0.25 * (3.0 * ph).sin(),
                    _ => ph.sin() * (1.0 - 0.25 * u),
                };
                (xx, (300.0 + off - amp * v).clamp(y0 + 8.0, y1 - 8.0))
            })
            .collect();
        if t == acc_i {
            let p = solid(pal.accent);
            polyline(&mut pm, &sp(&pts), s2(2.2), &p);
        } else {
            let al = rng.uniform_f32(0.45, 0.85);
            let p = solid_a(pal.ink, al);
            polyline(&mut pm, &sp(&pts), s2(1.5), &p);
        }
        let dot = solid_a(pal.ink, 0.85);
        fill_circle(&mut pm, s2(pts[0].0), s2(pts[0].1), s2(2.2), &dot);
        fill_circle(&mut pm, s2(pts[300].0), s2(pts[300].1), s2(2.6), &dot);
    }
    // trigger marker at the left edge
    let acc = solid(pal.accent);
    line(&mut pm, s2(x0 + 6.0), s2(288.0), s2(x0 + 6.0), s2(312.0), s2(2.0), &acc);
    arrow_head(&mut pm, x0 + 6.0, 288.0, PI / 2.0, 8.0, 1.6, pal.accent);
    pm
}

// ---------------------------------------------------------------------------
// 10. POND RIPPLES — droplet impact rings: arcs with organic gaps fading
//     outward, nested secondary droplets and splash dots at one accented
//     impact, a faint sheet ripple crossing the whole plate.
// ---------------------------------------------------------------------------

fn ripple_pond(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let n_imp = 3 + rng.below(2);
    let mut centers: Vec<(f32, f32)> = Vec::new();
    let mut tries = 0;
    while centers.len() < n_imp && tries < 60 {
        tries += 1;
        let c = (rng.uniform_f32(150.0, 450.0), rng.uniform_f32(150.0, 450.0));
        if centers
            .iter()
            .all(|&(x, y)| ((x - c.0) * (x - c.0) + (y - c.1) * (y - c.1)).sqrt() > 150.0)
        {
            centers.push(c);
        }
    }
    if centers.is_empty() {
        centers.push((300.0, 300.0));
    }
    let acc_i = rng.below(centers.len());
    for (ci, &(cx, cy)) in centers.iter().enumerate() {
        let nrings = 7 + rng.below(5);
        let r0 = rng.uniform_f32(13.0, 20.0);
        let ring_sp = rng.uniform_f32(17.0, 24.0);
        for k in 0..nrings {
            let r = r0 + ring_sp * k as f32;
            let alpha = (0.75 - 0.06 * k as f32).max(0.18);
            let p = solid_a(pal.ink, alpha);
            let w = (2.3 - 0.14 * k as f32).max(0.9);
            let gap = rng.uniform_f32(0.35, 0.9);
            let a0 = rng.uniform_f32(0.0, TAU);
            let pts = arc_pts(cx, cy, r, a0 + gap, a0 + TAU - gap, 96);
            polyline(&mut pm, &sp(&pts), s2(w), &p);
        }
        if ci == acc_i {
            fill_circle(&mut pm, s2(cx), s2(cy), s2(4.0), &acc);
            line(&mut pm, s2(cx - 8.0), s2(cy), s2(cx + 8.0), s2(cy), s2(1.1), &acc);
            line(&mut pm, s2(cx), s2(cy - 8.0), s2(cx), s2(cy + 8.0), s2(1.1), &acc);
            // nested secondary droplet rings
            for r in [4.5f32, 8.5] {
                stroke_circle(&mut pm, s2(cx), s2(cy), s2(r), s2(1.1), &acc);
            }
        } else {
            fill_circle(&mut pm, s2(cx), s2(cy), s2(3.0), &ink);
        }
    }
    // one big sheet ripple + falling drops from the accent impact
    if let Some(&(cx, cy)) = centers.get(acc_i) {
        let pts = arc_pts(cx, cy, rng.uniform_f32(230.0, 280.0), 0.15, TAU - 0.15, 160);
        let p = solid_a(pal.muted, 0.14);
        polyline(&mut pm, &sp(&pts), s2(2.4), &p);
        let d = solid_a(pal.muted, 0.6);
        for _ in 0..4 {
            let dx = cx + rng.uniform_f32(-30.0, 30.0);
            let dy = cy - rng.uniform_f32(70.0, 130.0);
            line(&mut pm, s2(dx), s2(dy), s2(dx), s2(dy + 9.0), s2(1.6), &d);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 11. LISSAJOUS BOW — one large undamped Lissajous figure, drawn in
//     phase-shaded segments (ink toward muted around the loop) with
//     speed-weighted stroke, a construction ring with dial ticks, and a
//     single accented bow segment.
// ---------------------------------------------------------------------------

fn lissajous_bow(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let pairs = [
        (3f32, 2f32),
        (5.0, 4.0),
        (7.0, 6.0),
        (4.0, 3.0),
        (5.0, 2.0),
        (7.0, 4.0),
        (5.0, 3.0),
        (8.0, 3.0),
    ];
    let (fx, fy) = pairs[rng.below(pairs.len())];
    let ph = rng.uniform_f32(0.0, TAU);
    let cx = 300.0;
    let cy = 300.0;
    let r = rng.uniform_f32(196.0, 216.0);
    let nseg = 28;
    let npt = 64;
    let bow_seg = rng.below(nseg);
    let mut vmax = 1e-9f32;
    for q in 0..=npt {
        let t = TAU * q as f32 / npt as f32;
        let v = ((fx * t).cos() * (fx * t).cos() + (fy * t + ph).cos() * (fy * t + ph).cos())
            .sqrt();
        vmax = vmax.max(v);
    }
    for s in 0..nseg {
        let mut pts = Vec::with_capacity(npt + 1);
        for q in 0..=npt {
            let t = TAU * (s as f32 + q as f32 / npt as f32) / nseg as f32;
            let x = cx + r * (fx * t).sin();
            let y = cy + r * (fy * t + ph).sin();
            pts.push((x, y));
        }
        // speed at segment mid -> stroke weight (slow corners run thick)
        let tm = TAU * (s as f32 + 0.5) / nseg as f32;
        let vm = ((fx * tm).cos() * (fx * tm).cos() + (fy * tm + ph).cos() * (fy * tm + ph).cos())
            .sqrt();
        let w = 1.0 + 1.9 * (1.0 - vm / vmax.max(1e-9));
        if s == bow_seg {
            let p = solid(pal.accent);
            polyline(&mut pm, &sp(&pts), s2(w + 0.9), &p);
        } else {
            let c = lerp(pal.ink, pal.muted, (s as f64) / (nseg as f64));
            let p = solid(c);
            polyline(&mut pm, &sp(&pts), s2(w), &p);
        }
    }
    // construction ring with dial ticks
    let ring = solid_a(pal.muted, 0.32);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(r), s2(1.0), &ring);
    for k in 0..24 {
        let a = TAU * k as f32 / 24.0;
        line(
            &mut pm,
            s2(cx + (r - 6.0) * a.cos()),
            s2(cy + (r - 6.0) * a.sin()),
            s2(cx + (r + 5.0) * a.cos()),
            s2(cy + (r + 5.0) * a.sin()),
            s2(0.9),
            &ring,
        );
    }
    // phase dot at t = 0
    let acc = solid(pal.accent);
    fill_circle(&mut pm, s2(cx), s2(cy + r * ph.sin()), s2(3.4), &acc);
    // frequency tallies: fx above the bottom edge, fy at the left edge
    let tick = solid_a(pal.ink, 0.8);
    for k in 0..fx as usize {
        let xx = 288.0 + (k as f32 - (fx - 1.0) / 2.0) * 9.0;
        line(&mut pm, s2(xx), s2(556.0), s2(xx), s2(544.0), s2(2.0), &tick);
    }
    for k in 0..fy as usize {
        let yy = 288.0 + (k as f32 - (fy - 1.0) / 2.0) * 9.0;
        line(&mut pm, s2(44.0), s2(yy), s2(56.0), s2(yy), s2(2.0), &tick);
    }
    pm
}

// ---------------------------------------------------------------------------
// 12. DISPERSION FAN — a point source at the left emits crest arcs whose
//     spacing grows outward (long waves travel faster and lead); group
//     envelope dashes ride every few crests, the leading long wave is
//     accented, a goniometer arc measures the fan, and a wavelength legend
//     sits in the lower-left corner.
// ---------------------------------------------------------------------------

fn dispersion(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let sy = 300.0 + rng.uniform_f32(-26.0, 26.0);
    let sx = 88.0 + rng.uniform_f32(-8.0, 8.0);
    let spread = rng.uniform_f32(1.08, 1.30);
    let nc = 13 + rng.below(4);
    let r0 = rng.uniform_f32(24.0, 34.0);
    let rmax = rng.uniform_f32(420.0, 468.0);
    // goniometer arc + ticks around the source
    let prot = solid_a(pal.muted, 0.5);
    let parcs = arc_pts(sx, sy, 66.0, -spread, spread, 64);
    polyline(&mut pm, &sp(&parcs), s2(0.9), &prot);
    for k in 0..=10 {
        let a = -spread + 2.0 * spread * k as f32 / 10.0;
        line(
            &mut pm,
            s2(sx + 60.0 * a.cos()),
            s2(sy + 60.0 * a.sin()),
            s2(sx + 72.0 * a.cos()),
            s2(sy + 72.0 * a.sin()),
            s2(0.9),
            &prot,
        );
    }
    // faint rays
    for k in 0..3 {
        let a = -spread + 2.0 * spread * (k as f32 + 0.5) / 3.0;
        let ray = solid_a(pal.muted, 0.14);
        line(
            &mut pm,
            s2(sx + 40.0 * a.cos()),
            s2(sy + 40.0 * a.sin()),
            s2(sx + 400.0 * a.cos()),
            s2(sy + 400.0 * a.sin()),
            s2(0.8),
            &ray,
        );
    }
    // crest arcs: spacing grows with distance (dispersion)
    for k in 0..nc {
        let u = k as f32 / (nc - 1) as f32;
        let r = r0 + (rmax - r0) * u.powf(1.35);
        if k == nc - 1 {
            // the leading long wave, accented, with period dots
            let pts = arc_pts(sx, sy, r, -spread, spread, 110);
            polyline(&mut pm, &sp(&pts), s2(3.0), &acc);
            for q in 0..7 {
                let a = -spread + 2.0 * spread * (q as f32 + 0.5) / 7.0;
                fill_circle(&mut pm, s2(sx + r * a.cos()), s2(sy + r * a.sin()), s2(2.0), &acc);
            }
        } else {
            let alpha = (0.85 - 0.032 * k as f32).max(0.3);
            let w = (1.0 + 0.13 * k as f32).min(3.2);
            let p = solid_a(pal.ink, alpha);
            let pts = arc_pts(sx, sy, r, -spread, spread, 110);
            polyline(&mut pm, &sp(&pts), s2(w), &p);
        }
        if k % 4 == 2 {
            // group envelope riding ahead of its packet
            let ge = arc_pts(sx, sy, r + 14.0, -spread, spread, 90);
            dashed(&mut pm, &ge, 1.2, pal.muted, 0.55, 12, 9);
        }
    }
    // source + velocity arrow
    fill_circle(&mut pm, s2(sx), s2(sy), s2(4.5), &ink);
    line(&mut pm, s2(sx + 8.0), s2(sy), s2(sx + 26.0), s2(sy), s2(1.8), &ink);
    arrow_head(&mut pm, sx + 26.0, sy, 0.0, 10.0, 1.8, pal.ink);
    // wavelength legend, lower-left corner
    let leg = solid_a(pal.muted, 0.7);
    for q in 0..3 {
        let wl = 16.0 + 14.0 * q as f32;
        let yy = 470.0 + 20.0 * q as f32;
        let pts: Vec<(f32, f32)> = (0..=40)
            .map(|m| {
                let xx = 62.0 + 96.0 * m as f32 / 40.0;
                (xx, yy - 6.0 * (PI * 2.0 * (xx - 62.0) / wl).sin())
            })
            .collect();
        polyline(&mut pm, &sp(&pts), s2(1.3), &leg);
        fill_circle(&mut pm, s2(62.0), s2(yy), s2(1.6), &leg);
    }
    pm
}

// ---------------------------------------------------------------------------
// 13. BREAKING WAVE — nested crest lines rising from the left swell into a
//     tightening spiral curl, spray dots blown off the lip in accent, and
//     receding chop lines on the water below.
// ---------------------------------------------------------------------------

fn breaking(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let nc = 4 + rng.below(2);
    let sxc0 = 366.0 + rng.uniform_f32(-12.0, 12.0);
    let syc0 = 198.0 + rng.uniform_f32(-10.0, 10.0);
    let b = rng.uniform_f32(0.30, 0.38);
    // the crest line: smoothstep swell into a logarithmic spiral curl
    let crest_pts = |k: usize| -> Vec<(f32, f32)> {
        let base_y = 324.0 + 13.0 * k as f32;
        let sxc = sxc0 + 9.0 * k as f32;
        let syc = syc0 + 10.0 * k as f32;
        let r0 = 62.0 - 11.5 * k as f32;
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let sx_start = 62.0;
        let total = 56;
        for q in 0..=total {
            let u = q as f32 / total as f32;
            let x = sx_start + (sxc - sx_start) * u;
            let target = syc - r0;
            let rise = (base_y - target) * (u * u * (3.0 - 2.0 * u));
            pts.push((x, base_y - rise));
        }
        let span = 4.4 - 0.25 * k as f32;
        let nsp = 90;
        for q in 1..=nsp {
            let th = -PI / 2.0 + span * q as f32 / nsp as f32;
            let r = r0 * (-b * (th + PI / 2.0)).exp();
            pts.push((sxc + r * th.cos(), syc + r * th.sin()));
        }
        pts
    };
    for k in 0..nc {
        let pts = crest_pts(k);
        let swell_end = 57;
        let mid = swell_end + 45;
        polyline(&mut pm, &sp(&pts[..=swell_end]), s2((4.4 - 0.3 * k as f32).max(2.4)), &ink);
        polyline(&mut pm, &sp(&pts[swell_end..=mid]), s2(2.9), &ink);
        polyline(&mut pm, &sp(&pts[mid..]), s2(1.6), &ink);
    }
    // spray at the lip of the outermost curl
    let r0 = 62.0;
    let n_spray = 52 + rng.below(24);
    for _ in 0..n_spray {
        let th = rng.uniform_f32(-PI / 2.0, 0.6);
        let rf = if rng.bernoulli(0.22) {
            rng.uniform_f32(1.9, 2.8)
        } else {
            rng.uniform_f32(1.12, 1.7)
        };
        let r = r0 * (-b * (th + PI / 2.0).max(0.0)).exp() * rf;
        let x = sxc0 + r * th.cos();
        let y = syc0 + r * th.sin();
        if x > 40.0 && x < 560.0 && y > 40.0 && y < 560.0 {
            let a = rng.uniform_f32(0.45, 0.95);
            let p = solid_a(pal.accent, a);
            fill_circle(&mut pm, s2(x), s2(y), s2(rng.uniform_f32(0.9, 2.2)), &p);
        }
    }
    // receding chop lines on the water
    for j in 0..6 {
        let yc = 392.0 + 26.5 * j as f32;
        let wl = 92.0 - 12.0 * j as f32;
        let a = (5.6 - 0.7 * j as f32).max(2.2);
        let alpha = (0.55 - 0.06 * j as f32).max(0.28);
        let p = solid_a(pal.muted, alpha);
        let pts: Vec<(f32, f32)> = (0..=110)
            .map(|q| {
                let xx = 62.0 + 476.0 * q as f32 / 110.0;
                (xx, yc + a * (TAU * (xx - 62.0) / wl).sin())
            })
            .collect();
        polyline(&mut pm, &sp(&pts), s2(1.8), &p);
    }
    // foam dashes riding inside the curl tube
    for q in 0..6 {
        let th = -PI / 2.0 + 1.1 * q as f32 / 6.0;
        let rr = 62.0 * (-0.34 * (th + PI / 2.0)).exp() * 0.55;
        let fx = sxc0 + 9.0 + rr * th.cos();
        let fy = syc0 + 10.0 + rr * th.sin();
        let foam = solid_a(pal.muted, 0.55);
        line(
            &mut pm,
            s2(fx - 5.0 * th.sin()),
            s2(fy + 5.0 * th.cos()),
            s2(fx + 5.0 * th.sin()),
            s2(fy - 5.0 * th.cos()),
            s2(1.6),
            &foam,
        );
    }
    // wind ticks in the upper-left
    let wind = solid_a(pal.muted, 0.55);
    for i in 0..3 {
        let x0 = 84.0 + 26.0 * i as f32;
        let y0 = 128.0 + 9.0 * i as f32;
        line(&mut pm, s2(x0), s2(y0), s2(x0 + 16.0), s2(y0 - 8.0), s2(1.2), &wind);
    }
    pm
}

// ---------------------------------------------------------------------------
// 14. HARMONIC ROSE — a polar rose with two radial harmonics over stepped
//     halo washes and dial spokes, ringed by reference circles (one with
//     dial ticks), petal tips dotted in accent.
// ---------------------------------------------------------------------------

fn harmonic_rose(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let cx = 300.0;
    let cy = 300.0;
    let r = rng.uniform_f32(198.0, 216.0);
    let k1 = 3.0 + rng.below(5) as f32; // 3..7
    let k2 = k1 + 1.0 + rng.below(2) as f32;
    let a = 0.58;
    let b = rng.uniform_f32(0.20, 0.28);
    let c = rng.uniform_f32(0.06, 0.11);
    let ph2 = rng.uniform_f32(0.0, TAU);
    let rose = |th: f32| r * (a + b * (k1 * th).cos() + c * (k2 * th + ph2).cos());
    // stepped halo washes — the ink breathes under the figure
    for &(rr, aa) in &[(r * 0.94, 0.045f32), (r * 0.62, 0.045)] {
        let p = solid_a(pal.ink, aa);
        fill_circle(&mut pm, s2(cx), s2(cy), s2(rr), &p);
    }
    // dial spokes: instrument hairlines hugging the modulation
    let spoke = solid_a(pal.muted, 0.30);
    for k in 0..36 {
        let th = TAU * k as f32 / 36.0;
        let r_out = rose(th).max(r * 0.40);
        let r_in = r * 0.30;
        if r_out > r_in + 4.0 {
            line(
                &mut pm,
                s2(cx + r_in * th.cos()),
                s2(cy + r_in * th.sin()),
                s2(cx + r_out * th.cos()),
                s2(cy + r_out * th.sin()),
                s2(1.1),
                &spoke,
            );
        }
    }
    // ghost echoes of the rose, phase rotated and scaled
    for &(sc, al, wdt) in &[(0.72f32, 0.42f32, 2.0f32), (0.48, 0.32, 1.7)] {
        let rotoff = rng.uniform_f32(0.0, TAU);
        let pts: Vec<(f32, f32)> = (0..=800)
            .map(|q| {
                let th = TAU * q as f32 / 800.0;
                let rr = sc * rose(th + rotoff);
                (cx + rr * th.cos(), cy + rr * th.sin())
            })
            .collect();
        let p = solid_a(pal.muted, al);
        polyline(&mut pm, &sp(&pts), s2(wdt), &p);
    }
    // the main rose
    let pts: Vec<(f32, f32)> = (0..=1100)
        .map(|q| {
            let th = TAU * q as f32 / 1100.0;
            (cx + rose(th) * th.cos(), cy + rose(th) * th.sin())
        })
        .collect();
    polyline(&mut pm, &sp(&pts), s2(3.0), &ink);
    // reference rings, the outer with dial ticks
    let rings = [(a + b + c, true), (a, false), (a - b - c, false)];
    for &(rr, ticked) in &rings {
        let p = solid_a(pal.muted, 0.35);
        stroke_circle(&mut pm, s2(cx), s2(cy), s2(r * rr), s2(0.9), &p);
        if ticked {
            for k in 0..24 {
                let th = TAU * k as f32 / 24.0;
                line(
                    &mut pm,
                    s2(cx + r * rr * 0.94 * th.cos()),
                    s2(cy + r * rr * 0.94 * th.sin()),
                    s2(cx + r * rr * 1.06 * th.cos()),
                    s2(cy + r * rr * 1.06 * th.sin()),
                    s2(0.9),
                    &p,
                );
            }
        }
    }
    // petal tips: real local maxima of the modulation, accented
    let n = 1440;
    let mut peaks: Vec<(f32, f32)> = Vec::new();
    let mut prev = rose(0.0);
    let mut rising = false;
    for q in 1..=n {
        let th = TAU * q as f32 / n as f32;
        let cur = rose(th);
        if rising && cur < prev {
            peaks.push((TAU * (q as f32 - 0.5) / n as f32, prev));
        }
        rising = cur > prev;
        prev = cur;
    }
    if let Some(&(_, vmax)) = peaks.iter().max_by(|x, y| {
        x.1.partial_cmp(&y.1).unwrap_or(std::cmp::Ordering::Equal)
    }) {
        let mut chosen: Vec<(f32, f32)> = peaks
            .iter()
            .filter(|&&(_, v)| v > vmax * 0.88)
            .cloned()
            .collect();
        chosen.sort_by(|x, y| {
            y.1.partial_cmp(&x.1).unwrap_or(std::cmp::Ordering::Equal)
        });
        chosen.truncate(k1 as usize);
        for &(th, _) in &chosen {
            fill_circle(
                &mut pm,
                s2(cx + rose(th) * th.cos()),
                s2(cy + rose(th) * th.sin()),
                s2(2.8),
                &acc,
            );
        }
    }
    fill_circle(&mut pm, s2(cx), s2(cy), s2(2.6), &ink);
    pm
}

// ---------------------------------------------------------------------------
// 15. METRONOME FIELD — five metronome cases on a shelf, pendula frozen at
//     random phases with dotted swing arcs; the phase wave threads the bobs,
//     one pendulum accented; a tempo rail below with its setting drop-line.
// ---------------------------------------------------------------------------

fn metronome(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let n = 5usize;
    let shelf_y = 152.0;
    let pivot_y = 176.0;
    let case_bot = 406.0;
    let rod_len = 188.0;
    let acc_i = rng.below(n);
    let mut bobs: Vec<(f32, f32)> = Vec::new();
    let x0 = 96.0 + rng.uniform_f32(-6.0, 6.0);
    for i in 0..n {
        let cx = x0 + 102.0 * i as f32 + rng.uniform_f32(-5.0, 5.0);
        let amp_a = rng.uniform_f32(0.40, 0.58);
        let phase = rng.uniform_f32(0.0, TAU);
        let theta = amp_a * phase.sin();
        // case trapezoid
        let (tw, bw) = (30.0f32, 56.0f32);
        let case_pts = [
            (cx - tw / 2.0, pivot_y - 8.0),
            (cx - bw / 2.0, case_bot),
            (cx + bw / 2.0, case_bot),
            (cx + tw / 2.0, pivot_y - 8.0),
        ];
        polyline(&mut pm, &sp(&case_pts), s2(2.2), &ink);
        line(&mut pm, s2(cx - tw / 2.0), s2(pivot_y - 8.0), s2(cx + tw / 2.0), s2(pivot_y - 8.0), s2(2.2), &ink);
        // slot
        let slot: Vec<(f32, f32)> = (0..=10)
            .map(|q| (cx, pivot_y + 4.0 + 148.0 * q as f32 / 10.0))
            .collect();
        dashed(&mut pm, &slot, 1.0, pal.muted, 0.4, 3, 5);
        // dotted swing arc
        let arc = solid_a(pal.muted, 0.55);
        let nsteps = 11;
        for q in 0..=nsteps {
            let a = -amp_a + 2.0 * amp_a * q as f32 / nsteps as f32;
            let (ax, ay) = (cx + rod_len * a.sin(), pivot_y + rod_len * a.cos());
            if q == 0 || q == nsteps {
                fill_circle(&mut pm, s2(ax), s2(ay), s2(2.4), &arc);
            } else {
                fill_circle(&mut pm, s2(ax), s2(ay), s2(1.2), &arc);
            }
        }
        // pendulum: pivot, rod, bob
        let tipx = cx + rod_len * theta.sin();
        let tipy = pivot_y + rod_len * theta.cos();
        if i == acc_i {
            let p = solid(pal.accent);
            line(&mut pm, s2(cx), s2(pivot_y), s2(tipx), s2(tipy), s2(3.0), &p);
            fill_circle(&mut pm, s2(tipx), s2(tipy), s2(3.2), &p);
        } else {
            line(&mut pm, s2(cx), s2(pivot_y), s2(tipx), s2(tipy), s2(2.4), &ink);
            fill_circle(&mut pm, s2(tipx), s2(tipy), s2(2.6), &ink);
        }
        let bobt = 0.66;
        let bobx = cx + rod_len * bobt * theta.sin();
        let boby = pivot_y + rod_len * bobt * theta.cos();
        let bob_p = if i == acc_i { &acc } else { &ink };
        fill_circle(&mut pm, s2(bobx), s2(boby), s2(8.0), bob_p);
        fill_circle(&mut pm, s2(cx), s2(pivot_y), s2(3.4), &ink);
        bobs.push((bobx, boby));
    }
    // shelf + floor
    line(&mut pm, s2(72.0), s2(shelf_y), s2(528.0), s2(shelf_y), s2(3.0), &ink);
    line(&mut pm, s2(72.0), s2(case_bot + 18.0), s2(528.0), s2(case_bot + 18.0), s2(3.0), &ink);
    for i in 0..n {
        let cx = x0 + 102.0 * i as f32;
        line(&mut pm, s2(cx), s2(shelf_y), s2(cx), s2(shelf_y - 9.0), s2(2.0), &ink);
        line(&mut pm, s2(cx), s2(case_bot + 18.0), s2(cx), s2(case_bot + 27.0), s2(2.0), &ink);
    }
    // phase wave through the bobs
    let wave = solid_a(pal.muted, 0.55);
    polyline(&mut pm, &sp(&bobs), s2(1.5), &wave);
    // tempo rail with scale
    let rail_y = 486.0;
    line(&mut pm, s2(96.0), s2(rail_y), s2(504.0), s2(rail_y), s2(1.6), &ink);
    for k in 0..=12 {
        let xx = 96.0 + 408.0 * k as f32 / 12.0;
        let tl = if k % 4 == 0 { 8.0 } else { 4.0 };
        line(&mut pm, s2(xx), s2(rail_y - tl), s2(xx), s2(rail_y), s2(1.1), &ink);
    }
    // accent metronome's tempo setting: drop line + tick
    let tx = 150.0 + 340.0 * rng.f64() as f32;
    let acc_m = x0 + 102.0 * acc_i as f32;
    let drop: Vec<(f32, f32)> = (0..=8)
        .map(|q| (acc_m + (tx - acc_m) * q as f32 / 8.0, 460.0 - 20.0 * (1.0 - q as f32 / 8.0)))
        .collect();
    dashed(&mut pm, &drop, 1.1, pal.muted, 0.5, 3, 3);
    line(&mut pm, s2(tx - 5.0), s2(rail_y - 12.0), s2(tx + 5.0), s2(rail_y - 12.0), s2(2.0), &acc);
    fill_circle(&mut pm, s2(tx), s2(rail_y - 12.0), s2(2.6), &acc);
    pm
}

// ---------------------------------------------------------------------------
// 16. DOPPLER FRONTS — a source racing to the right emits circular fronts
//     from its past positions (each front with a fainter mid-crest): the
//     wave train compresses ahead, a dashed accent Mach cone, compression
//     ticks on the freshest fronts, and a listener at the right edge.
// ---------------------------------------------------------------------------

fn doppler(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let y0 = 300.0 + rng.uniform_f32(-20.0, 20.0);
    let xs = 288.0 + rng.uniform_f32(-24.0, 24.0);
    let k = rng.uniform_f32(0.55, 0.72); // wave speed / source speed
    let nf = 13 + rng.below(4);
    let dpos = rng.uniform_f32(36.0, 44.0);
    // flight path
    let path_pts: Vec<(f32, f32)> = (0..=10)
        .map(|q| (56.0 + 488.0 * q as f32 / 10.0, y0))
        .collect();
    dashed(&mut pm, &path_pts, 1.0, pal.muted, 0.35, 5, 6);
    // wavefronts, each with a fainter mid-crest behind it
    for i in 1..=nf {
        let cxi = xs - dpos * i as f32;
        let ri = k * dpos * i as f32;
        if ri < 3.0 {
            continue;
        }
        let alpha = (0.62 - 0.02 * i as f32).max(0.32);
        let w = (2.7 - 0.085 * i as f32).max(1.4);
        let pts = arc_pts(cxi, y0, ri, 0.0, TAU, 150);
        polyline(&mut pm, &sp(&pts), s2(w), &solid_a(pal.ink, alpha));
        let rm = ri + k * dpos * 0.5;
        if rm < 520.0 {
            let pts2 = arc_pts(cxi, y0, rm, 0.0, TAU, 150);
            polyline(&mut pm, &sp(&pts2), s2(1.0), &solid_a(pal.ink, alpha * 0.30));
        }
        // past source position dot on the path
        let dot = solid_a(pal.muted, 0.7);
        fill_circle(&mut pm, s2(cxi), s2(y0), s2(1.8), &dot);
    }
    // compression ticks on the three freshest fronts, ahead of the source
    for i in 1..=3usize {
        let cxi = xs - dpos * i as f32;
        let ri = k * dpos * i as f32;
        if ri < 12.0 {
            continue;
        }
        let mut a = -0.62f32;
        while a <= 0.62 {
            let ux = a.cos();
            let uy = a.sin();
            let p = solid_a(pal.ink, 0.7);
            line(
                &mut pm,
                s2(cxi + (ri - 3.5) * ux),
                s2(y0 + (ri - 3.5) * uy),
                s2(cxi + (ri + 3.5) * ux),
                s2(y0 + (ri + 3.5) * uy),
                s2(1.5),
                &p,
            );
            a += 0.16;
        }
    }
    // Mach cone: tangent lines from the source
    let half = (k.min(0.999)).asin();
    let cone_l = 430.0;
    for sgn in [-1.0f32, 1.0] {
        let ang = PI - sgn * half; // backwards from the source
        let pts: Vec<(f32, f32)> = (0..=30)
            .map(|q| {
                let t = 24.0 + (cone_l - 24.0) * q as f32 / 30.0;
                (xs + t * ang.cos(), y0 + t * ang.sin())
            })
            .collect();
        dashed(&mut pm, &pts, 1.7, pal.accent, 0.85, 7, 5);
    }
    // the ray to a listener at the right edge
    let lx = 548.0;
    let ray: Vec<(f32, f32)> = (0..=12)
        .map(|q| (xs + (lx - xs) * q as f32 / 12.0, y0))
        .collect();
    dashed(&mut pm, &ray, 1.0, pal.muted, 0.4, 3, 4);
    // listener marker: double ring + dot
    stroke_circle(&mut pm, s2(lx), s2(y0), s2(9.0), s2(1.8), &ink);
    stroke_circle(&mut pm, s2(lx), s2(y0), s2(3.6), s2(1.4), &ink);
    fill_circle(&mut pm, s2(lx), s2(y0), s2(1.6), &ink);
    // the moving source + velocity arrow
    fill_circle(&mut pm, s2(xs), s2(y0), s2(6.0), &acc);
    line(&mut pm, s2(xs + 10.0), s2(y0), s2(xs + 44.0), s2(y0), s2(2.4), &acc);
    arrow_head(&mut pm, xs + 44.0, y0, 0.0, 11.0, 2.0, pal.accent);
    // frequency dots on the freshest front ahead
    let r1 = k * dpos;
    let c1 = xs - dpos;
    let mut a = -PI / 3.0;
    while a <= PI / 3.0 {
        let p = solid_a(pal.accent, 0.9);
        fill_circle(
            &mut pm,
            s2(c1 + r1 * a.cos()),
            s2(y0 + r1 * a.sin()),
            s2(1.8),
            &p,
        );
        a += PI / 12.0;
    }
    pm
}

// ---------------------------------------------------------------------------
// 17. ORGAN PIPE — a facade of round-topped pipes of stepped length on a
//     wind chest; inside each pipe its standing column (sine mode with node
//     dots), mouths notched at the lip, the principal accented.
// ---------------------------------------------------------------------------

fn organ(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let n = 5 + rng.below(3);
    let pw = 46.0f32;
    let gap = 14.0f32;
    let total_w = n as f32 * pw + (n as f32 - 1.0) * gap;
    let x0 = (600.0 - total_w) / 2.0;
    let chest_y = 500.0;
    let lmax = rng.uniform_f32(330.0, 366.0);
    let lmin = rng.uniform_f32(160.0, 196.0);
    let principal = rng.below(n);
    for i in 0..n {
        let px = x0 + i as f32 * (pw + gap);
        let t = if n == 1 {
            0.0
        } else {
            i as f32 / (n as f32 - 1.0)
        };
        let len = lmax - (lmax - lmin) * t + rng.uniform_f32(-14.0, 14.0);
        let top_y = chest_y - len;
        let cx = px + pw / 2.0;
        // pipe outline with round top
        let cap = arc_pts(cx, top_y + pw / 2.0, pw / 2.0, PI, TAU, 18);
        let mut outline = vec![(px, chest_y), (px, top_y + pw / 2.0)];
        outline.extend(cap);
        outline.push((px + pw, chest_y));
        polyline(&mut pm, &sp(&outline), s2(2.2), &ink);
        // mouth: lip lines + labium notch
        let my = chest_y - 42.0;
        line(&mut pm, s2(px + 5.0), s2(my), s2(px + pw - 5.0), s2(my), s2(1.6), &ink);
        line(&mut pm, s2(px + 5.0), s2(my + 8.0), s2(px + pw - 5.0), s2(my + 8.0), s2(1.6), &ink);
        let labium = solid_a(pal.ink, 0.8);
        line(&mut pm, s2(cx), s2(my + 2.0), s2(cx - 5.0), s2(my + 13.0), s2(1.4), &labium);
        line(&mut pm, s2(cx), s2(my + 2.0), s2(cx + 5.0), s2(my + 13.0), s2(1.4), &labium);
        // standing column mode inside
        let m = 1 + rng.below(2);
        let amp = 13.0;
        let pts: Vec<(f32, f32)> = (0..=90)
            .map(|q| {
                let u = q as f32 / 90.0;
                (
                    cx + amp * (m as f32 * PI * u).sin(),
                    chest_y - 8.0 - u * (len - 22.0),
                )
            })
            .collect();
        if i == principal {
            let p = solid(pal.accent);
            polyline(&mut pm, &sp(&pts), s2(1.9), &p);
            line(&mut pm, s2(px + 3.0), s2(my - 6.0), s2(px + pw - 3.0), s2(my - 6.0), s2(1.8), &p);
        } else {
            let p = solid_a(pal.ink, 0.65);
            polyline(&mut pm, &sp(&pts), s2(1.2), &p);
            for kk in 1..m {
                let u = kk as f32 / m as f32;
                fill_circle(
                    &mut pm,
                    s2(cx),
                    s2(chest_y - 8.0 - u * (len - 22.0)),
                    s2(2.0),
                    &ink,
                );
            }
        }
        // toe
        fill_circle(&mut pm, s2(cx), s2(chest_y - 2.0), s2(2.4), &ink);
    }
    // wind chest
    fill_rect(&mut pm, s2(x0 - 10.0), s2(chest_y), s2(total_w + 20.0), s2(30.0), &ink);
    for k in 0..16 {
        let xx = x0 - 10.0 + (total_w + 20.0) * k as f32 / 15.0;
        line(&mut pm, s2(xx), s2(chest_y + 30.0), s2(xx), s2(chest_y + 38.0), s2(1.4), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 18. STRING VIBRATION MODES — three bowed strings: each mode drawn as a
//     shaded lens of phase ghosts between solid envelopes, a violin bow
//     crossing at the bowing point with an accent contact dot, node pins,
//     and the traveling Helmholtz corner marked.
// ---------------------------------------------------------------------------

fn string_modes(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let x0 = 84.0;
    let x1 = 516.0;
    let wl = x1 - x0;
    for m in 1..=3 {
        let yc = 168.0 + 132.0 * (m - 1) as f32;
        let amp = (58.0 - 8.0 * (m - 1) as f32) * rng.uniform_f32(0.9, 1.1);
        // axis
        let axis: Vec<(f32, f32)> = (0..=20)
            .map(|q| (x0 + wl * q as f32 / 20.0, yc))
            .collect();
        dashed(&mut pm, &axis, 0.8, pal.muted, 0.35, 3, 4);
        // phase ghosts (bowed width shading)
        for g in 0..7 {
            let phi = PI * g as f32 / 7.0;
            let pts: Vec<(f32, f32)> = (0..=110)
                .map(|q| {
                    let u = q as f32 / 110.0;
                    (x0 + u * wl, yc - amp * (m as f32 * PI * u).sin() * phi.cos())
                })
                .collect();
            let p = solid_a(pal.muted, 0.32);
            polyline(&mut pm, &sp(&pts), s2(1.0), &p);
        }
        // solid envelopes
        for sgn in [-1.0f32, 1.0] {
            let pts: Vec<(f32, f32)> = (0..=110)
                .map(|q| {
                    let u = q as f32 / 110.0;
                    (x0 + u * wl, yc - sgn * amp * (m as f32 * PI * u).sin())
                })
                .collect();
            polyline(&mut pm, &sp(&pts), s2(2.2), &ink);
        }
        // node pins
        for kk in 1..m {
            let u = kk as f32 / m as f32;
            fill_circle(&mut pm, s2(x0 + u * wl), s2(yc), s2(2.6), &ink);
        }
        fill_circle(&mut pm, s2(x0), s2(yc), s2(3.8), &ink);
        fill_circle(&mut pm, s2(x1), s2(yc), s2(3.8), &ink);
        // the bow: one diagonal crossing at the bowing point
        let ub = rng.uniform_f32(0.2, 0.35);
        let bx = x0 + ub * wl;
        let by = yc - amp * (m as f32 * PI * ub).sin() * (PI / 4.0).cos();
        let bow_ang = PI / 2.0 - 0.42;
        let hl = 74.0;
        let (dx, dy) = (bow_ang.cos(), bow_ang.sin());
        line(
            &mut pm,
            s2(bx - hl * dx),
            s2(by - hl * dy),
            s2(bx + hl * dx),
            s2(by + hl * dy),
            s2(3.4),
            &ink,
        );
        // bow hair hint
        let hair = solid_a(pal.muted, 0.6);
        line(
            &mut pm,
            s2(bx - hl * dx + 5.0),
            s2(by - hl * dy + 5.0),
            s2(bx + hl * dx + 5.0),
            s2(by + hl * dy + 5.0),
            s2(1.0),
            &hair,
        );
        fill_circle(&mut pm, s2(bx), s2(by), s2(3.4), &acc);
        // traveling Helmholtz corner marker
        if m == 1 {
            let xc = x0 + wl * rng.uniform_f32(0.6, 0.8);
            let corner: Vec<(f32, f32)> = (0..=6)
                .map(|q| (xc, yc - 30.0 + 30.0 * q as f32 / 6.0))
                .collect();
            dashed(&mut pm, &corner, 1.0, pal.muted, 0.5, 2, 3);
            let cd = solid_a(pal.muted, 0.8);
            line(&mut pm, s2(xc - 5.0), s2(yc - 34.0), s2(xc + 5.0), s2(yc - 34.0), s2(1.2), &cd);
            line(&mut pm, s2(xc - 5.0), s2(yc - 40.0), s2(xc + 5.0), s2(yc - 40.0), s2(1.2), &cd);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 19. TIDE CHART — semidiurnal tides through a lunar cycle: two ports (the
//     second ghosted), spring-neap amplitude breathing, MHHW/MSL/MLLW datum
//     lines, day gridlines + a day ruler, moon-phase dots, and the spring
//     high water accented with its drop to the datum.
// ---------------------------------------------------------------------------

fn tide(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let x0 = 68.0;
    let x1 = 532.0;
    let w = x1 - x0;
    let cyc = rng.uniform_f32(22.0, 29.0); // half-oscillations across the window
    let sn = rng.uniform_f32(2.0, 3.0); // spring-neap cycles
    let amp_hi = rng.uniform_f32(74.0, 92.0);
    let amp_lo = amp_hi * rng.uniform_f32(0.28, 0.40);
    let di = rng.uniform_f32(0.10, 0.20); // diurnal inequality
    let phase = rng.uniform_f32(0.0, TAU);
    let cy = 292.0;
    let curve = |u: f32| -> f32 {
        let env = amp_lo + (amp_hi - amp_lo) * (0.5 - 0.5 * (TAU * sn * u).cos()).powi(2);
        env * ((PI * cyc * u + phase).cos() + di * (TAU * sn * u + phase).sin()) / (1.0 + di)
    };
    let main: Vec<(f32, f32)> = (0..=640)
        .map(|k| {
            let u = k as f32 / 640.0;
            (x0 + u * w, cy - curve(u))
        })
        .collect();
    // water body wash under the curve
    for &(ww, aa) in &[(16.0f32, 0.05f32), (8.0, 0.055)] {
        let p = solid_a(pal.ink, aa);
        polyline(&mut pm, &sp(&main), s2(ww), &p);
    }
    // day gridlines
    let nday = 13 + rng.below(3);
    let grid = solid_a(pal.muted, 0.12);
    for i in 1..nday {
        let xx = x0 + w * i as f32 / nday as f32;
        line(
            &mut pm,
            s2(xx),
            s2(cy - amp_hi - 16.0),
            s2(xx),
            s2(cy + amp_hi + 16.0),
            s2(0.9),
            &grid,
        );
    }
    // datum lines: MHHW / MSL / MLLW
    for &dy in &[cy - amp_hi, cy, cy + amp_hi] {
        let pts: Vec<(f32, f32)> = (0..=30)
            .map(|k| (x0 + w * k as f32 / 30.0, dy))
            .collect();
        dashed(&mut pm, &pts, 1.1, pal.muted, 0.5, 5, 4);
        let tick = solid_a(pal.muted, 0.7);
        for e in [x0 - 6.0f32, x1 + 6.0] {
            line(&mut pm, s2(e), s2(dy - 3.5), s2(e), s2(dy + 3.5), s2(1.0), &tick);
        }
    }
    // second port, ghosted, with its own phase lag
    let lag = rng.uniform_f32(0.03, 0.08);
    let gamp = rng.uniform_f32(0.74, 0.88);
    let ghost: Vec<(f32, f32)> = (0..=640)
        .map(|k| {
            let u = k as f32 / 640.0;
            let uu = (u + lag).min(1.0);
            (x0 + u * w, cy - gamp * curve(uu))
        })
        .collect();
    polyline(&mut pm, &sp(&ghost), s2(1.6), &solid_a(pal.muted, 0.5));
    // the principal port
    polyline(&mut pm, &sp(&main), s2(2.2), &ink);
    // spring high water: the highest crest, accented
    if let Some(&(hx, hy)) = main.iter().min_by(|a, b| {
        a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)
    }) {
        fill_circle(&mut pm, s2(hx), s2(hy), s2(3.4), &acc);
        let drop: Vec<(f32, f32)> = (0..=6)
            .map(|q| (hx, hy + (cy - amp_hi - hy - 4.0) * q as f32 / 6.0))
            .collect();
        dashed(&mut pm, &drop, 1.2, pal.accent, 0.8, 3, 3);
        line(&mut pm, s2(hx - 6.0), s2(cy - amp_hi), s2(hx + 6.0), s2(cy - amp_hi), s2(2.0), &acc);
    }
    // moon phases along the top
    let mphase = rng.below(4);
    for j in 0..4usize {
        let mx = x0 + w * (0.125 + 0.25 * j as f32);
        let my = 130.0;
        let kind = (mphase + j) % 4;
        match kind {
            0 => fill_circle(&mut pm, s2(mx), s2(my), s2(4.6), &ink), // new
            2 => stroke_circle(&mut pm, s2(mx), s2(my), s2(4.6), s2(1.6), &ink), // full
            _ => {
                // quarters: ring with the terminator
                stroke_circle(&mut pm, s2(mx), s2(my), s2(4.6), s2(1.4), &solid_a(pal.ink, 0.8));
                line(&mut pm, s2(mx), s2(my - 4.6), s2(mx), s2(my + 4.6), s2(1.2), &solid_a(pal.muted, 0.8));
            }
        }
    }
    // day ruler
    let ry = 498.0;
    line(&mut pm, s2(x0), s2(ry), s2(x1), s2(ry), s2(1.6), &ink);
    for i in 0..=nday {
        let xx = x0 + w * i as f32 / nday as f32;
        let tl = if i % 4 == 0 { 9.0 } else { 4.5 };
        line(&mut pm, s2(xx), s2(ry), s2(xx), s2(ry - tl), s2(1.2), &ink);
    }
    // height scale at the left margin
    let sc = solid_a(pal.ink, 0.75);
    line(&mut pm, s2(48.0), s2(cy - amp_hi), s2(48.0), s2(cy + amp_hi), s2(1.2), &sc);
    for k in 0..=4 {
        let yy = cy - amp_hi + 2.0 * amp_hi * k as f32 / 4.0;
        let tl = if k % 2 == 0 { 8.0 } else { 5.0 };
        line(&mut pm, s2(48.0 - tl), s2(yy), s2(48.0), s2(yy), s2(1.1), &sc);
    }
    pm
}

// ---------------------------------------------------------------------------
// 20. SEICHE SLOSH — a lake cross-section: the bowl in ink, the free surface
//     as phase ghosts with the instantaneous surface solid, node lines to
//     the bed, a water wash between surface and floor, a staff gauge, wind
//     setup arrows, a plan-view inset with its node lines, and the slosh
//     arrow in accent.
// ---------------------------------------------------------------------------

fn seiche(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let m = 1 + rng.below(3); // basin mode 1..3
    let x0 = 72.0;
    let x1 = 528.0;
    let w = x1 - x0;
    let rim = 190.0;
    let floor = 452.0;
    let bowl = |u: f32| -> f32 {
        let s = (2.0 * u - 1.0).abs();
        rim + (floor - rim) * (1.0 - s.powf(2.6)).max(0.0)
    };
    let slevel = rim + 24.0;
    let amp = rng.uniform_f32(40.0, 48.0);
    let phase = rng.uniform_f32(0.0, TAU);
    let surf = |u: f32, ph: f32| slevel - amp * (m as f32 * PI * u).cos() * ph.sin();
    // water wash between the instantaneous surface and the bed
    let wash = solid_a(pal.ink, 0.07);
    let mut x = x0;
    while x <= x1 {
        let u = (x - x0) / w;
        let sy = surf(u, phase);
        let by = bowl(u);
        let h = (by - sy - 2.0).max(1.0);
        fill_rect(&mut pm, s2(x), s2(sy + 2.0), s2(2.0), s2(h), &wash);
        x += 2.4;
    }
    // surface ghosts at other phases
    for g in 1..4usize {
        let ph = phase + TAU * g as f32 / 4.0;
        let pts: Vec<(f32, f32)> = (0..=110)
            .map(|k| {
                let u = k as f32 / 110.0;
                (x0 + u * w, surf(u, ph))
            })
            .collect();
        polyline(&mut pm, &sp(&pts), s2(1.1), &solid_a(pal.muted, 0.30));
    }
    // equilibrium level
    let eq: Vec<(f32, f32)> = (0..=20)
        .map(|k| (x0 + w * k as f32 / 20.0, slevel))
        .collect();
    dashed(&mut pm, &eq, 0.9, pal.muted, 0.4, 4, 4);
    // the instantaneous surface
    let spts: Vec<(f32, f32)> = (0..=140)
        .map(|k| {
            let u = k as f32 / 140.0;
            (x0 + u * w, surf(u, phase))
        })
        .collect();
    polyline(&mut pm, &sp(&spts), s2(2.8), &ink);
    // node lines down to the bed
    for k in 1..=m {
        let u = (2.0 * k as f32 - 1.0) / (2.0 * m as f32);
        let nx = x0 + u * w;
        let nline: Vec<(f32, f32)> = (0..=8)
            .map(|q| (nx, slevel + (bowl(u) - slevel) * q as f32 / 8.0))
            .collect();
        dashed(&mut pm, &nline, 1.0, pal.muted, 0.55, 3, 4);
        fill_circle(&mut pm, s2(nx), s2(slevel), s2(2.6), &ink);
    }
    // the basin bowl
    let bpts: Vec<(f32, f32)> = (0..=120)
        .map(|k| {
            let u = k as f32 / 120.0;
            (x0 + u * w, bowl(u))
        })
        .collect();
    polyline(&mut pm, &sp(&bpts), s2(2.8), &ink);
    // rim pins
    fill_circle(&mut pm, s2(x0), s2(rim), s2(3.4), &ink);
    fill_circle(&mut pm, s2(x1), s2(rim), s2(3.4), &ink);
    // staff gauge at the left
    let gcol = solid_a(pal.ink, 0.7);
    line(&mut pm, s2(52.0), s2(rim - 12.0), s2(52.0), s2(floor + 12.0), s2(1.3), &gcol);
    for k in 0..=6 {
        let yy = rim - 12.0 + (floor + 24.0 - rim) * k as f32 / 6.0;
        let tl = if k % 2 == 0 { 7.0 } else { 4.0 };
        line(&mut pm, s2(52.0), s2(yy), s2(52.0 + tl), s2(yy), s2(1.1), &gcol);
    }
    // wind setup arrows, upper left
    let wind = solid_a(pal.muted, 0.6);
    for i in 0..3 {
        let wx = 92.0 + 26.0 * i as f32;
        let wy = 116.0 + 10.0 * i as f32;
        line(&mut pm, s2(wx), s2(wy), s2(wx + 34.0), s2(wy - 13.0), s2(1.7), &wind);
        arrow_head(&mut pm, wx + 34.0, wy - 13.0, -0.36, 8.0, 1.5, pal.muted);
    }
    // plan-view inset, top right: the lake with its node lines
    let ib_x = 414.0;
    let ib_y = 84.0;
    let ib_w = 138.0;
    let ib_h = 66.0;
    stroke_rect(&mut pm, s2(ib_x), s2(ib_y), s2(ib_w), s2(ib_h), s2(1.2), &solid_a(pal.muted, 0.8));
    let la_x = ib_x + 14.0;
    let la_w = ib_w - 28.0;
    let la_cy = ib_y + 33.0;
    let mut lens: Vec<(f32, f32)> = (0..=40)
        .map(|q| {
            let u = q as f32 / 40.0;
            (la_x + la_w * u, la_cy - 11.0 * (PI * u).sin())
        })
        .collect();
    let bottom: Vec<(f32, f32)> = (0..=40)
        .rev()
        .map(|q| {
            let u = q as f32 / 40.0;
            (la_x + la_w * u, la_cy + 11.0 * (PI * u).sin())
        })
        .collect();
    lens.extend(bottom);
    polyline(&mut pm, &sp(&lens), s2(1.5), &ink);
    for k in 1..=m {
        let u = (2.0 * k as f32 - 1.0) / (2.0 * m as f32);
        let nx = la_x + la_w * u;
        let nl: Vec<(f32, f32)> = (0..=4)
            .map(|q| (nx, la_cy - 15.0 + 30.0 * q as f32 / 4.0))
            .collect();
        dashed(&mut pm, &nl, 1.0, pal.muted, 0.7, 2, 3);
        fill_circle(&mut pm, s2(nx), s2(la_cy), s2(1.6), &ink);
    }
    // fetch arrow inside the inset
    let fa_y = ib_y + 12.0;
    line(&mut pm, s2(ib_x + ib_w - 16.0), s2(fa_y), s2(ib_x + 26.0), s2(fa_y), s2(1.3), &solid_a(pal.muted, 0.7));
    arrow_head(&mut pm, ib_x + 26.0, fa_y, PI, 6.5, 1.2, pal.muted);
    // the slosh arrow, accented, spanning the basin
    let sa_y = 160.0;
    line(&mut pm, s2(x0 + 34.0), s2(sa_y), s2(x1 - 34.0), s2(sa_y), s2(2.6), &acc);
    arrow_head(&mut pm, x0 + 34.0, sa_y, PI, 10.0, 2.2, pal.accent);
    arrow_head(&mut pm, x1 - 34.0, sa_y, 0.0, 10.0, 2.2, pal.accent);
    pm
}

// ---------------------------------------------------------------------------
// 21. SOLITON TRAIN — a KdV wave-tank filmstrip: five frames of two sech²
//     pulses approaching, passing through each other (the collision frame
//     accented), and separating ahead of their straight trajectories; a
//     translucent water wash rides each frame.
// ---------------------------------------------------------------------------

fn soliton(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let nf = 5usize;
    let a1 = rng.uniform_f32(50.0, 62.0); // tall, fast
    let a2 = rng.uniform_f32(22.0, 32.0); // short, slow
    let w1 = 40.0 * (24.0 / a1).sqrt();
    let w2 = 40.0 * (24.0 / a2).sqrt();
    let x0 = 76.0;
    let x1 = 524.0;
    let w = x1 - x0;
    let sech2 = |z: f32| -> f32 {
        let zz = z.clamp(-12.0, 12.0);
        let e = zz.exp();
        let ch = (e + 1.0 / e) / 2.0;
        1.0 / (ch * ch)
    };
    // frame geometry: pulse centers; the fast pulse lands ahead of its
    // straight path after the collision (phase lead)
    let pos = |i: usize| -> (f32, f32) {
        let t = i as f32 / (nf - 1) as f32;
        let mut xa = x0 + w * (0.16 + 0.68 * t);
        let xb = x1 - w * (0.16 + 0.68 * t);
        let lead = 0.05 * w * (i as f32 - 2.0).max(0.0);
        xa += lead;
        (xa, xb - lead * 0.6)
    };
    let eta = |x: f32, xa: f32, xb: f32| -> f32 {
        a1 * sech2((x - xa) / w1) + a2 * sech2((x - xb) / w2)
    };
    for i in 0..nf {
        let yc = 140.0 + 92.0 * i as f32;
        let (xa, xb) = pos(i);
        let collide = i == 2;
        // baseline water level
        let bl = solid_a(pal.muted, 0.35);
        line(&mut pm, s2(x0 - 8.0), s2(yc), s2(x1 + 8.0), s2(yc), s2(0.9), &bl);
        // water washes: one band per pulse (a lens under each crest)
        for &(xi, ai, wi) in &[(xa, a1, w1), (xb, a2, w2)] {
            let mut pts: Vec<(f32, f32)> = Vec::new();
            let mut x = xi - 3.4 * wi;
            while x <= xi + 3.4 * wi {
                let h = if xi == xa { a1 } else { a2 };
                pts.push((x, yc - h * sech2((x - xi) / wi)));
                x += 2.0;
            }
            if pts.len() > 1 {
                let p = solid_a(pal.ink, 0.055);
                polyline(&mut pm, &sp(&pts), s2(ai * 0.9), &p);
            }
        }
        // the summed surface
        let pts: Vec<(f32, f32)> = (0..=460)
            .map(|k| {
                let x = x0 + w * k as f32 / 460.0;
                (x, yc - eta(x, xa, xb))
            })
            .collect();
        if collide {
            polyline(&mut pm, &sp(&pts), s2(2.8), &acc);
        } else {
            polyline(&mut pm, &sp(&pts), s2(2.2), &ink);
        }
        // crest dot at the maximum
        if let Some(&(mx, my)) = pts.iter().min_by(|a, b| {
            a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)
        }) {
            fill_circle(&mut pm, s2(mx), s2(my), s2(if collide { 3.4 } else { 2.6 }), if collide { &acc } else { &ink });
        }
        // frame tally dots
        for k in 0..=i {
            fill_circle(&mut pm, s2(56.0), s2(yc - 10.0 + 4.5 * k as f32), s2(1.5), &ink);
        }
    }
    // straight trajectories through the crest dots (dashed)
    let (xa0, _) = pos(0);
    let (xa4, _) = pos(4);
    let (_, xb0) = pos(0);
    for (fx0, fy0, fx1, fy1) in [
        (xa0, 140.0, x0 + w * 0.84, 508.0),
        (xb0, 140.0, x1 - w * 0.84, 508.0),
    ] {
        let pts: Vec<(f32, f32)> = (0..=10)
            .map(|q| {
                (
                    fx0 + (fx1 - fx0) * q as f32 / 10.0,
                    fy0 + (fy1 - fy0) * q as f32 / 10.0,
                )
            })
            .collect();
        dashed(&mut pm, &pts, 1.0, pal.muted, 0.5, 4, 4);
    }
    // phase-lead dimension under the last frame
    let yc4 = 140.0 + 92.0 * 4.0;
    let xa_line = x0 + w * 0.84;
    let dy = yc4 + a1 * 0.0 + 26.0;
    let dim = solid_a(pal.muted, 0.8);
    line(&mut pm, s2(xa4), s2(yc4 + 6.0), s2(xa4), s2(dy), s2(0.9), &dim);
    line(&mut pm, s2(xa_line), s2(yc4 + 6.0), s2(xa_line), s2(dy), s2(0.9), &dim);
    for xx in [xa4, xa_line] {
        line(&mut pm, s2(xx - 4.0), s2(dy), s2(xx + 4.0), s2(dy), s2(1.1), &dim);
    }
    line(&mut pm, s2(xa4), s2(dy - 4.0), s2(xa_line), s2(dy - 4.0), s2(1.2), &dim);
    pm
}

// ---------------------------------------------------------------------------
// 22. WHISTLE TONE — drafting-plate pure sines: each row generated by its
//     circle (radius ghosts, quarter droplines), with a measured wavelength
//     dimension, an amplitude dimension, and crest dots; one row accented.
// ---------------------------------------------------------------------------

fn pure_sine(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let rows = 3usize;
    let acc_row = rng.below(rows);
    let x0 = 176.0;
    let x1 = 532.0;
    let span = x1 - x0;
    for i in 0..rows {
        let yc = 148.0 + 156.0 * i as f32;
        let r = rng.uniform_f32(46.0, 58.0);
        let ccx = 110.0;
        let ncyc = 2.2 + 0.6 * i as f32 + rng.uniform_f32(0.0, 0.4);
        let lam = span / ncyc;
        let ph = rng.uniform_f32(0.0, TAU);
        let main_p = if i == acc_row { &acc } else { &ink };
        // axis
        let axis: Vec<(f32, f32)> = (0..=24)
            .map(|q| (x0 - 10.0 + (span + 20.0) * q as f32 / 24.0, yc))
            .collect();
        dashed(&mut pm, &axis, 1.0, pal.muted, 0.45, 4, 4);
        // generating circle, center, diameter
        stroke_circle(&mut pm, s2(ccx), s2(yc), s2(r), s2(1.9), &ink);
        fill_circle(&mut pm, s2(ccx), s2(yc), s2(2.2), &ink);
        let dia: Vec<(f32, f32)> = (0..=10)
            .map(|q| (ccx - r + 2.0 * r * q as f32 / 10.0, yc))
            .collect();
        dashed(&mut pm, &dia, 0.9, pal.muted, 0.35, 3, 3);
        // radius ghosts
        for g in 0..3 {
            let a = ph + TAU * g as f32 / 3.0;
            line(
                &mut pm,
                s2(ccx),
                s2(yc),
                s2(ccx + r * a.cos()),
                s2(yc - r * a.sin()),
                s2(1.1),
                &solid_a(pal.muted, 0.55),
            );
        }
        // the sine
        let pts: Vec<(f32, f32)> = (0..=440)
            .map(|k| {
                let x = x0 + span * k as f32 / 440.0;
                (x, yc - r * (ph + TAU * (x - x0) / lam).sin())
            })
            .collect();
        polyline(&mut pm, &sp(&pts), s2(2.6), main_p);
        // quarter construction: circle point -> horizontal dropline -> curve
        for q in 0..4usize {
            let aq = ph + PI * q as f32 / 2.0;
            let cpx = ccx + r * aq.cos();
            let cpy = yc - r * aq.sin();
            let xq = x0 + lam * q as f32 / 4.0;
            let seg: Vec<(f32, f32)> = (0..=8)
                .map(|t| (cpx + (xq - cpx) * t as f32 / 8.0, cpy))
                .collect();
            dashed(&mut pm, &seg, 0.9, pal.muted, 0.5, 3, 3);
            fill_circle(&mut pm, s2(cpx), s2(cpy), s2(1.7), &solid_a(pal.muted, 0.8));
            fill_circle(&mut pm, s2(xq), s2(cpy), s2(1.6), &solid_a(pal.ink, 0.8));
        }
        // crests and troughs
        let mut crests: Vec<f32> = Vec::new();
        for k in 1..pts.len() - 1 {
            if pts[k].1 < pts[k - 1].1 && pts[k].1 < pts[k + 1].1 {
                crests.push(pts[k].0);
            }
        }
        for &cxx in &crests {
            fill_circle(&mut pm, s2(cxx), s2(yc - r), s2(2.2), main_p);
        }
        // wavelength dimension between the first two crests
        if crests.len() >= 2 {
            let (ca, cb) = (crests[0], crests[1]);
            let yd = yc - r - 22.0;
            for &cxx in &[ca, cb] {
                let ext: Vec<(f32, f32)> = (0..=6)
                    .map(|q| (cxx, yc - r - 2.0 + (yd - yc + r + 2.0) * q as f32 / 6.0))
                    .collect();
                dashed(&mut pm, &ext, 0.9, pal.muted, 0.5, 2, 3);
            }
            let dim = if i == acc_row { solid(pal.accent) } else { solid_a(pal.ink, 0.75) };
            line(&mut pm, s2(ca), s2(yd), s2(cb), s2(yd), s2(1.3), &dim);
            arrow_head(&mut pm, ca, yd, PI, 7.0, 1.2, if i == acc_row { pal.accent } else { pal.ink });
            arrow_head(&mut pm, cb, yd, 0.0, 7.0, 1.2, if i == acc_row { pal.accent } else { pal.ink });
        }
        // amplitude dimension at the first crest
        if let Some(&cxx) = crests.first() {
            let adim = solid_a(pal.muted, 0.8);
            line(&mut pm, s2(cxx + 10.0), s2(yc), s2(cxx + 10.0), s2(yc - r), s2(1.1), &adim);
            arrow_head(&mut pm, cxx + 10.0, yc, -PI / 2.0, 6.5, 1.1, pal.muted);
            arrow_head(&mut pm, cxx + 10.0, yc - r, PI / 2.0, 6.5, 1.1, pal.muted);
            line(&mut pm, s2(cxx + 5.0), s2(yc), s2(cxx + 15.0), s2(yc), s2(1.0), &adim);
            line(&mut pm, s2(cxx + 5.0), s2(yc - r), s2(cxx + 15.0), s2(yc - r), s2(1.0), &adim);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 23. HELMHOLTZ RESONANCE — a resonator cross-section: spherical cavity,
//     neck with its oscillating air plug (ghost positions + accent motion
//     arrows), the air spring drawn as a coil inside the body, faint
//     pressure arcs, and a reading scale at the right margin.
// ---------------------------------------------------------------------------

fn helmholtz(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let cx = 300.0;
    let body_cy = 348.0;
    let body_r = 150.0;
    let nw = rng.uniform_f32(46.0, 58.0); // neck width
    let neck_top = 92.0;
    let sphere_top = body_cy - body_r; // 198
    // cavity washes (varied tone)
    for &(rr, aa) in &[(body_r - 14.0, 0.045f32), (body_r - 62.0, 0.045)] {
        let p = solid_a(pal.ink, aa);
        fill_circle(&mut pm, s2(cx), s2(body_cy), s2(rr), &p);
    }
    // dashed centerline
    let cl: Vec<(f32, f32)> = (0..=12)
        .map(|q| (cx, 78.0 + 478.0 * q as f32 / 12.0))
        .collect();
    dashed(&mut pm, &cl, 1.0, pal.muted, 0.3, 3, 5);
    // pressure arcs inside the cavity
    for k in 0..4usize {
        let rr = 30.0 + 30.0 * k as f32;
        let p = solid_a(pal.muted, 0.13);
        stroke_circle(&mut pm, s2(cx), s2(body_cy + 8.0), s2(rr), s2(1.4), &p);
    }
    // the air spring: coil from the neck base down to the bowl
    let turns = 13;
    let y_top = sphere_top + 24.0;
    let y_bot = body_cy + body_r - 22.0;
    let mut coil: Vec<(f32, f32)> = vec![(cx, y_top)];
    for k in 0..=(turns * 2) {
        let t = k as f32 / (turns * 2) as f32;
        let yy = y_top + (y_bot - y_top) * t;
        let amp = 18.0 + 30.0 * t;
        let sgn = if k % 2 == 0 { 1.0 } else { -1.0 };
        coil.push((cx + sgn * amp, yy));
    }
    coil.push((cx, y_bot));
    polyline(&mut pm, &sp(&coil), s2(2.3), &ink);
    // the cavity body
    stroke_circle(&mut pm, s2(cx), s2(body_cy), s2(body_r), s2(2.8), &ink);
    stroke_circle(&mut pm, s2(cx), s2(body_cy), s2(body_r - 6.0), s2(1.0), &solid_a(pal.muted, 0.25));
    // neck walls + flared mouth
    for sgn in [-1.0f32, 1.0] {
        let wx = cx + sgn * nw / 2.0;
        line(&mut pm, s2(wx), s2(sphere_top + 2.0), s2(wx), s2(neck_top), s2(2.6), &ink);
        line(&mut pm, s2(wx), s2(neck_top), s2(wx + sgn * 8.0), s2(neck_top - 9.0), s2(2.2), &ink);
    }
    line(&mut pm, s2(cx - nw / 2.0 - 10.0), s2(neck_top - 10.0), s2(cx + nw / 2.0 + 10.0), s2(neck_top - 10.0), s2(1.4), &solid_a(pal.muted, 0.6));
    // the oscillating air plug (the mass) + ghost positions
    let plug_h = 44.0;
    let plug_y = 128.0;
    for &(gy, ga) in &[(plug_y - 26.0, 0.30f32), (plug_y + 26.0, 0.30)] {
        stroke_rect(&mut pm, s2(cx - nw / 2.0 + 3.0), s2(gy), s2(nw - 6.0), s2(plug_h), s2(1.3), &solid_a(pal.muted, ga));
    }
    fill_rounded_rect(
        &mut pm,
        s2(cx - nw / 2.0 + 3.0),
        s2(plug_y),
        s2(nw - 6.0),
        s2(plug_h),
        s2(5.0),
        &solid_a(pal.ink, 0.88),
    );
    // motion arrows in accent beside the neck
    let ax = cx + nw / 2.0 + 18.0;
    let amid = plug_y + plug_h / 2.0;
    line(&mut pm, s2(ax), s2(amid - 30.0), s2(ax), s2(amid + 30.0), s2(2.4), &acc);
    arrow_head(&mut pm, ax, amid - 30.0, -PI / 2.0, 9.0, 2.0, pal.accent);
    arrow_head(&mut pm, ax, amid + 30.0, PI / 2.0, 9.0, 2.0, pal.accent);
    // reading scale at the right margin
    let sx = 548.0;
    let sc = solid_a(pal.ink, 0.75);
    line(&mut pm, s2(sx), s2(130.0), s2(sx), s2(466.0), s2(1.4), &sc);
    for k in 0..=8 {
        let yy = 130.0 + 336.0 * k as f32 / 8.0;
        let tl = if k % 2 == 0 { 10.0 } else { 5.0 };
        line(&mut pm, s2(sx - tl), s2(yy), s2(sx), s2(yy), s2(1.2), &sc);
    }
    // the resonant reading, accented
    let ry = 160.0 + rng.uniform_f32(0.0, 280.0);
    line(&mut pm, s2(sx - 16.0), s2(ry), s2(sx), s2(ry), s2(2.6), &acc);
    fill_circle(&mut pm, s2(sx - 20.0), s2(ry), s2(2.8), &acc);
    let read: Vec<(f32, f32)> = (0..=10)
        .map(|q| (cx + body_r + 6.0 + (sx - 22.0 - cx - body_r) * q as f32 / 10.0, ry))
        .collect();
    dashed(&mut pm, &read, 1.0, pal.accent, 0.45, 3, 4);
    pm
}

// ---------------------------------------------------------------------------
// 24. AM/FM PLATES — two time-domain rows (AM: carrier inside its accent
//     envelope; FM: constant-amplitude carrier with swinging frequency),
//     each with its modulation signal dashed below and a frequency-domain
//     strip: the carrier line flanked by sideband pairs (AM: one pair, FM:
//     a Bessel comb), dotted line tops and drop connectors.
// ---------------------------------------------------------------------------

fn modulation(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let x0 = 70.0;
    let x1 = 530.0;
    let w = x1 - x0;
    let pc = rng.uniform_f32(26.0, 34.0); // carrier period
    let fm_n = rng.uniform_f32(1.6, 2.6); // modulation cycles
    let m = 0.78; // AM depth
    let beta = rng.uniform_f32(2.4, 3.4); // FM index
    let pmod = rng.uniform_f32(0.0, TAU);
    // ---- AM panel ----
    let am_c = 156.0;
    let am_ac = 38.0;
    let env = |u: f32, sgn: f32| am_c - sgn * am_ac * (1.0 + m * (TAU * fm_n * u).cos());
    // unmodulated ghost
    let ghost: Vec<(f32, f32)> = (0..=520)
        .map(|k| {
            let xx = x0 + w * k as f32 / 520.0;
            (xx, am_c - am_ac * (TAU * (xx - x0) / pc).sin())
        })
        .collect();
    dashed(&mut pm, &ghost, 1.1, pal.muted, 0.4, 4, 4);
    // carrier (proper)
    let carrier: Vec<(f32, f32)> = (0..=520)
        .map(|k| {
            let u = k as f32 / 520.0;
            let xx = x0 + w * u;
            (xx, am_c - am_ac * (TAU * (xx - x0) / pc).sin() * (1.0 + m * (TAU * fm_n * u).cos()))
        })
        .collect();
    polyline(&mut pm, &sp(&carrier), s2(2.0), &ink);
    // envelope, accented
    for sgn in [-1.0f32, 1.0] {
        let pts: Vec<(f32, f32)> = (0..=200)
            .map(|k| {
                let u = k as f32 / 200.0;
                (x0 + w * u, env(u, sgn))
            })
            .collect();
        polyline(&mut pm, &sp(&pts), s2(2.4), &acc);
    }
    // modulation signal
    let modsig: Vec<(f32, f32)> = (0..=200)
        .map(|k| {
            let u = k as f32 / 200.0;
            (x0 + w * u, 204.0 - 8.0 * (TAU * fm_n * u + pmod).sin())
        })
        .collect();
    dashed(&mut pm, &modsig, 1.2, pal.muted, 0.6, 5, 4);
    // AM spectrum strip
    let sb = 44.0;
    let base_y = 288.0;
    line(&mut pm, s2(150.0), s2(base_y), s2(450.0), s2(base_y), s2(2.2), &ink);
    for xx in [300.0f32 - sb, 300.0, 300.0 + sb] {
        let h = if xx == 300.0 { 46.0 } else { 27.0 };
        let p = if xx == 300.0 { &solid(pal.ink) } else { &solid(pal.accent) };
        polyline(&mut pm, &sp(&[(xx, base_y), (xx, base_y - h)]), s2(if xx == 300.0 { 3.4 } else { 2.8 }), p);
        fill_circle(&mut pm, s2(xx), s2(base_y - h - 3.0), s2(2.2), p);
        line(&mut pm, s2(xx - 3.0), s2(base_y), s2(xx + 3.0), s2(base_y), s2(2.0), p);
    }
    let ref6: Vec<(f32, f32)> = (0..=10)
        .map(|q| (300.0 - sb + 2.0 * sb * q as f32 / 10.0, base_y - 46.0))
        .collect();
    dashed(&mut pm, &ref6, 0.9, pal.muted, 0.5, 3, 3);
    // connector
    let conn: Vec<(f32, f32)> = (0..=6)
        .map(|q| (300.0, 216.0 + 26.0 * q as f32 / 6.0))
        .collect();
    dashed(&mut pm, &conn, 1.0, pal.muted, 0.35, 2, 4);
    // ---- FM panel ----
    let fm_c = 368.0;
    let fm_ac = 42.0;
    let fm_car: Vec<(f32, f32)> = (0..=560)
        .map(|k| {
            let u = k as f32 / 560.0;
            let xx = x0 + w * u;
            (
                xx,
                fm_c - fm_ac * (TAU * (xx - x0) / pc + beta * (TAU * fm_n * u).sin()).sin(),
            )
        })
        .collect();
    polyline(&mut pm, &sp(&fm_car), s2(2.0), &ink);
    let fm_ghost: Vec<(f32, f32)> = (0..=520)
        .map(|k| {
            let xx = x0 + w * k as f32 / 520.0;
            (xx, fm_c - fm_ac * (TAU * (xx - x0) / pc).sin())
        })
        .collect();
    dashed(&mut pm, &fm_ghost, 1.1, pal.muted, 0.4, 4, 4);
    let modsig2: Vec<(f32, f32)> = (0..=200)
        .map(|k| {
            let u = k as f32 / 200.0;
            (x0 + w * u, 414.0 - 8.0 * (TAU * fm_n * u + pmod).cos())
        })
        .collect();
    dashed(&mut pm, &modsig2, 1.2, pal.muted, 0.6, 5, 4);
    // FM spectrum comb
    let fbase = 498.0;
    let sbx = 46.0;
    line(&mut pm, s2(150.0), s2(fbase), s2(450.0), s2(fbase), s2(2.2), &ink);
    let jh = [1.0f32, 0.60, 0.33, 0.15];
    for k in 0..4usize {
        let h = 48.0 * jh[k] * (beta / 3.0);
        for sgn in [-1.0f32, 1.0] {
            let xx = 300.0 + sgn * sbx * k as f32;
            if xx < 150.0 || xx > 450.0 {
                continue;
            }
            let p = if k == 0 { &solid(pal.ink) } else if k == 1 { &solid(pal.accent) } else { &solid_a(pal.ink, 0.65) };
            polyline(&mut pm, &sp(&[(xx, fbase), (xx, fbase - h)]), s2(if k == 0 { 3.4 } else { 2.6 }), p);
            fill_circle(&mut pm, s2(xx), s2(fbase - h - 3.0), s2(2.0), p);
            line(&mut pm, s2(xx - 3.0), s2(fbase), s2(xx + 3.0), s2(fbase), s2(1.8), p);
        }
    }
    // section separators
    for &sy in &[228.0, 440.0] {
        let pts: Vec<(f32, f32)> = (0..=30)
            .map(|q| (60.0 + 480.0 * q as f32 / 30.0, sy))
            .collect();
        dashed(&mut pm, &pts, 0.9, pal.muted, 0.25, 2, 5);
    }
    // registration corners
    for &(cxx, cyy) in &[(58.0, 88.0), (542.0, 88.0), (58.0, 512.0), (542.0, 512.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 25. CLICK GRID — a tempo map: the ritardando curve (BPM sagging over
//     time, accented at the final fermata), a steady-tempo reference dash,
//     the click grid whose spacing widens as the tempo relaxes, downbeat /
//     backbeat hierarchy, bar dots, and a measure ruler.
// ---------------------------------------------------------------------------

fn click_track(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let n = 36 + rng.below(8); // clicks
    let bar = 3 + rng.below(3); // beats per bar
    let back = 1 + rng.below(bar - 1); // the backbeat
    let sp0 = rng.uniform_f32(7.6, 9.2);
    let sp1 = rng.uniform_f32(14.5, 17.5);
    // click positions: spacing widens (ritardando)
    let mut xs: Vec<f32> = Vec::with_capacity(n);
    xs.push(74.0);
    for i in 1..n {
        let u = i as f32 / (n - 1) as f32;
        let s = sp0 + (sp1 - sp0) * (u * u * (3.0 - 2.0 * u));
        xs.push(xs[i - 1] + s);
    }
    let x_first = xs[0];
    let cur = xs[n - 1] - x_first;
    let sc = if cur > 1e-6 { (540.0 - 74.0) / cur } else { 1.0 };
    for v in xs.iter_mut() {
        *v = 74.0 + (*v - x_first) * sc;
    }
    // steady-tempo reference + the ritardando curve
    let ref_: Vec<(f32, f32)> = (0..=20)
        .map(|q| (74.0 + (xs[n - 1] - 74.0) * q as f32 / 20.0, 150.0))
        .collect();
    dashed(&mut pm, &ref_, 1.1, pal.muted, 0.45, 4, 4);
    let curve: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let u = i as f32 / (n - 1) as f32;
            (xs[i], 150.0 + 112.0 * u.powf(1.55))
        })
        .collect();
    polyline(&mut pm, &sp(&curve), s2(2.6), &ink);
    // accent: final sag of the curve + the fermata over the last bar
    if n >= 4 {
        let tail: Vec<(f32, f32)> = curve[n - 4..].to_vec();
        polyline(&mut pm, &sp(&tail), s2(3.0), &acc);
        fill_circle(&mut pm, s2(xs[n - 1]), s2(curve[n - 1].1), s2(3.2), &acc);
    }
    let ferm = arc_pts(xs[n - 1], 118.0, 13.0, PI, TAU, 24);
    polyline(&mut pm, &sp(&ferm), s2(1.8), &acc);
    fill_circle(&mut pm, s2(xs[n - 1]), s2(118.0), s2(2.4), &acc);
    // the click grid
    for i in 0..n {
        let x = xs[i];
        let down = i % bar == 0;
        let last = i >= n - bar as usize;
        if down {
            line(&mut pm, s2(x), s2(306.0), s2(x), s2(430.0), s2(2.8), if last { &acc } else { &ink });
            fill_circle(&mut pm, s2(x), s2(298.0), s2(2.8), if last { &acc } else { &ink });
        } else if i % bar == back {
            line(&mut pm, s2(x), s2(312.0), s2(x), s2(420.0), s2(1.9), &solid_a(pal.muted, 0.85));
            fill_circle(&mut pm, s2(x), s2(306.0), s2(2.2), &solid_a(pal.ink, 0.85));
        } else {
            line(&mut pm, s2(x), s2(318.0), s2(x), s2(410.0), s2(1.5), &solid_a(pal.muted, 0.7));
            fill_circle(&mut pm, s2(x), s2(312.0), s2(1.7), &solid_a(pal.ink, 0.7));
        }
    }
    // bar dots
    for i in 0..n {
        if i % bar == 0 {
            let last = i >= n - bar as usize;
            fill_circle(&mut pm, s2(xs[i]), s2(458.0), s2(if last { 3.0 } else { 2.4 }), if last { &acc } else { &ink });
        }
    }
    // measure ruler
    line(&mut pm, s2(74.0), s2(488.0), s2(xs[n - 1]), s2(488.0), s2(1.6), &ink);
    for i in 0..n {
        let tl = if i % bar == 0 { 9.0 } else { 4.0 };
        line(&mut pm, s2(xs[i]), s2(488.0), s2(xs[i]), s2(488.0 + tl), s2(1.2), &ink);
    }
    // BPM scale at the left margin
    line(&mut pm, s2(54.0), s2(150.0), s2(54.0), s2(262.0), s2(1.2), &solid_a(pal.ink, 0.8));
    for k in 0..=4 {
        let yy = 150.0 + 112.0 * k as f32 / 4.0;
        let tl = if k % 2 == 0 { 8.0 } else { 4.0 };
        line(&mut pm, s2(54.0 - tl), s2(yy), s2(54.0), s2(yy), s2(1.1), &solid_a(pal.ink, 0.8));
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
