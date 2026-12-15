//! FAMILY: music — NOTATION & RHYTHM.
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * musical NOTATION as graphic form: staves, noteheads, stems, beams,
//!     brackets, articulation marks, clef-like glyphs drawn as geometry
//!   * rhythm as visible pattern — grids, tuplets, pulse rows, measure stacks
//!   * printmaker discipline: deliberate margins, one accent moment,
//!     hierarchy of stroke weights (hairline scaffolding, figure strokes,
//!     bold marks)
//!   * the plate is claimed by the SYSTEM (staff rows / tables / fields),
//!     never by a lone doodle
//!
//! Every engine is a DISTINCT algorithm (not a parameter tweak of another
//! engine in this file) and draws all its variation from the Pcg64 stream.

use crate::canvas::{fill_circle, fill_rect, fbm, line, polyline,
    sample_bilinear, solid, solid_a, stroke_circle, stroke_quad_curve, stroke_rect,
    fill_rounded_rect};
use crate::palette::{lerp, Palette};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2};
use tiny_skia::Pixmap;

// const FAMILY: &str = "music";
// const FAMILY_LABEL: &str = "NOTATION & RHYTHM";

const TAU: f32 = std::f32::consts::TAU;

pub static DEFS: &[EngineDef] = &[
        EngineDef {
            name: "music_staff_alt",
            label: "GRAND STAFF - SYSTEM BRACES",
            families: &["bone", "sepia", "ivory"],
            draw: staff_alt,
        },
        EngineDef {
            name: "music_note_cloud",
            label: "NOTE CLOUD - PITCH SCATTER",
            families: &["ivory", "sakura", "salt"],
            draw: note_cloud,
        },
        EngineDef {
            name: "music_rhythm_grid",
            label: "RHYTHM GRID - TUPLET CELLS",
            families: &["rye", "bone", "warmgray"],
            draw: rhythm_grid,
        },
        EngineDef {
            name: "music_bars_alt",
            label: "MEASURE STACK - TIME SIGNATURE FIELD",
            families: &["sepia", "oxblood", "charcoal"],
            draw: bars_alt,
        },
        EngineDef {
            name: "music_arpeggio",
            label: "ARPEGGIO SWEEP - HARP GLISS",
            families: &["glacier", "indigo", "bone"],
            draw: arpeggio,
        },
        EngineDef {
            name: "music_canon",
            label: "CANON MIRROR - RETROGRADE PAIR",
            families: &["destijl", "noir", "bone"],
            draw: canon,
        },
        EngineDef {
            name: "music_fugue",
            label: "FUGUE ENTRIES - VOICE STRANDS",
            families: &["sepia", "warmgray", "plum"],
            draw: fugue,
        },
        EngineDef {
            name: "music_cluster",
            label: "TONE CLUSTER - PIANO BAND",
            families: &["oxblood", "carnelian", "charcoal"],
            draw: cluster,
        },
        EngineDef {
            name: "music_waveform_alt",
            label: "WAVEFORM MOUNTAIN - PEAK TRACE",
            families: &["coldblue", "glacier", "night"],
            draw: waveform_alt,
        },
        EngineDef {
            name: "music_spectragram_alt",
            label: "SONOGRAM BANDS - HARMONIC STRATA",
            families: &["moss", "forest", "abyss"],
            draw: spectragram_alt,
        },
        EngineDef {
            name: "music_tempo",
            label: "TEMPO CURVE - RITARDANDO MAP",
            families: &["ivory", "sepia", "charcoal"],
            draw: tempo,
        },
        EngineDef {
            name: "music_dynamics",
            label: "DYNAMIC WEDGE - HAIRPIN FIELD",
            families: &["plum", "oxblood", "noir"],
            draw: dynamics,
        },
        EngineDef {
            name: "music_meter",
            label: "METER MODULATION - PULSE REGRID",
            families: &["indigo", "ultramarine", "bone"],
            draw: meter,
        },
        EngineDef {
            name: "music_chord_grid",
            label: "CHORD TABLE - VOICING BLOCKS",
            families: &["verdigris", "moss", "rye"],
            draw: chord_grid,
        },
        EngineDef {
            name: "music_glissando",
            label: "GLISSANDO LINES - SLIDE STRANDS",
            families: &["carnelian", "sakura", "night"],
            draw: glissando,
        },
        EngineDef {
            name: "music_percussion",
            label: "PERCUSSION GRID - STICKINGS",
            families: &["oxblood", "charcoal", "noir"],
            draw: percussion,
        },
        EngineDef {
            name: "music_tab",
            label: "TABLATURE - FRETTED PATHS",
            families: &["sepia", "rye", "plum"],
            draw: tab,
        },
        EngineDef {
            name: "music_roll",
            label: "PIANO ROLL - NOTE BLOCKS",
            families: &["ultramarine", "indigo", "ivory"],
            draw: roll,
        },
        EngineDef {
            name: "music_conductor",
            label: "CONDUCTOR PATTERN - BEAT FIGURES",
            families: &["destijl", "noir", "ivory"],
            draw: conductor,
        },
        EngineDef {
            name: "music_registr",
            label: "ORGAN REGISTERS - STOP KNOBS",
            families: &["warmgray", "sepia", "abyss"],
            draw: registr,
        },
        EngineDef {
            name: "music_string_harm",
            label: "HARMONIC SERIES - NODE DOTS",
            families: &["ice", "salt", "bone"],
            draw: string_harm,
        },
        EngineDef {
            name: "music_scordatura",
            label: "RETUNING TABLE - STRING DELTAS",
            families: &["verdigris", "sepia", "ultramarine"],
            draw: scordatura,
        },
        EngineDef {
            name: "music_kalimba",
            label: "TINE FIELD - LOG SPIKE",
            families: &["carnelian", "rye", "moss"],
            draw: kalimba,
        },
        EngineDef {
            name: "music_drum_corps",
            label: "FIELD DRILL - DOT SETS",
            families: &["ivory", "coldblue", "charcoal"],
            draw: drum_corps,
        },
        EngineDef {
            name: "music_sine_etude",
            label: "SINE ETUDE - PHASE CANON",
            families: &["indigo", "plum", "glacier"],
            draw: sine_etude,
        },
];

// ---------------------------------------------------------------------------
// shared small helpers (logical 0..600 coords, scaled to the 1200 canvas)
// ---------------------------------------------------------------------------

#[allow(non_snake_case)]
fn L(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, p: &tiny_skia::Paint) {
    line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), p);
}

#[allow(non_snake_case)]
fn P(pts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect()
}

fn dot(pm: &mut Pixmap, x: f32, y: f32, r: f32, p: &tiny_skia::Paint) {
    fill_circle(pm, s2(x), s2(y), s2(r), p);
}

fn ring(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, p: &tiny_skia::Paint) {
    stroke_circle(pm, s2(x), s2(y), s2(r), s2(w), p);
}

/// filled notehead (slightly elliptical via overlap of two dots)
fn note_f(pm: &mut Pixmap, x: f32, y: f32, r: f32, p: &tiny_skia::Paint) {
    fill_circle(pm, s2(x - r * 0.28), s2(y), s2(r), p);
    fill_circle(pm, s2(x + r * 0.28), s2(y), s2(r), p);
}

/// hollow notehead
fn note_h(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, p: &tiny_skia::Paint) {
    stroke_circle(pm, s2(x - r * 0.28), s2(y), s2(r), s2(w), p);
    stroke_circle(pm, s2(x + r * 0.28), s2(y), s2(r), s2(w), p);
}

/// vertical note stem
fn stem(pm: &mut Pixmap, x: f32, y: f32, len: f32, up: bool, w: f32, p: &tiny_skia::Paint) {
    let y1 = if up { y - len } else { y + len };
    L(pm, x, y, x, y1, w, p);
}

/// fermata: arc + dot above a point
fn fermata(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, p: &tiny_skia::Paint) {
    stroke_quad_curve(pm, s2(x - r), s2(y + r * 0.35), s2(x + r), s2(y + r * 0.35), -0.5, s2(w), p);
    dot(pm, x, y, r * 0.14 + 0.7, p);
}

// ---------------------------------------------------------------------------
// 1. GRAND STAFF — SYSTEM BRACES
// ---------------------------------------------------------------------------

/// Brace-joined grand-staff systems stacked on the plate: hairline staves,
/// geometry clefs, barlines, noteheads with stems and ledger spans, one
/// accented chord under a fermata.
fn staff_alt(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let staff_p = solid_a(pal.ink, 0.78);
    let ghost = solid_a(pal.muted, 0.55);

    let n_sys = rng.int(2, 5) as usize; // 2..4 systems
    let top = 52.0f32;
    let bot = 554.0f32;
    let sys_h = (bot - top) / n_sys.max(1) as f32;
    let gap = 5.6f32;
    let staff_h = gap * 4.0;
    let x0 = 84.0;
    let x1 = 558.0;
    let bx = 64.0;
    let acc_sys = rng.below(n_sys);

    for s in 0..n_sys {
        let cy = top + sys_h * (s as f32 + 0.5);
        let mid = rng.uniform_f32(15.0, 24.0);
        let t_top = cy - staff_h - mid * 0.5;
        let b_top = t_top + staff_h + mid;
        let by1 = b_top + staff_h;

        // two staves
        for st in 0..2u32 {
            let sy = if st == 0 { t_top } else { b_top };
            for i in 0..5 {
                let y = sy + gap * i as f32;
                L(&mut pm, x0, y, x1, y, 1.0, &staff_p);
            }
            // clef-like glyphs drawn as pure geometry
            let cx = x0 + 20.0;
            if st == 0 {
                // abstract treble: spiral body + rising tail + foot bulb
                let cyc = sy + gap * 2.7;
                let mut pts = Vec::new();
                for i in 0..=84 {
                    let t = i as f32 / 84.0;
                    let a = t * 2.35 * TAU;
                    let r = 9.0 * (1.0 - t) + 1.3;
                    pts.push((cx + r * a.cos(), cyc + r * a.sin() * 0.82));
                }
                polyline(&mut pm, &P(&pts), s2(1.6), &ink);
                L(&mut pm, cx + 5.0, cyc - 5.5, cx + 6.5, sy - 9.0, 1.7, &ink);
                dot(&mut pm, cx - 1.5, cyc + 8.5, 1.7, &ink);
            } else {
                // alto-C clef: spine + two arcs
                L(&mut pm, cx, sy - 1.5, cx, sy + staff_h + 1.5, 2.2, &ink);
                stroke_quad_curve(&mut pm, s2(cx), s2(sy + gap), s2(cx), s2(sy + 3.0 * gap), 0.17, s2(1.7), &ink);
                stroke_quad_curve(&mut pm, s2(cx), s2(sy + gap), s2(cx), s2(sy + 3.0 * gap), -0.17, s2(1.5), &ghost);
            }
        }

        // system brace
        let midy = (t_top + by1) / 2.0;
        stroke_quad_curve(&mut pm, s2(bx), s2(t_top + 2.5), s2(bx), s2(midy), 0.14, s2(1.5), &ink);
        stroke_quad_curve(&mut pm, s2(bx), s2(midy), s2(bx), s2(by1 - 2.5), -0.14, s2(1.5), &ink);
        dot(&mut pm, bx - 1.6, t_top + 3.5, 1.6, &ink);
        dot(&mut pm, bx - 1.6, by1 - 3.5, 1.6, &ink);

        // measures + barlines
        let n_meas = rng.int(3, 6) as usize;
        let meas_w = (x1 - x0) / n_meas.max(1) as f32;
        for k in 1..n_meas {
            let x = x0 + meas_w * k as f32;
            L(&mut pm, x, t_top, x, by1, 1.25, &ink);
        }
        // final double bar
        L(&mut pm, x1 - 4.2, t_top, x1 - 4.2, by1, 1.2, &ink);
        L(&mut pm, x1, t_top, x1, by1, 3.4, &ink);

        // the accented chord lives in one measure of one system
        let acc_meas = rng.below(n_meas.max(1));

        for st in 0..2u32 {
            let sy = if st == 0 { t_top } else { b_top };
            for k in 0..n_meas {
                let nn = rng.int(1, 6) as usize;
                for _ in 0..nn {
                    let x = x0 + meas_w * k as f32 + rng.uniform_f32(5.0, (meas_w - 6.0).max(7.0));
                    let p = rng.int(-6, 15) as i32; // pitch in half-gap steps
                    let y = sy + gap * (4.0 - p as f32 * 0.5);
                    let hollow = rng.bernoulli(0.22);
                    // ledger lines above / below the staff
                    let mut lp = 10i32;
                    while lp <= p {
                        let ly = sy + gap * (4.0 - lp as f32 * 0.5);
                        L(&mut pm, x - 4.8, ly, x + 4.8, ly, 0.9, &staff_p);
                        lp += 4;
                    }
                    let mut lp = -2i32;
                    while lp >= p {
                        let ly = sy + gap * (4.0 - lp as f32 * 0.5);
                        L(&mut pm, x - 4.8, ly, x + 4.8, ly, 0.9, &staff_p);
                        lp -= 4;
                    }
                    if hollow {
                        note_h(&mut pm, x, y, 3.1, 1.3, &ink);
                    } else {
                        note_f(&mut pm, x, y, 3.0, &ink);
                    }
                    // stems: below the middle line point up, else down
                    if p < 4 {
                        stem(&mut pm, x + 3.2, y, 19.0, true, 1.15, &ink);
                    } else {
                        stem(&mut pm, x - 3.2, y, 19.0, false, 1.15, &ink);
                    }
                    // occasional eighth flag
                    if rng.bernoulli(0.18) {
                        let (fx, fy) = if p < 4 { (x + 3.2, y - 19.0) } else { (x - 3.2, y + 19.0) };
                        stroke_quad_curve(&mut pm, s2(fx), s2(fy), s2(fx - 6.5), s2(fy + 7.0), 0.55, s2(1.5), &ink);
                    }
                }
            }
            // accented chord (top staff only)
            if s == acc_sys && st == 0 {
                let cx = x0 + meas_w * (acc_meas + 1) as f32 - meas_w * 0.45;
                let p0 = rng.int(0, 7) as i32;
                let top_y = sy + gap * (4.0 - (p0 + 4) as f32 * 0.5);
                for i in 0..3i32 {
                    let y = sy + gap * (4.0 - (p0 + i * 2) as f32 * 0.5);
                    note_f(&mut pm, cx, y, 3.2, &acc);
                }
                stem(&mut pm, cx + 3.4, top_y, 21.0, true, 1.4, &acc);
                fermata(&mut pm, cx, top_y - 26.0, 9.0, 1.6, &acc);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 2. NOTE CLOUD — PITCH SCATTER
// ---------------------------------------------------------------------------

/// A faint central staff with a Gaussian cloud of noteheads, octave
/// reference hairlines, beamed groups laced through the cloud, and the
/// highest note accented under a fermata.
fn note_cloud(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.4);
    let staff_p = solid_a(pal.muted, 0.55);

    let staff_y = rng.uniform_f32(240.0, 360.0);
    let gap = 7.2f32;

    // octave reference hairlines spanning the plate
    for k in -4i32..=4 {
        let y = staff_y - k as f32 * gap * 7.0;
        if y > 40.0 && y < 560.0 {
            L(&mut pm, 48.0, y, 552.0, y, 0.8, &ghost);
        }
    }
    // the faint staff itself
    for i in 0..5 {
        let y = staff_y + gap * (i as f32 - 2.0);
        L(&mut pm, 48.0, y, 552.0, y, 1.0, &staff_p);
    }

    // the cloud
    let n = rng.int(150, 225) as usize;
    let sigma = rng.uniform_f32(75.0, 125.0);
    let mut notes: Vec<(f32, f32, f32)> = Vec::with_capacity(n);
    for _ in 0..n {
        let x = rng.uniform_f32(52.0, 548.0);
        let g = (rng.f64() + rng.f64() - 1.0) as f32;
        let mut y = staff_y + g * sigma;
        y = y.clamp(54.0, 546.0);
        // snap most heads to the half-gap pitch lattice
        if rng.bernoulli(0.72) {
            let step = (y - staff_y) / (gap * 0.5);
            y = staff_y + step.round() * gap * 0.5;
        }
        let r = rng.uniform_f32(2.1, 3.5);
        let t = ((y - staff_y).abs() / 170.0).min(1.0);
        let c = lerp(pal.ink, pal.muted, t as f64 * 0.75);
        note_f(&mut pm, x, y, r, &solid(c));
        if rng.bernoulli(0.14) {
            note_h(&mut pm, x, y, r, 1.1, &solid(c));
        }
        notes.push((x, y, r));
    }
    notes.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    // beamed groups threaded through the cloud
    let n_groups = rng.int(9, 15) as usize;
    if n > 8 {
        let starts = rng.sample_indices(n - 6, n_groups);
        for &i0 in &starts {
            let m = rng.int(2, 5) as usize; // 2..4 heads per group
            let i1 = (i0 + m).min(n);
            if i1 - i0 < 2 {
                continue;
            }
            let tilt = rng.uniform_f32(-6.0, 6.0);
            let mut pts = Vec::new();
            for j in i0..i1 {
                let (x, y, _) = notes[j];
                let by = y - 17.0 - tilt * (x - notes[i0].0) * 0.04;
                stem(&mut pm, x + 2.6, y, (y - by).abs().max(6.0), true, 1.1, &ink);
                pts.push((x + 2.6, by));
            }
            polyline(&mut pm, &P(&pts), s2(3.2), &ink);
        }
    }

    // accent: highest note + fermata
    if let Some((hx, hy, hr)) = notes
        .iter()
        .copied()
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    {
        note_f(&mut pm, hx, hy, hr + 1.1, &acc);
        fermata(&mut pm, hx, hy - 16.0, 8.0, 1.5, &acc);
    }
    pm
}

// ---------------------------------------------------------------------------
// 3. RHYTHM GRID — TUPLET CELLS
// ---------------------------------------------------------------------------

/// A worksheet grid of tuplet cells: bracket over beamed ticks, some cells
/// nested or mirrored, registration crosses at the grid intersections,
/// one accented cell.
fn rhythm_grid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.5);
    let soft = solid_a(pal.ink, 0.6);

    let cols = rng.int(4, 7) as usize; // 4..6
    let rows = rng.int(4, 7) as usize;
    let gx0 = 46.0f32;
    let gx1 = 554.0f32;
    let gy0 = 58.0f32;
    let gy1 = 548.0f32;
    let cw = (gx1 - gx0) / cols as f32;
    let ch = (gy1 - gy0) / rows as f32;
    let acc_cell = rng.below(cols * rows);

    // registration crosses at interior grid intersections
    for r in 1..rows {
        for c in 1..cols {
            let x = gx0 + cw * c as f32;
            let y = gy0 + ch * r as f32;
            L(&mut pm, x - 3.0, y, x + 3.0, y, 0.8, &ghost);
            L(&mut pm, x, y - 3.0, x, y + 3.0, 0.8, &ghost);
        }
    }

    for r in 0..rows {
        for c in 0..cols {
            let cell_i = r * cols + c;
            let cx = gx0 + cw * (c as f32 + 0.5);
            let cy = gy0 + ch * (r as f32 + 0.5);
            let is_acc = cell_i == acc_cell;
            let paint = if is_acc {
                &acc
            } else if rng.bernoulli(0.28) {
                &soft
            } else {
                &ink
            };
            let n = *rng.choose(&[3usize, 5, 6, 7, 9]);
            let flip = rng.bernoulli(0.3); // bracket below the ticks
            let span = cw * rng.uniform_f32(0.52, 0.68);
            let bracket_y = if flip { cy + ch * 0.22 } else { cy - ch * 0.22 };
            let tick_y = if flip { bracket_y - 12.0 } else { bracket_y + 12.0 };

            // tuplet bracket: rule with downturned ends
            let dh = if flip { -4.0 } else { 4.0 };
            L(&mut pm, cx - span, bracket_y + dh, cx - span, bracket_y, 1.4, paint);
            L(&mut pm, cx - span, bracket_y, cx + span, bracket_y, 1.4, paint);
            L(&mut pm, cx + span, bracket_y + dh, cx + span, bracket_y, 1.4, paint);

            // beamed ticks hanging from a beam
            let tw = span * 2.0 * 0.8 / n as f32;
            let tx0 = cx - span * 0.8 + tw * 0.5;
            let th = ch * rng.uniform_f32(0.2, 0.3);
            for i in 0..n {
                let x = tx0 + tw * i as f32;
                let strong = i == 0 || (n >= 6 && i == n / 2);
                let h = th * if strong { 1.25 } else { 1.0 };
                let dir = if flip { -h } else { h };
                L(&mut pm, x, tick_y, x, tick_y + dir, if strong { 2.6 } else { 1.7 }, paint);
                if rng.bernoulli(0.3) {
                    dot(&mut pm, x + tw * 0.45, tick_y + if flip { -h - 3.0 } else { h + 3.0 }, 0.9, paint);
                }
            }
            L(&mut pm, tx0 - tw * 0.1, tick_y, tx0 + tw * (n as f32 - 0.4), tick_y, 3.0, paint);

            // occasional nested double bracket (tuplet inside a tuplet)
            if rng.bernoulli(0.22) {
                let b2 = bracket_y + if flip { -7.5 } else { 7.5 };
                let dh2 = if flip { -3.5 } else { 3.5 };
                L(&mut pm, cx - span * 1.15, b2 + dh2, cx - span * 1.15, b2, 1.0, paint);
                L(&mut pm, cx - span * 1.15, b2, cx + span * 1.15, b2, 1.0, paint);
                L(&mut pm, cx + span * 1.15, b2 + dh2, cx + span * 1.15, b2, 1.0, paint);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 4. MEASURE STACK — TIME SIGNATURE FIELD
// ---------------------------------------------------------------------------

/// A vertical stack of measure bands: aligned barlines, dice-dot time
/// signature stacks (numerator filled over denominator hollow), each
/// measure's beats hung from a beam with a full-height downbeat tick,
/// repeat signs, one accented measure.
fn bars_alt(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.55);
    let soft = solid_a(pal.ink, 0.75);

    let rows = rng.int(6, 10) as usize; // 6..9
    let y0 = 54.0f32;
    let y1 = 552.0f32;
    let rh = (y1 - y0) / rows.max(1) as f32;
    let mx0 = 78.0;
    let mx1 = 548.0;
    let acc_row = rng.below(rows);

    for r in 0..rows {
        let ya = y0 + rh * r as f32 + rh * 0.18;
        let yb = y0 + rh * (r + 1) as f32 - rh * 0.18;
        let mid = (ya + yb) * 0.5;
        let band = yb - ya;
        let paint = if r == acc_row { &acc } else { &ink };
        let faint: &tiny_skia::Paint = if r == acc_row {
            &acc
        } else if rng.bernoulli(0.25) {
            &ghost
        } else {
            &soft
        };

        // barlines
        L(&mut pm, mx0, ya, mx0, yb, 2.6, &ink);
        if r == rows - 1 {
            L(&mut pm, mx1 - 4.0, ya, mx1 - 4.0, yb, 1.4, &ink);
            L(&mut pm, mx1, ya, mx1, yb, 4.2, &ink);
        } else {
            L(&mut pm, mx1, ya, mx1, yb, 2.0, &ink);
        }

        // repeat sign on some rows: bold barline + two dots
        if rng.bernoulli(0.25) {
            let rx = mx0 + 18.0;
            L(&mut pm, rx, ya + 2.0, rx, yb - 2.0, 3.4, &ink);
            dot(&mut pm, rx - 8.0, mid - 6.0, 2.0, &ink);
            dot(&mut pm, rx - 8.0, mid + 6.0, 2.0, &ink);
        }

        // time signature dot stack at left: numerator over denominator
        let num = rng.int(2, 9) as i32;
        let den = rng.int(2, 13) as i32;
        let sig_x = mx0 + 50.0;
        let sgh = band * 0.86;
        if num <= 4 {
            for i in 0..num {
                let y = mid - sgh * 0.27 + sgh * 0.54 * i as f32 / (num - 1).max(1) as f32;
                dot(&mut pm, sig_x, y, 2.3, paint);
            }
        } else {
            for i in 0..num {
                let a = TAU * i as f32 / num as f32 - std::f32::consts::FRAC_PI_2;
                dot(&mut pm, sig_x + a.cos() * 9.0, mid - sgh * 0.24 + a.sin() * 9.0, 2.3, paint);
            }
        }
        let dn = den.min(6);
        for i in 0..dn {
            let y = mid + sgh * 0.54 - (sgh * 0.46) * i as f32 / (dn - 1).max(1) as f32;
            ring(&mut pm, sig_x, y, 2.3, 1.2, paint);
        }

        // the measure's beats hung from a beam (beamed-measure row)
        let beam_y = ya + band * 0.26;
        let tick_x0 = mx0 + 84.0;
        let tick_x1 = mx1 - 14.0;
        let w = tick_x1 - tick_x0;
        L(&mut pm, tick_x0 - 6.0, beam_y, tick_x1, beam_y, 3.8, paint);
        let nb = (num - 1).max(1);
        for b in 0..num {
            let x = tick_x0 + w * b as f32 / nb as f32;
            let strong = b == 0;
            // downbeat tick reaches across the whole band, others shorter
            let h = band * if strong { 0.5 } else { rng.uniform_f32(0.22, 0.34) };
            L(&mut pm, x, beam_y, x, beam_y + h, if strong { 3.4 } else { 1.8 }, faint);
            // sixteenth counter-beam on some measures
            if rng.bernoulli(0.4) {
                L(&mut pm, x, beam_y + 7.0, (x + w / nb as f32).min(tick_x1), beam_y + 7.0, 1.6, faint);
            }
        }
        // subdivision dots between beats
        for b in 0..nb {
            let x0 = tick_x0 + w * b as f32 / nb as f32;
            let x1 = tick_x0 + w * (b + 1) as f32 / nb as f32;
            dot(&mut pm, (x0 + x1) * 0.5, beam_y + 16.0, 1.1, faint);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 5. ARPEGGIO SWEEP — HARP GLISS
// ---------------------------------------------------------------------------

/// Log-spaced harp strings (noteheads at both ends, ties across the tops),
/// crossed by a sweep mark that thickens downward, plucked intersections
/// dotted, plus the vertical arpeggio squiggle at the dense left edge.
fn arpeggio(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.55);

    let n = rng.int(13, 20) as usize;
    let y_top = 66.0f32;
    let y_bot = 534.0f32;
    // log-spaced strings: dense at the left like a real harp
    let lx = 84.0f32;
    let rx = 538.0f32;
    let k = rng.uniform_f32(0.42, 0.62);
    let mut xs = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f64 / (n - 1).max(1) as f64;
        xs.push(lx + (rx - lx) * t.powf(k as f64) as f32);
    }
    // string weight grows toward the right (bass strings)
    for (i, &x) in xs.iter().enumerate() {
        let t = i as f32 / n as f32;
        let w = 0.9 + t * 1.1;
        let c = lerp(pal.ink, pal.muted, ((1.0 - t) * 0.55) as f64);
        let tilt = rng.uniform_f32(-4.0, 4.0);
        L(&mut pm, x, y_top, x + tilt, y_bot, w, &solid(c));
        note_f(&mut pm, x, y_top - 7.0, 2.6, &solid(c));
        note_f(&mut pm, x + tilt, y_bot + 7.0, 2.6, &solid(c));
    }
    // ties across the tops of adjacent strings
    for i in 1..xs.len() {
        if rng.bernoulli(0.38) {
            let xm = (xs[i - 1] + xs[i]) * 0.5;
            let y = y_top - 15.0;
            stroke_quad_curve(&mut pm, s2(xs[i - 1]), s2(y), s2(xs[i]), s2(y), -0.18, s2(1.3), &ghost);
            dot(&mut pm, xm, y, 0.8, &ghost);
        }
    }

    // the sweep: a diagonal stroke crossing every string, thickening downward
    let rev = rng.bernoulli(0.5);
    let (sx, sy, ex, ey) = if rev {
        (rng.uniform_f32(60.0, 100.0), y_bot - rng.uniform_f32(0.0, 40.0),
         rx + 10.0, y_top + rng.uniform_f32(0.0, 40.0))
    } else {
        (rng.uniform_f32(60.0, 100.0), y_top + rng.uniform_f32(0.0, 40.0),
         rx + 10.0, y_bot - rng.uniform_f32(0.0, 40.0))
    };
    let steps = 46;
    for i in 0..steps {
        let t0 = i as f32 / steps as f32;
        let t1 = (i + 1) as f32 / steps as f32;
        let x0 = sx + (ex - sx) * t0;
        let y0 = sy + (ey - sy) * t0;
        let x1 = sx + (ex - sx) * t1;
        let y1 = sy + (ey - sy) * t1;
        let w = 2.2 + 13.0 * t0;
        let c = lerp(pal.ink, pal.accent, (t0 * 0.9).min(1.0) as f64);
        L(&mut pm, x0, y0, x1, y1, w, &solid(c));
    }

    // plucked points: dots where the sweep crosses strings
    for &x in xs.iter() {
        let t = ((x - sx) / (ex - sx).max(1.0)).clamp(0.0, 1.0);
        let y = sy + (ey - sy) * t;
        if y > y_top && y < y_bot {
            note_f(&mut pm, x, y, 3.0, &ink);
        }
    }

    // arpeggio squiggle: vertical wavy line in the dense left zone
    let ax = lx + 10.0;
    let mut pts = Vec::new();
    let amp = rng.uniform_f32(3.5, 5.5);
    let waves = rng.int(16, 22);
    for i in 0..=(waves * 6) {
        let t = i as f32 / (waves * 6) as f32;
        let y = y_top + (y_bot - y_top) * t;
        pts.push((ax + (t * waves as f32 * TAU).sin() * amp, y));
    }
    polyline(&mut pm, &P(&pts), s2(2.4), &acc);
    dot(&mut pm, ax, y_top - 6.0, 2.2, &acc);
    dot(&mut pm, ax, y_bot + 6.0, 2.2, &acc);
    pm
}

// ---------------------------------------------------------------------------
// 6. CANON MIRROR — RETROGRADE PAIR
// ---------------------------------------------------------------------------

/// A melodic theme across the top and its exact point-reflection (retrograde
/// inversion) across the bottom: filled beamed heads above, hollow echo
/// below, ghost staves behind both, the mirror point marked at plate centre.
fn canon(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.34);
    let staff_p = solid_a(pal.muted, 0.62);

    let cy_top = rng.uniform_f32(150.0, 200.0);
    let cy_bot = 600.0 - cy_top;
    let gap = 7.0f32;
    let gx0 = 64.0;
    let gx1 = 556.0;

    // ghost staves + octave ledger hairlines
    for &cy in [cy_top, cy_bot].iter() {
        for i in -2i32..=2 {
            let y = cy + gap * i as f32;
            L(&mut pm, gx0, y, gx1, y, 1.05, &staff_p);
        }
        for i in [-5i32, -4, 4, 5] {
            let y = cy + gap * i as f32;
            L(&mut pm, gx0 + 10.0, y, gx1 - 10.0, y, 0.8, &ghost);
        }
        // time-signature dot stack at the left of each staff
        let num = rng.int(2, 7) as i32;
        for i in 0..num {
            let y = cy - 6.0 + 12.0 * i as f32 / (num - 1).max(1) as f32;
            dot(&mut pm, gx0 + 14.0, y, 2.0, &staff_p);
        }
        for i in 0..rng.int(2, 6) {
            let y = cy + 6.0 + 9.0 * i as f32;
            ring(&mut pm, gx0 + 26.0, y, 2.0, 1.0, &ghost);
        }
    }

    // the theme: bounded pitch walk
    let m = rng.int(26, 40) as usize;
    let step = (gx1 - gx0 - 44.0) / (m - 1).max(1) as f32;
    let mut p: f32 = rng.uniform_f32(-2.0, 2.0);
    let mut pts: Vec<(f32, f32, f32)> = Vec::with_capacity(m);
    for i in 0..m {
        p = (p + rng.uniform_f32(-3.0, 3.4)).clamp(-9.0, 9.0);
        let x = gx0 + 32.0 + step * i as f32;
        let y = cy_top - p * gap * 0.5;
        pts.push((x, y, p));
    }

    // melodic thread through the theme (visible, not ghost)
    let thread = solid_a(pal.ink, 0.66);
    polyline(&mut pm, &P(&pts.iter().map(|&(x, y, _)| (x, y)).collect::<Vec<_>>()), s2(1.6), &thread);
    for &(x, y, _p) in pts.iter() {
        note_f(&mut pm, x, y, 3.2, &ink);
        stem(&mut pm, x + 2.9, y, 17.0, true, 1.1, &ink);
    }
    // beam groups across the theme
    let mut i0 = 0usize;
    while i0 < pts.len() {
        let g = rng.int(3, 6) as usize;
        let i1 = (i0 + g).min(pts.len());
        if i1 - i0 >= 2 {
            let mut bpts: Vec<(f32, f32)> = Vec::new();
            for j in i0..i1 {
                bpts.push((pts[j].0 + 2.9, pts[j].1 - 17.0));
            }
            polyline(&mut pm, &P(&bpts), s2(3.4), &ink);
            if rng.bernoulli(0.45) && i1 - i0 >= 3 {
                let b2: Vec<(f32, f32)> = bpts.iter().map(|&(x, y)| (x, y + 5.0)).collect();
                polyline(&mut pm, &P(&b2), s2(1.8), &ink);
            }
        }
        i0 += g;
    }
    // retrograde inversion below: hollow echo, stems down
    let bottom: Vec<(f32, f32)> = pts.iter().map(|&(x, y, _)| (600.0 - x, cy_bot + (y - cy_top))).collect();
    polyline(&mut pm, &P(&bottom), s2(1.6), &thread);
    for &(x, y) in bottom.iter() {
        note_h(&mut pm, x, y, 3.2, 1.3, &ink);
        stem(&mut pm, x - 2.9, y, 17.0, false, 1.1, &ink);
    }
    // mirrored beams below
    let mut i0 = 0usize;
    while i0 < bottom.len() {
        let g = rng.int(3, 6) as usize;
        let i1 = (i0 + g).min(bottom.len());
        if i1 - i0 >= 2 {
            let bpts: Vec<(f32, f32)> = (i0..i1).map(|j| (bottom[j].0 - 2.9, bottom[j].1 + 17.0)).collect();
            polyline(&mut pm, &P(&bpts), s2(3.4), &ink);
        }
        i0 += g;
    }

    // accents: the theme's first note and the echo's first note
    if let Some(&(t0x, t0y, _)) = pts.first() {
        note_f(&mut pm, t0x, t0y, 4.0, &acc);
    }
    if let Some(&(b0x, b0y)) = bottom.last() {
        note_h(&mut pm, b0x, b0y, 4.0, 1.6, &acc);
    }

    // the mirror point at plate centre
    let mx = 300.0;
    let my = (cy_top + cy_bot) * 0.5;
    ring(&mut pm, mx, my, 5.5, 1.5, &acc);
    L(&mut pm, mx - 9.0, my, mx - 2.0, my, 1.1, &acc);
    L(&mut pm, mx + 2.0, my, mx + 9.0, my, 1.1, &acc);
    L(&mut pm, mx, my - 9.0, mx, my - 2.0, 1.1, &acc);
    L(&mut pm, mx, my + 2.0, mx, my + 9.0, 1.1, &acc);
    pm
}

// ---------------------------------------------------------------------------
// 7. FUGUE ENTRIES — VOICE STRANDS
// ---------------------------------------------------------------------------

/// Staggered subject entries across voice strands: each band carries the
/// same pitch sequence entering later and later, entry rules marking each
/// arrival, free counterpoint continuing after the subject, the final
/// entry accented and the last measure ruled off with a double bar.
fn fugue(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.42);
    let cont = solid_a(pal.ink, 0.7);

    let n_v = rng.int(4, 7) as usize; // 4..6 voices
    let sub_len = rng.int(10, 17) as usize;
    // the subject: bounded pitch walk shared by every voice
    let mut sp: Vec<f32> = Vec::with_capacity(sub_len);
    let mut p: f32 = 0.0;
    for _ in 0..sub_len {
        p = (p + rng.uniform_f32(-2.6, 3.0)).clamp(-4.5, 4.5);
        sp.push(p);
    }
    let stepx = rng.uniform_f32(9.5, 12.5);
    let stride = rng.uniform_f32(58.0, 88.0);
    let y0 = 80.0f32;
    let y1 = 540.0f32;
    let half = 15.0f32; // band half-height
    let g = 1.5f32;

    let mut last_cy = y0;
    for v in 0..n_v {
        let cy = y0 + (y1 - y0) * v as f32 / (n_v - 1).max(1) as f32;
        last_cy = cy;
        // each voice strand is a five-line mini staff
        for i in -2i32..=2 {
            let y = cy + half * i as f32 / 2.0;
            L(&mut pm, 52.0, y, 552.0, y, 0.8, &ghost);
        }
        // measure barlines across the strand
        let mut bx = 52.0 + rng.uniform_f32(30.0, 70.0);
        while bx < 540.0 {
            L(&mut pm, bx, cy - half, bx, cy + half, 1.0, &ghost);
            bx += rng.uniform_f32(70.0, 120.0);
        }

        let entry_x = 58.0 + v as f32 * stride;
        // transposition: voices spread outward from the centre
        let trans = (v as f32 - (n_v - 1) as f32 * 0.5) * 2.2;
        let is_last = v == n_v - 1;
        let subj_paint = if is_last { &acc } else { &ink };

        // quarter rests before the entry (zigzag glyphs, muted)
        let mut rx = 62.0;
        while rx < entry_x - 10.0 {
            let ry = cy;
            polyline(
                &mut pm,
                &P(&[(rx, ry - 8.0), (rx + 2.5, ry - 2.0), (rx - 1.5, ry + 2.0), (rx + 2.5, ry + 8.0)]),
                s2(1.5),
                &ghost,
            );
            rx += 26.0;
        }

        // entry rule (bold vertical at the arrival)
        L(&mut pm, entry_x - 4.0, cy - half, entry_x - 4.0, cy + half, if is_last { 3.2 } else { 2.2 }, subj_paint);

        // subject notes: heads + stems, threaded together
        let mut subj_pts: Vec<(f32, f32)> = Vec::new();
        for (i, &pp) in sp.iter().enumerate() {
            let x = entry_x + stepx * i as f32;
            if x > 536.0 {
                break;
            }
            let y = cy - (pp + trans).clamp(-8.5, 8.5) * g;
            subj_pts.push((x, y));
            if is_last {
                note_f(&mut pm, x, y, 2.9, &acc);
            } else {
                note_h(&mut pm, x, y, 2.9, 1.25, &ink);
            }
            stem(&mut pm, x + 2.6, y, 13.0, true, 1.0, subj_paint);
        }
        if subj_pts.len() >= 2 {
            polyline(&mut pm, &P(&subj_pts), s2(1.3), &solid_a(pal.ink, 0.5));
        }

        // free counterpoint after the subject: muted heads with beams
        let mut cp = sp.last().copied().unwrap_or(0.0);
        let mut x = entry_x + stepx * sub_len as f32 + 4.0;
        let mut cp_group: Vec<(f32, f32)> = Vec::new();
        while x < 536.0 {
            cp = (cp + rng.uniform_f32(-2.2, 2.4)).clamp(-7.0, 7.0);
            let y = cy - (cp + trans).clamp(-8.5, 8.5) * g;
            note_f(&mut pm, x, y, 2.3, &cont);
            stem(&mut pm, x + 2.1, y, 11.0, true, 0.9, &cont);
            cp_group.push((x + 2.1, y - 11.0));
            if cp_group.len() >= rng.int(2, 4) as usize {
                polyline(&mut pm, &P(&cp_group), s2(2.4), &cont);
                cp_group.clear();
            }
            x += stepx * rng.uniform_f32(1.5, 2.4);
        }
        if cp_group.len() >= 2 {
            polyline(&mut pm, &P(&cp_group), s2(2.4), &cont);
        }
    }
    // final double bar spanning all strands
    let top = y0 - half;
    let bot = last_cy + half;
    L(&mut pm, 546.0, top, 546.0, bot, 1.3, &ink);
    L(&mut pm, 551.0, top, 551.0, bot, 3.6, &ink);
    pm
}

// ---------------------------------------------------------------------------
// 8. TONE CLUSTER — PIANO BAND
// ---------------------------------------------------------------------------

/// Cluster band geometry: wide trapezoid bands of tightly packed chromatic
/// strokes with ragged sine edges (the forearm shade densest in the
/// accented band), anchored by a keyboard strip at the left margin.
fn cluster(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ink_soft = solid_a(pal.ink, 0.55);
    let ghost = solid_a(pal.muted, 0.5);

    // keyboard strip (vertical) at the left margin
    let kx = 56.0;
    let kw = 20.0;
    let n_keys = rng.int(11, 15) as usize;
    let ky0 = 72.0;
    let ky1 = 536.0;
    let kh = (ky1 - ky0) / n_keys as f32;
    for i in 0..n_keys {
        let y = ky0 + kh * i as f32;
        stroke_rect(&mut pm, s2(kx), s2(y), s2(kw), s2(kh), s2(1.0), &ink_soft);
        if i % 2 == 0 && i < n_keys - 1 {
            fill_rect(&mut pm, s2(kx + kw * 0.55), s2(y + kh * 0.2), s2(kw * 0.42), s2(kh * 0.62), &ink);
        }
    }

    // cluster bands
    let n_c = rng.int(2, 5) as usize; // 2..4
    let acc_i = rng.below(n_c);
    let cx0 = 104.0;
    let cx1 = rng.uniform_f32(470.0, 540.0);
    let ys: Vec<f32> = (0..n_c)
        .map(|i| 130.0 + (i as f32 + 0.5) * 340.0 / n_c as f32)
        .collect();
    for (ci, &cy) in ys.iter().enumerate() {
        let band = rng.uniform_f32(34.0, 72.0);
        let is_acc = ci == acc_i;
        let paint = if is_acc { &acc } else { &ink };
        // ragged edges: sum of two sines
        let (a1, f1, p1) = (rng.uniform_f32(1.4, 3.2), rng.uniform_f32(0.02, 0.05), rng.uniform_f32(0.0, TAU));
        let (a2, f2, p2) = (rng.uniform_f32(0.8, 1.8), rng.uniform_f32(0.08, 0.16), rng.uniform_f32(0.0, TAU));
        let (b1, q1, r1) = (rng.uniform_f32(1.4, 3.2), rng.uniform_f32(0.02, 0.05), rng.uniform_f32(0.0, TAU));
        let (b2, q2, r2) = (rng.uniform_f32(0.8, 1.8), rng.uniform_f32(0.08, 0.16), rng.uniform_f32(0.0, TAU));
        let top_y = |x: f32| cy - band * 0.5 - a1 * (x * f1 + p1).sin() - a2 * (x * f2 + p2).sin();
        let bot_y = |x: f32| cy + band * 0.5 + b1 * (x * q1 + r1).sin() + b2 * (x * q2 + r2).sin();
        // laddered slope: bands tilt gently
        let tilt = rng.uniform_f32(-14.0, 14.0);
        let shift = |x: f32, y0: f32, y1: f32| y0 + (y1 - y0) * (x - cx0) / (cx1 - cx0).max(1.0);
        // interior chromatic ticks
        let spacing = if is_acc { 2.0 } else { 3.1 };
        let tick_paint = if is_acc { &acc } else { &ink_soft };
        let mut x = cx0 + 2.5;
        while x < cx1 - 2.0 {
            let ty = shift(x, top_y(x), top_y(x + tilt));
            let by = shift(x, bot_y(x), bot_y(x + tilt));
            L(&mut pm, x, ty + 1.5, x, by - 1.5, 1.15, tick_paint);
            x += spacing;
        }
        // outline: top edge, right cap, bottom edge, left cap
        let n_e = 46;
        let mut edge: Vec<(f32, f32)> = Vec::with_capacity(n_e + 1);
        for i in 0..=n_e {
            let x = cx0 + (cx1 - cx0) * i as f32 / n_e as f32;
            edge.push((x, shift(x, top_y(x), top_y(x + tilt))));
        }
        polyline(&mut pm, &P(&edge), s2(2.4), paint);
        L(&mut pm, cx1, shift(cx1, top_y(cx1), top_y(cx1 + tilt)), cx1, shift(cx1, bot_y(cx1), bot_y(cx1 + tilt)), 2.4, paint);
        let mut edge2: Vec<(f32, f32)> = Vec::with_capacity(n_e + 1);
        for i in 0..=n_e {
            let x = cx0 + (cx1 - cx0) * i as f32 / n_e as f32;
            edge2.push((x, shift(x, bot_y(x), bot_y(x + tilt))));
        }
        polyline(&mut pm, &P(&edge2), s2(2.4), paint);
        L(&mut pm, cx0, top_y(cx0), cx0, bot_y(cx0), 2.4, paint);
        // tie dots above the accented cluster
        if is_acc {
            for i in 0..5 {
                let x = cx0 + 24.0 + i as f32 * 22.0;
                if x < cx1 - 20.0 {
                    dot(&mut pm, x, shift(x, top_y(x), top_y(x + tilt)) - 9.0, 1.6, &acc);
                }
            }
        }
    }
    // brace linking the keyboard to the first band
    let by0 = 108.0;
    let by1 = 540.0;
    stroke_quad_curve(&mut pm, s2(88.0), s2(by0), s2(88.0), s2((by0 + by1) / 2.0), 0.12, s2(1.4), &ghost);
    stroke_quad_curve(&mut pm, s2(88.0), s2((by0 + by1) / 2.0), s2(88.0), s2(by1), -0.12, s2(1.4), &ghost);
    pm
}

// ---------------------------------------------------------------------------
// 9. WAVEFORM MOUNTAIN — PEAK TRACE
// ---------------------------------------------------------------------------

/// Layered waveform silhouettes read as mountain ranges: vertical hatching
/// from baseline to modulated peak, the crest traced as a polyline, crest
/// ticks marking local maxima, the tallest peak flagged in accent.
fn waveform_alt(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let layers = rng.int(4, 7) as usize; // 4..6
    let field = fbm(rng, 140, 3, 4);
    let acc = solid(pal.accent);

    let mut front_peak: (f32, f32) = (300.0, 300.0);
    for k in 0..layers {
        let t = k as f32 / (layers - 1).max(1) as f32;
        let base = 158.0 + 300.0 * t;
        let amp = (190.0 - 105.0 * t) * rng.uniform_f32(0.85, 1.15);
        let row = 20.0 + k as f32 * 18.0;
        let c = lerp(pal.muted, pal.ink, (t * 0.75 + 0.25) as f64);
        let hatch = solid_a(c, 0.42 + t * 0.3);
        let trace = solid(c);
        // vertical hatching: baseline to peak
        let mut peak_pts: Vec<(f32, f32)> = Vec::new();
        let mut x = 58.0f32;
        while x <= 542.0 {
            let u = (x - 58.0) / 484.0;
            let env = (u * (1.0 - u) * 4.0).max(0.0).sqrt();
            let n = sample_bilinear(&field, 140, 140, x / 600.0 * 140.0, row);
            let h = amp * env * (0.3 + 0.7 * n);
            let y = base - h;
            if env > 0.02 {
                L(&mut pm, x, base, x, y, 1.05, &hatch);
            }
            peak_pts.push((x, y));
            x += 3.4;
        }
        // baseline
        L(&mut pm, 54.0, base, 546.0, base, 0.8, &trace);
        // crest trace
        polyline(&mut pm, &P(&peak_pts), s2(if t > 0.6 { 2.0 } else { 1.2 }), &trace);
        // crest ticks on the front layer
        if t > 0.75 {
            let mut i = 2;
            while i < peak_pts.len().saturating_sub(2) {
                let (x, y) = peak_pts[i];
                if y < peak_pts[i - 2].1 && y < peak_pts[i + 2].1 {
                    L(&mut pm, x, y, x, y - 6.0, 1.3, &trace);
                    if y < front_peak.1 {
                        front_peak = (x, y);
                    }
                    i += 5;
                } else {
                    i += 1;
                }
            }
        }
    }
    // accent: flag on the tallest front peak
    let (fx, fy) = front_peak;
    L(&mut pm, fx, fy - 2.0, fx, fy - 20.0, 1.6, &acc);
    L(&mut pm, fx, fy - 20.0, fx + 10.0, fy - 16.0, 1.6, &acc);
    dot(&mut pm, fx, fy - 4.0, 1.8, &acc);
    pm
}

// ---------------------------------------------------------------------------
// 10. SONOGRAM BANDS — HARMONIC STRATA
// ---------------------------------------------------------------------------

/// Harmonic strata: log-spaced horizontal bands, each a vibrato-wiggled
/// line with a soft echo and sampled partial dots, a frequency ruler at
/// the left, octave-pair brackets at the right, the fundamental accented.
fn spectragram_alt(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ghost = solid_a(pal.muted, 0.45);

    let kn = rng.int(9, 13) as usize; // harmonic rows
    let lx = 64.0;
    let rx = 538.0;
    let top_y = 66.0;
    let bot_y = 540.0;
    let mut ys: Vec<f32> = Vec::with_capacity(kn);
    for k in 0..kn {
        let u = (1.0 + k as f32).ln() / (1.0 + kn as f32).ln();
        ys.push(bot_y - (bot_y - top_y) * u);
    }
    // frequency ruler at the left
    L(&mut pm, lx - 10.0, top_y - 8.0, lx - 10.0, bot_y + 8.0, 1.1, &ghost);
    let mut rows: Vec<Vec<(f32, f32)>> = Vec::with_capacity(kn);
    for (k, &yk) in ys.iter().enumerate() {
        L(&mut pm, lx - 14.0, yk, lx - 6.0, yk, 1.0, &ghost);
        let vib = rng.uniform_f32(1.4, 3.6) * (1.0 - k as f32 / kn as f32 * 0.5);
        let fr = rng.uniform_f32(0.06, 0.14);
        let ph = rng.uniform_f32(0.0, TAU);
        let am_f = rng.uniform_f32(0.006, 0.012);
        let am_p = rng.uniform_f32(0.0, TAU);
        let is_fund = k == 0;
        let c = if is_fund { pal.accent } else { lerp(pal.ink, pal.muted, ((k as f32 / kn as f32) * 0.55) as f64) };
        let w = (6.2 - 3.4 * (k as f32 / kn as f32)) * rng.uniform_f32(0.85, 1.15);
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(120);
        let mut x = lx;
        while x <= rx {
            let am = 0.55 + 0.45 * (x * am_f + am_p).sin();
            pts.push((x, yk + vib * am * (x * fr + ph).sin()));
            x += 4.0;
        }
        polyline(&mut pm, &P(&pts), s2(w), &solid(c));
        // soft echo line beneath (the shade of the stratum)
        let echo: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (x, y + w * 0.85)).collect();
        polyline(&mut pm, &P(&echo), s2(w * 0.55), &solid_a(c, 0.28));
        rows.push(pts);
    }
    // partial dots sampled along each row
    for (k, row) in rows.iter().enumerate() {
        let stride = if k % 3 == 0 { 3 } else { 4 };
        let r = (3.1 - 1.7 * k as f32 / kn as f32).max(1.2);
        let c = if k == 0 { pal.accent } else { lerp(pal.ink, pal.muted, 0.25) };
        for (i, &(x, y)) in row.iter().enumerate() {
            if i % stride == 1 && x > lx + 8.0 && x < rx - 8.0 {
                dot(&mut pm, x, y, r * 0.55, &solid(c));
            }
        }
    }
    // octave-pair brackets on the right edge
    let pairs = [(0usize, 1usize), (1, 3.min(kn - 1)), (3.min(kn - 1), (7).min(kn - 1))];
    for (a, b) in pairs.iter() {
        if *b > *a && *b < rows.len() && !rows[*a].is_empty() && !rows[*b].is_empty() {
            let ya = rows[*a].last().map(|&p| p.1).unwrap_or(bot_y);
            let yb = rows[*b].last().map(|&p| p.1).unwrap_or(top_y);
            L(&mut pm, rx + 4.0, ya, rx + 4.0, yb, 1.2, &ghost);
            L(&mut pm, rx + 4.0, ya, rx + 1.0, ya, 1.2, &ghost);
            L(&mut pm, rx + 4.0, yb, rx + 1.0, yb, 1.2, &ghost);
            dot(&mut pm, rx + 4.0, (ya + yb) * 0.5, 1.0, &ghost);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 11. TEMPO CURVE — RITARDANDO MAP
// ---------------------------------------------------------------------------

/// A ritardando drawn as a map: measure barlines whose spacing widens as
/// the tempo curve flattens, metronome pendulum marks at the bar tops,
/// iso-tempo ghost hairlines, a tempo ruler at the left, the final bar
/// accented under a fermata.
fn tempo(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.3);
    let soft = solid_a(pal.ink, 0.62);

    let n_bars = rng.int(11, 17) as usize;
    let base_y = 506.0f32;
    let x_left = 70.0f32;
    let x_right = 548.0f32;
    // bar positions with widening spacing (the ritardando)
    let mut fracs: Vec<f32> = Vec::with_capacity(n_bars);
    let mut sum = 0.0f32;
    for i in 0..n_bars {
        let t = i as f32 / n_bars as f32;
        let f = 1.0 + 2.4 * t.powf(1.7);
        fracs.push(f);
        sum += f;
    }
    let scale = (x_right - x_left) / sum.max(0.001);
    let mut xs: Vec<f32> = Vec::with_capacity(n_bars + 1);
    let mut x = x_left;
    xs.push(x);
    for &f in &fracs {
        x += f * scale;
        xs.push(x);
    }
    // bar heights grow as the tempo relaxes
    let hs: Vec<f32> = (0..=n_bars)
        .map(|i| 110.0 + 265.0 * (i as f32 / n_bars as f32).powf(0.75))
        .collect();

    // iso-tempo ghost hairlines
    for k in 1..=3 {
        let y = base_y - 140.0 * k as f32;
        L(&mut pm, x_left - 8.0, y, 552.0, y, 0.8, &ghost);
        dot(&mut pm, x_left - 12.0, y, 1.1, &ghost);
    }

    // baseline + tempo ruler
    L(&mut pm, x_left - 10.0, base_y, 552.0, base_y, 2.2, &ink);
    L(&mut pm, x_left - 14.0, base_y - 350.0, x_left - 14.0, base_y, 1.0, &soft);
    for k in 0..=7 {
        let y = base_y - 350.0 + 50.0 * k as f32;
        L(&mut pm, x_left - 18.0, y, x_left - 10.0, y, 1.0, &soft);
        if k % 2 == 0 {
            dot(&mut pm, x_left - 22.0, y, 1.2, &soft);
        }
    }

    // barlines + curve + metronome arms
    let mut tops: Vec<(f32, f32)> = Vec::with_capacity(n_bars + 1);
    for i in 0..xs.len() {
        let top = base_y - hs[i];
        tops.push((xs[i], top));
        let is_last = i == xs.len() - 1;
        if i > 0 {
            L(&mut pm, xs[i], base_y, xs[i], top, if is_last { 3.4 } else { 1.2 }, if is_last { &acc } else { &ink });
        }
        // metronome pendulum mark at the bar top
        if i % 2 == 0 {
            let arm_len = 14.0;
            let (ax, ay) = (xs[i] - 6.0, top - arm_len);
            L(&mut pm, xs[i], top, ax, ay, 1.3, &ink);
            dot(&mut pm, ax, ay, 2.0, &ink);
        }
        // foot dot on the baseline
        if i > 0 {
            dot(&mut pm, xs[i], base_y, 1.3, &ink);
        }
    }
    // the tempo curve itself
    polyline(&mut pm, &P(&tops), s2(2.6), &ink);

    // accent: the last bar carries a fermata (the arriving stillness)
    let (lx, ly) = *tops.last().unwrap_or(&(300.0, base_y));
    fermata(&mut pm, lx, ly - 26.0, 10.0, 1.7, &acc);
    dot(&mut pm, lx, ly, 3.4, &acc);
    pm
}

// ---------------------------------------------------------------------------
// 12. DYNAMIC WEDGE — HAIRPIN FIELD
// ---------------------------------------------------------------------------

/// Crescendo/decrescendo hairpins nested in rows over ghost staves: wedges
/// opening and closing in sequence, inner nested echoes, volume dots at the
/// open ends, measure ticks beneath, one grand hairpin in accent.
fn dynamics(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.28);
    let soft = solid_a(pal.ink, 0.62);

    let rows = rng.int(3, 5) as usize; // 3..4 rows
    let y0 = 118.0f32;
    let y1 = 488.0f32;
    let acc_row = rng.below(rows);
    let mut acc_done = false;

    for r in 0..rows {
        let yc = y0 + (y1 - y0) * r as f32 / (rows - 1).max(1) as f32;
        // ghost five-line staff under the row
        let gap = 6.4;
        for i in -2i32..=2 {
            let y = yc + gap * i as f32;
            L(&mut pm, 56.0, y, 552.0, y, 0.8, &ghost);
        }
        let is_acc_row = r == acc_row;
        // hairpin sequence across the row
        let mut x = 74.0f32;
        let mut opening = rng.bernoulli(0.5);
        let mut seq_i = 0usize;
        while x < 508.0 {
            let len = rng.uniform_f32(52.0, 118.0);
            let spread = rng.uniform_f32(16.0, 42.0);
            // the grand accent hairpin: centre of the accent row
            let grand = is_acc_row && !acc_done && seq_i == 1;
            let paint = if grand { &acc } else { &ink };
            let sp = if grand { spread * 1.5 } else { spread };
            let w = if grand { 3.4 } else { rng.uniform_f32(1.5, 2.6) };
            if opening {
                // crescendo: apex at left, opens rightward
                L(&mut pm, x, yc, x + len, yc - sp, w, paint);
                L(&mut pm, x, yc, x + len, yc + sp, w, paint);
                dot(&mut pm, x + len, yc - sp, 2.2, paint);
                dot(&mut pm, x + len, yc + sp, 2.2, paint);
            } else {
                // decrescendo: opens left, apex at right
                L(&mut pm, x, yc - sp, x + len, yc, w, paint);
                L(&mut pm, x, yc + sp, x + len, yc, w, paint);
                dot(&mut pm, x, yc - sp, 2.2, paint);
                dot(&mut pm, x, yc + sp, 2.2, paint);
            }
            // nested inner echo
            if rng.bernoulli(0.42) {
                let (ix, il) = if opening { (x + len * 0.18, len * 0.64) } else { (x + len * 0.18, len * 0.64) };
                let isp = sp * 0.5;
                if opening {
                    L(&mut pm, ix, yc, ix + il, yc - isp, w * 0.7, &soft);
                    L(&mut pm, ix, yc, ix + il, yc + isp, w * 0.7, &soft);
                } else {
                    L(&mut pm, ix, yc - isp, ix + il, yc, w * 0.7, &soft);
                    L(&mut pm, ix, yc + isp, ix + il, yc, w * 0.7, &soft);
                }
            }
            // measure tick beneath at the apex
            let apex_x = if opening { x } else { x + len };
            L(&mut pm, apex_x, yc + 44.0, apex_x, yc + 51.0, 1.1, &ghost);
            if grand {
                acc_done = true;
            }
            x += len + rng.uniform_f32(8.0, 26.0);
            opening = !opening;
            seq_i += 1;
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 13. METER MODULATION — PULSE REGRID
// ---------------------------------------------------------------------------

/// A pulse grid re-barred midway: evenly spaced pulse ticks on lanes,
/// the old barlines ghosted past the pivot, the new accent barlines
/// regrouping the same pulses, the pivot marked with a double rule and a
/// value equation (old bracket = new bracket) written below.
fn meter(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.32);
    let soft = solid_a(pal.ink, 0.66);

    let lanes = rng.int(3, 6) as usize; // 3..5 lanes
    let ly0 = 96.0f32;
    let ly1 = 336.0f32;
    let lane_y = |i: usize| ly0 + (ly1 - ly0) * i as f32 / (lanes - 1).max(1) as f32;

    // lane rails
    for i in 0..lanes {
        L(&mut pm, 56.0, lane_y(i), 546.0, lane_y(i), 0.8, &ghost);
    }

    let pivot = rng.uniform_f32(280.0, 330.0);
    let g1 = *rng.choose(&[2usize, 3, 4]);
    let g2 = *rng.choose(&[3usize, 4, 6]);
    let p1 = rng.uniform_f32(12.0, 17.0);
    let f2 = *rng.choose(&[0.66f32, 1.5, 2.0]);
    let p2 = p1 * f2;

    // pulses: positions + which meter they belong to
    let mut pulses: Vec<(f32, bool, bool)> = Vec::new(); // (x, after_pivot, group_start)
    let mut x = 60.0f32;
    let mut next_old_bar = 60.0f32;
    let mut next_new_bar = 60.0f32;
    let mut guard = 0;
    while x < 542.0 && guard < 400 {
        guard += 1;
        let after = x >= pivot;
        let is_bar = if after {
            if x + 0.01 >= next_new_bar {
                next_new_bar += p2 * g2 as f32;
                true
            } else {
                false
            }
        } else if x + 0.01 >= next_old_bar {
            next_old_bar += p1 * g1 as f32;
            true
        } else {
            false
        };
        pulses.push((x, after, is_bar));
        x += if after { p2 } else { p1 };
    }
    // ticks on lanes
    for &(px, after, is_bar) in pulses.iter() {
        for i in 0..lanes {
            let y = lane_y(i);
            let h = if is_bar { 5.5 } else { 3.0 };
            let w = if is_bar { 2.0 } else { 1.0 };
            let p = if after && is_bar { &acc } else { &soft };
            L(&mut pm, px, y - h, px, y + h, w, p);
        }
    }
    // barlines through all lanes
    for &(px, after, is_bar) in pulses.iter() {
        if !is_bar {
            continue;
        }
        L(&mut pm, px, ly0 - 10.0, px, ly1 + 10.0, if after { 2.0 } else { 1.4 }, if after { &acc } else { &ink });
        // beams over the group on the top lane
        L(&mut pm, px, ly0 - 16.0, px, ly0 - 12.0, 1.0, &ghost);
    }
    // ghosted old barlines continuing past the pivot (what would have been)
    let mut gx = pivot;
    let mut dash = 0usize;
    while gx < 542.0 {
        let y0 = ly0 - 10.0;
        let y1 = ly1 + 10.0;
        let seg = 7.0;
        let mut yy = y0 + dash as f32 * 0.0;
        while yy < y1 {
            L(&mut pm, gx, yy, gx, (yy + seg).min(y1), 1.0, &ghost);
            yy += seg * 2.0;
        }
        dash += 1;
        gx += p1 * g1 as f32;
    }
    // pivot: double rule through the lanes
    L(&mut pm, pivot - 3.0, ly0 - 16.0, pivot - 3.0, ly1 + 16.0, 1.6, &ink);
    L(&mut pm, pivot + 3.0, ly0 - 16.0, pivot + 3.0, ly1 + 16.0, 1.6, &ink);
    ring(&mut pm, pivot, ly0 - 26.0, 4.0, 1.4, &acc);

    // the value equation below
    let eq_y = 452.0f32;
    let eq_cx = 300.0f32;
    let bw = 9.0;
    // old value bracket (g1 ticks)
    let old_w = g1 as f32 * bw;
    let ox0 = eq_cx - 70.0 - old_w;
    L(&mut pm, ox0, eq_y - 6.0, ox0, eq_y, 1.3, &ink);
    L(&mut pm, ox0, eq_y, ox0 + old_w, eq_y, 1.3, &ink);
    L(&mut pm, ox0 + old_w, eq_y - 6.0, ox0 + old_w, eq_y, 1.3, &ink);
    for i in 0..g1 {
        let x = ox0 + bw * (i as f32 + 0.5);
        L(&mut pm, x, eq_y, x, eq_y + 14.0, 2.2, &ink);
    }
    // equals glyph
    L(&mut pm, eq_cx - 16.0, eq_y - 4.0, eq_cx - 2.0, eq_y - 4.0, 2.0, &ink);
    L(&mut pm, eq_cx - 16.0, eq_y + 4.0, eq_cx - 2.0, eq_y + 4.0, 2.0, &ink);
    // new value bracket (g2 ticks) in accent
    let nx0 = eq_cx + 14.0;
    let new_w = g2 as f32 * bw;
    L(&mut pm, nx0, eq_y - 6.0, nx0, eq_y, 1.3, &acc);
    L(&mut pm, nx0, eq_y, nx0 + new_w, eq_y, 1.3, &acc);
    L(&mut pm, nx0 + new_w, eq_y - 6.0, nx0 + new_w, eq_y, 1.3, &acc);
    for i in 0..g2 {
        let x = nx0 + bw * (i as f32 + 0.5);
        L(&mut pm, x, eq_y, x, eq_y + 14.0, 2.2, &acc);
    }
    // caption rule beneath the equation
    L(&mut pm, ox0 - 10.0, eq_y + 34.0, nx0 + new_w + 10.0, eq_y + 34.0, 0.9, &ghost);
    pm
}

// ---------------------------------------------------------------------------
// 14. CHORD TABLE — VOICING BLOCKS
// ---------------------------------------------------------------------------

/// A specimen table of chord voicings: each cell a tower of interval
/// blocks (filled and outlined alternating, heights scaled to intervals),
/// a span bracket over the tower, a root dot below, a pitch ruler at the
/// left edge, one accented voicing.
fn chord_grid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.4);
    let soft = solid_a(pal.ink, 0.62);

    let cols = rng.int(4, 6) as usize; // 4..5
    let rows = rng.int(4, 7) as usize; // 4..6
    let gx0 = 92.0f32;
    let gx1 = 552.0f32;
    let gy0 = 60.0f32;
    let gy1 = 548.0f32;
    let cw = (gx1 - gx0) / cols as f32;
    let ch = (gy1 - gy0) / rows as f32;
    let acc_cell = rng.below(cols * rows);

    // pitch ruler on the left
    L(&mut pm, gx0 - 16.0, gy0, gx0 - 16.0, gy1, 1.0, &soft);
    for r in 0..=rows {
        let y = gy0 + ch * r as f32;
        L(&mut pm, gx0 - 21.0, y, gx0 - 11.0, y, 1.0, &soft);
    }
    for r in 0..rows {
        dot(&mut pm, gx0 - 28.0, gy0 + ch * (r as f32 + 0.5), 1.4, &ghost);
    }

    for r in 0..rows {
        for c in 0..cols {
            let cell = r * cols + c;
            let cx = gx0 + cw * (c as f32 + 0.5);
            let cy = gy0 + ch * (r as f32 + 0.5);
            let is_acc = cell == acc_cell;
            let is_ghost = !is_acc && rng.bernoulli(0.25);
            let main = if is_acc { &acc } else if is_ghost { &ghost } else { &ink };
            // tower of interval blocks
            let n_b = rng.int(3, 6) as usize; // 3..5 blocks
            let bw = rng.uniform_f32(24.0, 38.0);
            let mut y = cy + ch * 0.20;
            let mut top_y = y;
            for b in 0..n_b {
                let interval = *rng.choose(&[2.0f32, 3.0, 4.0, 5.0, 7.0]);
                let bh = interval * rng.uniform_f32(1.5, 2.1);
                let yy = y - bh;
                top_y = yy;
                if b % 2 == 0 {
                    fill_rect(&mut pm, s2(cx - bw * 0.5), s2(yy), s2(bw), s2(bh - 2.4), &solid_a(if is_acc { pal.accent } else { pal.ink }, if is_ghost { 0.35 } else { 0.88 }));
                } else {
                    stroke_rect(&mut pm, s2(cx - bw * 0.5), s2(yy), s2(bw), s2(bh - 2.4), s2(1.4), main);
                }
                y = yy - 3.0;
            }
            // span bracket over the tower
            let by = top_y - 9.0;
            let span = bw * 0.72;
            L(&mut pm, cx - span, by - 4.0, cx - span, by, 1.2, main);
            L(&mut pm, cx - span, by, cx + span, by, 1.2, main);
            L(&mut pm, cx + span, by - 4.0, cx + span, by, 1.2, main);
            // root dot below the tower
            dot(&mut pm, cx, cy + ch * 0.28, if is_acc { 2.8 } else { 2.0 }, main);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 15. GLISSANDO LINES — SLIDE STRANDS
// ---------------------------------------------------------------------------

/// Gliss slides converging to a cluster: noteheads along the left rail
/// launch long bowed strands (two carrying vibrato squiggles) that all
/// converge into a tight cluster chord with a bold cluster bracket and a
/// fermata above it.
fn glissando(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.3);

    let n = rng.int(13, 20) as usize;
    let x0 = 84.0;
    let x1 = 516.0;
    let cy = rng.uniform_f32(270.0, 330.0);
    let cspread = rng.uniform_f32(40.0, 58.0);

    // ghost octave rails
    for k in -3i32..=3 {
        let y = cy + k as f32 * 74.0;
        if y > 50.0 && y < 550.0 {
            L(&mut pm, 66.0, y, 540.0, y, 0.8, &ghost);
        }
    }

    // left rail
    let mut starts: Vec<f32> = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / (n - 1).max(1) as f32;
        let y = 82.0 + 436.0 * t + rng.uniform_f32(-6.0, 6.0);
        starts.push(y);
    }
    let rail_top = *starts.first().unwrap_or(&90.0);
    let rail_bot = *starts.last().unwrap_or(&510.0);
    L(&mut pm, x0 - 12.0, rail_top, x0 - 12.0, rail_bot, 2.2, &ink);

    // the strands
    let vibrato_lines = rng.sample_indices(n, 2);
    for (i, &sy) in starts.iter().enumerate() {
        let t = i as f32 / (n - 1).max(1) as f32;
        let ey = cy + cspread * (t - 0.5) + rng.uniform_f32(-3.0, 3.0);
        // bow away from the convergence centre
        let dir = if sy < cy { -1.0 } else { 1.0 };
        let amp = rng.uniform_f32(14.0, 44.0) * dir;
        let wob = if vibrato_lines.contains(&i) { 3.2 } else { 0.0 };
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for j in 0..=28 {
            let tt = j as f32 / 28.0;
            let x = x0 + (x1 - x0) * tt;
            let mut y = sy + (ey - sy) * tt + amp * (std::f32::consts::PI * tt).sin();
            if wob > 0.0 {
                y += wob * (tt * std::f32::consts::TAU * 3.5).sin();
            }
            pts.push((x, y));
        }
        let weight = 1.5 + (1.0 - t) * 1.6;
        let c = lerp(pal.ink, pal.muted, rng.uniform_f32(0.0, 0.5) as f64);
        polyline(&mut pm, &P(&pts), s2(weight), &solid(c));
        // start notehead
        if rng.bernoulli(0.4) {
            note_h(&mut pm, x0, sy, 2.8, 1.2, &ink);
        } else {
            note_f(&mut pm, x0, sy, 2.8, &ink);
        }
        // chevron arrowhead where strands meet the cluster
        if i % 3 == 0 {
            let (ax, ay) = pts[25];
            L(&mut pm, ax, ay, ax + 7.0, ay - 4.0, 1.4, &ink);
            L(&mut pm, ax, ay, ax + 7.0, ay + 4.0, 1.4, &ink);
        }
    }

    // the cluster chord: packed noteheads on the half-gap lattice
    let n_c = rng.int(6, 10) as usize;
    let mut cys: Vec<f32> = Vec::with_capacity(n_c);
    for i in 0..n_c {
        cys.push(cy + cspread * (i as f32 / (n_c - 1).max(1) as f32 - 0.5));
    }
    for (i, &yy) in cys.iter().enumerate() {
        let xx = x1 + 8.0 + if i % 2 == 0 { 0.0 } else { 5.5 };
        if i == 0 || i == n_c - 1 {
            note_h(&mut pm, xx, yy, 3.1, 1.3, &ink);
        } else {
            note_f(&mut pm, xx, yy, 3.1, &ink);
        }
    }
    // bold cluster bracket at the right of the chord
    let btop = cys.first().copied().unwrap_or(cy - 20.0) - 8.0;
    let bbot = cys.last().copied().unwrap_or(cy + 20.0) + 8.0;
    L(&mut pm, 540.0, btop, 540.0, bbot, 4.2, &acc);
    L(&mut pm, 540.0, btop, 545.0, btop, 1.6, &acc);
    L(&mut pm, 540.0, bbot, 545.0, bbot, 1.6, &acc);
    // fermata above the cluster
    fermata(&mut pm, x1 + 10.0, btop - 22.0, 10.0, 1.7, &acc);
    pm
}

// ---------------------------------------------------------------------------
// 16. PERCUSSION GRID — STICKINGS
// ---------------------------------------------------------------------------

/// A drum chart: two five-line staves with x-noteheads (cymbals) and dots
/// (drums) beamed in groups, accent wedges on strong strokes, barlines,
/// and a geometric R/L sticking row beneath.
fn percussion(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let staff_p = solid_a(pal.ink, 0.55);

    let gx0 = 88.0f32;
    let gx1 = 548.0f32;
    let cols = rng.int(12, 19) as usize;
    let colw = (gx1 - gx0) / cols.max(1) as f32;
    let gap = 5.4f32;
    let staff_cys = [rng.uniform_f32(140.0, 170.0), rng.uniform_f32(320.0, 350.0)];

    for (si, &scy) in staff_cys.iter().enumerate() {
        // staff lines
        for i in -2i32..=2 {
            let y = scy + gap * i as f32;
            L(&mut pm, gx0, y, gx1, y, 1.15, &staff_p);
        }
        // pulse ruler along the outer edge of each staff
        let rail_y = if si == 0 { scy - gap * 2.0 - 10.0 } else { scy + gap * 2.0 + 10.0 };
        L(&mut pm, gx0, rail_y, gx1, rail_y, 1.1, &staff_p);
        for c in 0..cols {
            let x = gx0 + colw * (c as f32 + 0.5);
            L(&mut pm, x, rail_y - (if c % 4 == 0 { 4.0 } else { 2.0 }), x, rail_y, if c % 4 == 0 { 1.6 } else { 0.9 }, &staff_p);
        }
        // hits on this staff
        let mut col = 0usize;
        while col < cols {
            let run = rng.int(3, 6) as usize;
            let hits = rng.int(2, 6) as usize;
            let xs: Vec<usize> = {
                let idxs: Vec<usize> = (col..(col + run).min(cols)).collect();
                if idxs.len() > hits {
                    // keep a spread subset
                    let keep = rng.sample_indices(idxs.len(), hits);
                    let mut picked: Vec<usize> = keep.iter().map(|&k| idxs[k]).collect();
                    picked.sort();
                    picked
                } else {
                    idxs
                }
            };
            if xs.is_empty() {
                col += run;
                continue;
            }
            let mut beam_pts: Vec<(f32, f32)> = Vec::new();
            for &hc in xs.iter() {
                let x = gx0 + colw * (hc as f32 + 0.5);
                let step = rng.int(-2, 3) as f32; // line or space
                let y = scy + gap * 2.0 - step * (gap * 0.5);
                let strong = rng.bernoulli(0.16);
                if si == 0 {
                    // cymbal voice: x-noteheads and open rings
                    if rng.bernoulli(0.72) {
                        L(&mut pm, x - 4.4, y - 4.4, x + 4.4, y + 4.4, 2.8, &ink);
                        L(&mut pm, x - 4.4, y + 4.4, x + 4.4, y - 4.4, 2.8, &ink);
                    } else {
                        ring(&mut pm, x, y, 3.8, 1.8, &ink);
                    }
                } else if strong {
                    // drum accent: bold wedge (> articulation)
                    L(&mut pm, x - 5.2, y - 4.2, x + 5.2, y, 3.0, &acc);
                    L(&mut pm, x - 5.2, y + 4.2, x + 5.2, y, 3.0, &acc);
                    dot(&mut pm, x, y - 9.0, 1.8, &acc);
                } else {
                    note_f(&mut pm, x, y, 3.6, &ink);
                }
                // stem up to the beam
                let stem_top = y - 19.0;
                L(&mut pm, x + 3.3, y, x + 3.3, stem_top, 1.5, &ink);
                beam_pts.push((x + 3.3, stem_top));
            }
            if beam_pts.len() >= 2 {
                polyline(&mut pm, &P(&beam_pts), s2(4.2), &ink);
            }
            col += run;
        }
    }
    // barlines spanning both staves
    let top_y = staff_cys[0] - gap * 2.0 - 14.0;
    let bot_y = staff_cys[1] + gap * 2.0 + 14.0;
    let mut c = 4usize;
    while c < cols {
        let x = gx0 + colw * c as f32;
        L(&mut pm, x, top_y, x, bot_y, 1.7, &ink);
        c += 4;
    }
    L(&mut pm, gx1, top_y, gx1, bot_y, 1.3, &ink);
    L(&mut pm, gx1 - 5.0, top_y, gx1 - 5.0, bot_y, 3.6, &ink);

    // sticking row: geometric R / L letters
    let sy = 456.0f32;
    L(&mut pm, gx0, sy + 24.0, gx1, sy + 24.0, 1.2, &staff_p);
    let mut is_r = rng.bernoulli(0.5);
    let mut c = 0usize;
    while c < cols {
        let x = gx0 + colw * (c as f32 + 0.5);
        let bold = rng.bernoulli(0.25);
        let paint = if bold { &acc } else { &ink };
        let h = 16.0;
        let w = 10.5;
        let lw = 2.0;
        if is_r {
            // R: stem, bowl, leg
            L(&mut pm, x, sy, x, sy + h, lw, paint);
            L(&mut pm, x, sy, x + w * 0.62, sy, lw, paint);
            L(&mut pm, x + w * 0.62, sy, x + w * 0.62, sy + h * 0.5, lw, paint);
            L(&mut pm, x + w * 0.62, sy + h * 0.5, x, sy + h * 0.5, lw, paint);
            L(&mut pm, x + w * 0.3, sy + h * 0.5, x + w * 0.85, sy + h, lw, paint);
        } else {
            // L: stem + foot
            L(&mut pm, x, sy, x, sy + h, lw, paint);
            L(&mut pm, x, sy + h, x + w, sy + h, lw, paint);
        }
        // accent tick above bold letters
        if bold {
            dot(&mut pm, x + w * 0.5, sy - 6.0, 2.0, &acc);
        }
        is_r = !is_r;
        c += 1;
    }
    // ghost note count strip at the very bottom
    let ny = 514.0f32;
    L(&mut pm, gx0, ny, gx1, ny, 1.0, &staff_p);
    for c in 0..cols {
        let x = gx0 + colw * (c as f32 + 0.5);
        L(&mut pm, x, ny, x, ny + (if c % 4 == 0 { 8.0 } else { 4.0 }), if c % 4 == 0 { 1.7 } else { 1.0 }, &staff_p);
    }
    pm
}

// ---------------------------------------------------------------------------
// 17. TABLATURE — FRETTED PATHS
// ---------------------------------------------------------------------------

/// A tablature plate: six string lines with faint fret rails, an open-string
/// drone running the full width under a melodic finger path that slides
/// between strings, vibrato squiggles on sustained notes, one accented
/// bend arrow, and fret-number dot tallies under the last string.
fn tab(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.45);
    let string_p = solid_a(pal.ink, 0.78);
    let drone_p = solid_a(pal.ink, 0.55);

    let n_s = rng.int(5, 7) as usize; // 5..6 strings
    let y0 = 92.0f32;
    let y1 = 452.0f32;
    let sy = |i: usize| y0 + (y1 - y0) * i as f32 / (n_s - 1).max(1) as f32;
    let gx0 = 74.0f32;
    let gx1 = 546.0f32;

    // strings
    for i in 0..n_s {
        L(&mut pm, gx0, sy(i), gx1, sy(i), 2.4, &string_p);
        // tuning dots at the left edge
        dot(&mut pm, gx0 - 14.0, sy(i), 2.6, &ink);
        ring(&mut pm, gx0 - 27.0, sy(i), 2.0, 1.1, &ghost);
    }
    // fret rails
    let n_f = rng.int(13, 19) as usize;
    let fw = (gx1 - gx0 - 20.0) / n_f as f32;
    let fret_soft = solid_a(pal.muted, 0.3);
    for f in 0..=n_f {
        let x = gx0 + 10.0 + fw * f as f32;
        let strong = f % 4 == 0;
        L(&mut pm, x, y0 - 14.0, x, y1 + 14.0, if strong { 1.4 } else { 0.9 }, if strong { &ghost } else { &fret_soft });
    }
    // top rail (the nut)
    L(&mut pm, gx0 + 10.0, y0 - 14.0, gx0 + 10.0, y1 + 14.0, 4.0, &ink);

    // open-string drone on the lowest string: full width, hollow heads
    let dy = sy(n_s - 1);
    L(&mut pm, gx0 + 12.0, dy, gx1 - 8.0, dy, 3.6, &drone_p);
    let mut dx = gx0 + 34.0;
    while dx < gx1 - 14.0 {
        note_h(&mut pm, dx, dy, 3.4, 1.5, &drone_p);
        dot(&mut pm, dx, dy - 9.0, 1.3, &ghost);
        dx += fw * 2.5;
    }

    // melodic finger paths: one bold, one ghost echo above
    let n_paths = rng.int(1, 3) as usize; // 1..2 echo paths
    let bend_col = rng.int(3, 10) as usize;
    for path_i in 0..=n_paths {
        let is_main = path_i == 0;
        let paint = if is_main { &ink } else { &ghost };
        let path_w = if is_main { 3.8 } else { 2.6 };
        let mut col = rng.int(1, 3) as usize;
        let mut string = rng.below((n_s - 1).max(1));
        let mut guard = 0;
        while col < n_f - 1 && guard < 40 {
            guard += 1;
            let len = rng.int(1, 4).min((n_f as i64) - 1 - col as i64).max(1) as usize;
            let x_start = gx0 + 10.0 + fw * col as f32;
            let x_end = x_start + fw * len as f32;
            let y = sy(string);
            L(&mut pm, x_start, y, x_end, y, path_w, paint);
            // finger dot at the run start
            if is_main {
                if rng.bernoulli(0.35) {
                    note_h(&mut pm, x_start, y, 2.9, 1.3, &ink);
                } else {
                    note_f(&mut pm, x_start, y, 2.9, &ink);
                }
            } else {
                dot(&mut pm, x_start, y, 1.8, paint);
            }
            // vibrato squiggle above sustained runs
            if len >= 2 && rng.bernoulli(0.65) {
                let mx = (x_start + x_end) * 0.5;
                let my = y - 8.0;
                let mut vp: Vec<(f32, f32)> = Vec::new();
                for j in 0..=16 {
                    let t = j as f32 / 16.0;
                    vp.push((mx - 13.0 + 26.0 * t, my + (t * std::f32::consts::TAU * 2.0).sin() * 2.6));
                }
                polyline(&mut pm, &P(&vp), s2(1.2), paint);
            }
            // the accented bend arrow (main path only)
            if is_main && col == bend_col {
                L(&mut pm, x_end, y - 2.0, x_end, y - 28.0, 2.6, &acc);
                L(&mut pm, x_end - 5.0, y - 21.0, x_end, y - 29.0, 2.6, &acc);
                L(&mut pm, x_end + 5.0, y - 21.0, x_end, y - 29.0, 2.6, &acc);
                note_f(&mut pm, x_start, y, 3.6, &acc);
            }
            // slide to the next run
            let next_string = (string as i64 + rng.int(-2, 3)).clamp(0, n_s as i64 - 2).max(0) as usize;
            let ny = sy(next_string);
            if col + len < n_f - 1 {
                let slide_end_x = x_end + fw * 0.5;
                stroke_quad_curve(&mut pm, s2(x_end), s2(y), s2(slide_end_x), s2(ny), 0.3, s2(2.0), paint);
                dot(&mut pm, slide_end_x, ny, 1.6, paint);
            }
            string = next_string;
            col += len + 1;
        }
    }

    // fret-number dot tallies under the lowest string
    let ty = sy(n_s - 1) + 30.0;
    L(&mut pm, gx0, ty, gx1, ty, 1.4, &ghost);
    for f in 0..n_f {
        let x = gx0 + 10.0 + fw * (f as f32 + 0.5);
        let k = (f % 4) + 1;
        for i in 0..k {
            dot(&mut pm, x, ty + 7.0 + 7.5 * i as f32, 2.0, &ink);
        }
    }
    // caption rule beneath the tallies
    L(&mut pm, gx0, ty + 44.0, gx1, ty + 44.0, 1.0, &ghost);
    pm
}

// ---------------------------------------------------------------------------
// 18. PIANO ROLL — NOTE BLOCKS
// ---------------------------------------------------------------------------

/// A piano roll: pitch rows as a faint grid, horizontal note blocks with
/// velocity-translucent fills and ghost outlines, a keyboard strip at the
/// left margin, barlines, a velocity histogram strip along the bottom,
/// and one accented note.
fn roll(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.35);

    let rows = rng.int(24, 33) as usize;
    let gy0 = 64.0f32;
    let gy1 = 500.0f32;
    let rh = (gy1 - gy0) / rows as f32;
    let gx0 = 104.0f32;
    let gx1 = 548.0f32;

    // pitch grid: row hairlines every 2 rows, barlines
    for r in (0..=rows).step_by(2) {
        let y = gy0 + rh * r as f32;
        L(&mut pm, gx0, y, gx1, y, 0.7, &ghost);
    }
    let bars = rng.int(5, 9) as usize;
    for b in 0..=bars {
        let x = gx0 + (gx1 - gx0) * b as f32 / bars as f32;
        L(&mut pm, x, gy0 - 6.0, x, gy1 + 6.0, if b % 2 == 0 { 1.3 } else { 0.8 }, &solid_a(pal.ink, if b % 2 == 0 { 0.5 } else { 0.25 }));
    }

    // keyboard strip at the left
    let kw = 34.0;
    let keys = 8usize;
    let kh = (gy1 - gy0) / keys as f32;
    for k in 0..keys {
        let y = gy0 + kh * k as f32;
        stroke_rect(&mut pm, s2(gx0 - 14.0 - kw), s2(y), s2(kw), s2(kh), s2(1.0), &solid_a(pal.ink, 0.55));
        if k % 2 == 0 && k < keys - 1 {
            fill_rect(&mut pm, s2(gx0 - 14.0 - kw * 0.62), s2(y + kh * 0.22), s2(kw * 0.5), s2(kh * 0.56), &solid_a(pal.ink, 0.8));
        }
    }

    // note blocks
    let n_notes = rng.int(60, 100) as usize;
    let acc_note = rng.below(n_notes);
    let mut vel_marks: Vec<(f32, f32)> = Vec::new();
    for i in 0..n_notes {
        // pitch weighted toward the centre rows
        let r = ((rng.f64() + rng.f64()) * 0.5 * rows as f64) as usize;
        let r = r.clamp(0, rows - 1);
        let y = gy0 + rh * r as f32;
        let x0 = gx0 + rng.uniform_f32(4.0, gx1 - gx0 - 46.0);
        let w = rng.uniform_f32(14.0, 58.0).min(gx1 - 4.0 - x0);
        let vel = rng.uniform_f32(0.35, 0.95);
        let is_acc = i == acc_note;
        let c = if is_acc { pal.accent } else { lerp(pal.ink, pal.muted, ((1.0 - vel) * 0.8) as f64) };
        if is_acc {
            fill_rounded_rect(&mut pm, s2(x0), s2(y + 1.2), s2(w), s2(rh - 2.4).max(s2(1.4)), s2(2.0), &acc);
        } else if rng.bernoulli(0.2) {
            stroke_rect(&mut pm, s2(x0), s2(y + 1.2), s2(w), s2(rh - 2.4).max(s2(1.4)), s2(1.0), &solid_a(c, 0.7));
        } else {
            fill_rounded_rect(&mut pm, s2(x0), s2(y + 1.2), s2(w), s2(rh - 2.4).max(s2(1.4)), s2(1.4), &solid_a(c, vel * 0.85));
        }
        if i % 3 == 0 {
            vel_marks.push((x0 + w * 0.5, vel));
        }
    }

    // velocity strip along the bottom
    let vy = 536.0f32;
    L(&mut pm, gx0, vy, gx1, vy, 1.2, &solid_a(pal.ink, 0.6));
    for &(x, v) in vel_marks.iter() {
        let h = 6.0 + 22.0 * v;
        L(&mut pm, x, vy, x, vy - h, 1.8, &solid_a(pal.ink, 0.5));
        dot(&mut pm, x, vy - h, 1.3, &solid_a(pal.ink, 0.55));
    }
    // keyboard octave dots
    for k in 0..keys {
        dot(&mut pm, gx0 - 22.0, gy0 + kh * (k as f32 + 0.5), 1.6, &ghost);
    }
    pm
}

// ---------------------------------------------------------------------------
// 19. CONDUCTOR PATTERN — BEAT FIGURES
// ---------------------------------------------------------------------------

/// Conducting diagrams overlaid at plate centre: the 4-, 3- and 6-beat
/// loops traced as bold/muted/accent polylines with beat points dotted
/// (strong filled, weak hollow), direction chevrons, guide rings, and
/// beat tally captions beneath each figure.
fn conductor(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.35);

    let cx = rng.uniform_f32(280.0, 320.0);
    let cy = rng.uniform_f32(270.0, 310.0);
    let scale = rng.uniform_f32(150.0, 185.0);

    // the three meter loops (unit coordinates)
    let p4: Vec<(f32, f32)> = vec![(0.0, -1.0), (-1.0, 0.05), (1.0, 0.3), (0.0, 1.0)];
    let p3: Vec<(f32, f32)> = vec![(0.0, -1.0), (0.95, 0.35), (-0.75, 0.7)];
    let p6: Vec<(f32, f32)> = vec![(0.0, -1.0), (-0.85, -0.25), (0.15, 0.1), (0.9, 0.4), (-0.45, 0.45), (-0.05, 1.0)];

    // guide rings
    for k in 1..=3 {
        ring(&mut pm, cx, cy, scale * 0.55 * k as f32, 0.8, &ghost);
    }

    let draw_loop = |pm: &mut Pixmap, pts: &[(f32, f32)], jx: f32, jy: f32, w: f32, echo: bool, paint: &tiny_skia::Paint, ghost_p: &tiny_skia::Paint| {
        let world: Vec<(f32, f32)> = pts
            .iter()
            .map(|&(x, y)| (cx + x * scale + jx, cy + y * scale * 0.82 + jy))
            .collect();
        // smooth-ish loop through the beat points (quad arcs between them)
        let n = world.len();
        let mut path: Vec<(f32, f32)> = Vec::new();
        for i in 0..n {
            let a = world[i];
            let b = world[(i + 1) % n];
            let m = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
            // arc from a to b bulging outward from the centre
            let dx = m.0 - cx;
            let dy = m.1 - cy;
            let len = (dx * dx + dy * dy).sqrt().max(1e-6);
            let bulge = 0.22;
            // control point pushed outward
            let cpx = m.0 + dx / len * bulge * len;
            let cpy = m.1 + dy / len * bulge * len;
            for j in 0..=10 {
                let t = j as f32 / 10.0;
                let mt = 1.0 - t;
                let px = mt * mt * a.0 + 2.0 * mt * t * cpx + t * t * b.0;
                let py = mt * mt * a.1 + 2.0 * mt * t * cpy + t * t * b.1;
                path.push((px, py));
            }
        }
        polyline(pm, &P(&path), s2(w), paint);
        if echo {
            let e: Vec<(f32, f32)> = path.iter().map(|&(x, y)| (cx + (x - cx) * 0.86, cy + (y - cy) * 0.86)).collect();
            polyline(pm, &P(&e), s2(0.9), ghost_p);
        }
        world
    };

    let loops: Vec<(Vec<(f32, f32)>, f32, bool)> = vec![
        (p4, 3.2, true),
        (p3, 2.4, true),
        (p6, 1.8, false),
    ];
    let mut captions: Vec<(f32, usize)> = Vec::new();
    for (li, (pts, w, _e)) in loops.iter().enumerate() {
        let jx = rng.uniform_f32(-14.0, 14.0);
        let jy = rng.uniform_f32(-10.0, 10.0);
        let paint = match li {
            0 => &ink,
            1 => &solid_a(pal.muted, 0.85),
            _ => &acc,
        };
        let world = draw_loop(&mut pm, pts, jx, jy, *w, li != 2, paint, &ghost);
        // beat points: strong (first) filled, weak hollow; outward tick
        for (i, &(x, y)) in world.iter().enumerate() {
            let strong = i == 0;
            let dx = x - cx;
            let dy = y - cy;
            let len = (dx * dx + dy * dy).sqrt().max(1e-6);
            let ux = dx / len;
            let uy = dy / len;
            L(&mut pm, x, y, x + ux * 9.0, y + uy * 9.0, 1.5, paint);
            if strong {
                note_f(&mut pm, x, y, 3.4, paint);
            } else {
                note_h(&mut pm, x, y, 3.0, 1.3, paint);
            }
            // direction chevron at the path leaving this beat
            let nb = world[(i + 1) % world.len()];
            let mx = (x + nb.0) * 0.5;
            let my = (y + nb.1) * 0.5;
            let ddx = nb.0 - x;
            let ddy = nb.1 - y;
            let dl = (ddx * ddx + ddy * ddy).sqrt().max(1e-6);
            let vx = ddx / dl;
            let vy = ddy / dl;
            L(&mut pm, mx - vx * 5.0 - vy * 3.0, my - vy * 5.0 + vx * 3.0, mx, my, 1.3, paint);
            L(&mut pm, mx - vx * 5.0 + vy * 3.0, my - vy * 5.0 - vx * 3.0, mx, my, 1.3, paint);
        }
        captions.push((jx, pts.len()));
    }

    // beat tally captions beneath: one row per figure
    let cap_y0 = 508.0f32;
    for (li, &(jx, n)) in captions.iter().enumerate() {
        let y = cap_y0 + li as f32 * 22.0;
        let x0 = 200.0 + jx;
        L(&mut pm, x0, y - 7.0, x0, y, 1.1, &ghost);
        L(&mut pm, x0, y, x0 + n as f32 * 16.0 + 8.0, y, 1.1, &ghost);
        L(&mut pm, x0 + n as f32 * 16.0 + 8.0, y - 7.0, x0 + n as f32 * 16.0 + 8.0, y, 1.1, &ghost);
        for b in 0..n {
            let x = x0 + 8.0 + 16.0 * b as f32;
            if b == 0 {
                dot(&mut pm, x, y - 8.0, 2.2, &ink);
            } else {
                ring(&mut pm, x, y - 8.0, 2.2, 1.1, &ink);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 20. ORGAN REGISTERS — STOP KNOBS
// ---------------------------------------------------------------------------

/// An organ console diagram: two rows of stop knobs (ring, stem, pointer
/// tick), each knob trailing a rank of pipes down to the windline —
/// pipes as capped vertical strokes with log-spaced heights — one knob
/// drawn pulled out in accent.
fn registr(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.45);

    let rows = rng.int(2, 3) as usize;
    let knobs_per_row = rng.int(7, 11) as usize; // 7..10
    let kx0 = 96.0f32;
    let kx1 = 544.0f32;
    let row_y: Vec<f32> = (0..rows)
        .map(|r| 118.0 + r as f32 * (rng.uniform_f32(96.0, 130.0)))
        .collect();
    let wind_y = 528.0f32;
    let total = rows * knobs_per_row;
    let acc_knob = rng.below(total);

    // windline + top rail
    L(&mut pm, 72.0, wind_y, 552.0, wind_y, 2.6, &ink);
    L(&mut pm, 72.0, row_y[0] - 44.0, 552.0, row_y[0] - 44.0, 1.2, &ghost);

    let mut ki = 0usize;
    for (_, &ry) in row_y.iter().enumerate() {
        let step = (kx1 - kx0) / knobs_per_row.max(1) as f32;
        for k in 0..knobs_per_row {
            let cx = kx0 + step * (k as f32 + 0.5);
            let is_acc = ki == acc_knob;
            let pull = if is_acc { 7.0 } else { 0.0 };
            let paint = if is_acc { &acc } else { &ink };
            let kr = rng.uniform_f32(11.0, 17.0);
            // stem to the left + jambe line
            L(&mut pm, cx - step * 0.28, ry, cx - kr - 4.0 - pull, ry, 3.0, paint);
            // knob ring + face
            ring(&mut pm, cx - pull, ry, kr, 2.6, paint);
            if is_acc {
                ring(&mut pm, cx - pull, ry, kr * 0.5, 1.8, paint);
                dot(&mut pm, cx - pull, ry, 2.6, paint);
            } else if rng.bernoulli(0.5) {
                dot(&mut pm, cx - pull, ry, 2.0, paint);
            }
            // pointer tick at a random angle
            let a = rng.uniform_f32(0.0, TAU);
            let px = cx - pull + a.cos() * (kr - 1.0);
            let py = ry + a.sin() * (kr - 1.0);
            L(&mut pm, px, py, px + a.cos() * 6.0, py + a.sin() * 6.0, 1.8, paint);

            // pipe rank below the knob, log-spaced heights
            let n_p = rng.int(3, 6) as usize;
            let pipe_w = if is_acc { 2.6 } else { 1.8 };
            let soft_pipe = solid_a(pal.ink, 0.78);
            let pipe_paint: &tiny_skia::Paint = if is_acc { paint } else { &soft_pipe };
            let px0 = cx - pull - (n_p as f32 - 1.0) * 5.5;
            for pi in 0..n_p {
                let pxx = px0 + pi as f32 * 11.0;
                let h = 34.0 + 90.0 * (1.0 + pi as f32).ln() * rng.uniform_f32(0.7, 1.0);
                let top = wind_y - h - rng.uniform_f32(0.0, 14.0);
                L(&mut pm, pxx, top, pxx, wind_y, pipe_w, pipe_paint);
                // pipe cap + mouth tick
                L(&mut pm, pxx - 3.0, top, pxx + 3.0, top, pipe_w, paint);
                L(&mut pm, pxx - 2.5, top + h * 0.22, pxx + 2.5, top + h * 0.22, 1.1, &ghost);
                if is_acc && pi == n_p / 2 {
                    dot(&mut pm, pxx, top - 6.0, 2.4, paint);
                }
            }
            ki += 1;
        }
        // row rail
        L(&mut pm, 72.0, ry + 34.0, 552.0, ry + 34.0, 1.0, &ghost);
    }
    // name tallies along the windline
    for k in 0..total.min(24) {
        let x = 76.0 + (552.0 - 76.0) * k as f32 / 24.0;
        dot(&mut pm, x, wind_y + 12.0, if k % 4 == 0 { 2.2 } else { 1.4 }, &ghost);
    }
    pm
}

// ---------------------------------------------------------------------------
// 21. HARMONIC SERIES — NODE DOTS
// ---------------------------------------------------------------------------

/// Stacked vibrating-string modes: log-spaced string rows each carrying its
/// mode's antinodes as a shallow arc, bold node dots at the divisions,
/// antinode ticks, ghost division rails, anchor pins, partial brackets on
/// the right, the fundamental accented.
fn string_harm(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.35);
    let soft = solid_a(pal.ink, 0.6);

    let kn = rng.int(5, 8) as usize; // 5..7 mode rows
    let x0 = 100.0f32;
    let x1 = 500.0f32;
    let y_bot = 520.0f32;
    let y_top = 96.0f32;
    let mode_y = |k: usize| y_bot - (y_bot - y_top) * (1.0 + k as f32).ln() / (1.0 + kn as f32).ln();

    // ghost division rails (harmonic division ladder)
    for d in 2..=8usize {
        let x = x0 + (x1 - x0) / d as f32;
        L(&mut pm, x, y_top - 14.0, x, y_bot + 12.0, 0.8, &ghost);
        dot(&mut pm, x, y_bot + 16.0, 1.2, &ghost);
    }

    for k in (0..kn).rev() {
        let mode = k + 1;
        let yk = mode_y(k);
        let is_fund = mode == 1;
        let c = if is_fund { pal.accent } else { lerp(pal.ink, pal.muted, ((mode as f32 / kn as f32) * 0.4) as f64) };
        let amp = if is_fund { 0.0 } else { 30.0 / (mode as f32).powf(0.4) * rng.uniform_f32(0.85, 1.15) };
        // the vibrating string polyline
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(120);
        let n = 110;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            pts.push((x0 + (x1 - x0) * t, yk - amp * (std::f32::consts::PI * mode as f32 * t).sin()));
        }
        polyline(&mut pm, &P(&pts), s2(if is_fund { 4.2 } else { 1.4 + 2.4 / mode as f32 }), &solid(c));
        // soft echo beneath each mode
        if !is_fund {
            let echo: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (x, y + 3.2)).collect();
            polyline(&mut pm, &P(&echo), s2(0.9), &ghost);
        }
        // node dots at the division points
        for i in 0..mode {
            let t = i as f32 / mode as f32;
            let x = x0 + (x1 - x0) * t;
            dot(&mut pm, x, yk, if is_fund { 3.6 } else { 2.8 }, &solid(c));
        }
        // antinode ticks at the peaks
        for i in 0..mode {
            let t = (i as f32 + 0.5) / mode as f32;
            let x = x0 + (x1 - x0) * t;
            let y = yk - amp;
            L(&mut pm, x, y - 1.0, x, y - 6.0, 1.2, if is_fund { &acc } else { &soft });
        }
        // anchors + tuning pins
        dot(&mut pm, x0 - 10.0, yk, 3.2, &ink);
        fill_rect(&mut pm, s2(x0 - 22.0), s2(yk - 3.5), s2(7.0), s2(7.0), &soft);
        dot(&mut pm, x1 + 10.0, yk, 3.2, &ink);
    }

    // partial brackets on the right (octave pairs of modes)
    let pairs = [(1usize, 2usize), (2, 4), (3, 6)];
    for (a, b) in pairs.iter() {
        if *a < kn && *b < kn {
            let ya = mode_y(*a - 1);
            let yb = mode_y(*b - 1);
            L(&mut pm, 524.0, ya, 524.0, yb, 1.3, &ghost);
            L(&mut pm, 524.0, ya, 520.0, ya, 1.3, &ghost);
            L(&mut pm, 524.0, yb, 520.0, yb, 1.3, &ghost);
            dot(&mut pm, 524.0, (ya + yb) * 0.5, 1.4, &ink);
            // ratio tally dots
            for i in 0..*b {
                dot(&mut pm, 534.0, ya + (yb - ya) * i as f32 / (b - 1).max(1) as f32, 1.2, &ghost);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 22. RETUNING TABLE — STRING DELTAS
// ---------------------------------------------------------------------------

/// A scordatura table: each course is a pair of lines — the ghosted true
/// pitch and the retuned string drifting away from it — with tuning-beat
/// ticks between, cents tallies at the drift, a bridge rail on the right,
/// and the most-deviant course accented.
fn scordatura(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.4);
    let soft = solid_a(pal.ink, 0.7);

    let n = rng.int(4, 7) as usize; // 4..6 courses
    let y0 = 108.0f32;
    let y1 = 500.0f32;
    let y_at = |i: usize| y0 + (y1 - y0) * i as f32 / (n - 1).max(1) as f32;
    let xs = 96.0f32;
    let xr = 548.0f32;

    // generate deltas: pick the most deviant course
    let deltas: Vec<f32> = (0..n).map(|_| rng.uniform_f32(-34.0, 34.0)).collect();
    let acc_i = deltas
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.abs().partial_cmp(&b.abs()).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
        .unwrap_or(0);

    for i in 0..n {
        let y = y_at(i);
        let is_acc = i == acc_i;
        let delta = if is_acc { deltas[i] * 1.4f32.clamp(1.0, 1.6) } else { deltas[i] };
        let paint = if is_acc { &acc } else { &ink };
        // true pitch: ghost hairline straight across
        L(&mut pm, xs, y, xr, y, 1.2, &ghost);
        // retuned line: drifts from the true pitch
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for j in 0..=40 {
            let t = j as f32 / 40.0;
            pts.push((xs + (xr - xs) * t, y + delta * (t * t)));
        }
        polyline(&mut pm, &P(&pts), s2(if is_acc { 3.0 } else { 1.9 }), paint);
        // tuning-beat ticks between the two lines
        let mut bx = xs + (xr - xs) * 0.28;
        while bx < xr - 24.0 {
            let t = (bx - xs) / (xr - xs);
            let ry = y + delta * t * t;
            let gap = (ry - y).abs();
            if gap > 5.0 {
                L(&mut pm, bx, y, bx, ry, 1.4, &solid_a(pal.ink, 0.55));
            }
            bx += 26.0;
        }
        // anchor pin at the left
        fill_rect(&mut pm, s2(xs - 26.0), s2(y - 4.0), s2(9.0), s2(8.0), paint);
        dot(&mut pm, xs - 10.0, y, 2.6, paint);
        // arrowhead at the retuned end
        let ey = y + delta;
        let dir = if delta >= 0.0 { -1.0 } else { 1.0 };
        L(&mut pm, xr - 9.0, ey - dir * 3.0 + delta * 0.02, xr, ey, 2.0, paint);
        L(&mut pm, xr - 9.0, ey + dir * 3.0, xr, ey, 2.0, paint);
        // cents tally ticks beside the drift
        let ticks = ((delta.abs() / 9.0).round() as usize).clamp(1, 6);
        for t in 0..ticks {
            let ty = y + delta * (t as f32 + 0.5) / ticks as f32;
            L(&mut pm, xr + 6.0, ty, xr + 12.0, ty, 1.5, paint);
        }
        // course number dots at the left margin
        for d in 0..=(i % 3) + 1 {
            dot(&mut pm, xs - 38.0, y - 6.0 + 7.0 * d as f32, 1.6, &soft);
        }
    }

    // the bridge rail on the right
    L(&mut pm, xr + 4.0, y0 - 22.0, xr + 4.0, y1 + 22.0, 3.4, &ink);
    for i in 0..n {
        let y = y_at(i) + deltas[i] * if i == acc_i { 1.0 } else { 1.0 };
        dot(&mut pm, xr + 4.0, y, 2.0, &ink);
    }
    // sum deviation bracket at the bottom
    let sy = 540.0f32;
    L(&mut pm, xs, sy - 6.0, xs, sy, 1.3, &ghost);
    L(&mut pm, xs, sy, xr - 30.0, sy, 1.3, &ghost);
    L(&mut pm, xr - 30.0, sy - 6.0, xr - 30.0, sy, 1.3, &ghost);
    let sum: f32 = deltas.iter().sum();
    let ticks = ((sum.abs() / 8.0).round() as usize).clamp(1, 8);
    for t in 0..ticks {
        dot(&mut pm, xs + 14.0 + 12.0 * t as f32, sy - 8.0, 1.8, if sum >= 0.0 { &ink } else { &acc });
    }
    pm
}

// ---------------------------------------------------------------------------
// 23. TINE FIELD — LOG SPIKE
// ---------------------------------------------------------------------------

/// A kalimba plate: log-spaced tine spikes rising from the resonator body
/// (rounded rect with sound hole and side posts), tip dot markers, buzz
/// rings on a few tines, a tuning rail above, the longest tine accented.
fn kalimba(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.4);
    let soft = solid_a(pal.ink, 0.65);

    let n_t = rng.int(9, 14) as usize; // 9..13 tines
    let bx0 = 130.0f32;
    let bx1 = 470.0f32;
    let body_top = 420.0f32;
    let body_bot = 538.0f32;

    // resonator body
    fill_rounded_rect(&mut pm, s2(bx0), s2(body_top), s2(bx1 - bx0), s2(body_bot - body_top), s2(18.0), &solid_a(pal.ink, 0.12));
    stroke_rect(&mut pm, s2(bx0), s2(body_top), s2(bx1 - bx0), s2(body_bot - body_top), s2(2.6), &ink);
    // sound hole
    ring(&mut pm, (bx0 + bx1) * 0.5, (body_top + body_bot) * 0.5 + 8.0, 26.0, 2.2, &ink);
    ring(&mut pm, (bx0 + bx1) * 0.5, (body_top + body_bot) * 0.5 + 8.0, 19.0, 1.1, &ghost);
    // side posts
    L(&mut pm, bx0 - 22.0, body_top - 8.0, bx0 - 22.0, body_bot + 4.0, 4.0, &ink);
    L(&mut pm, bx1 + 22.0, body_top - 8.0, bx1 + 22.0, body_bot + 4.0, 4.0, &ink);
    for yy in [body_top + 22.0, (body_top + body_bot) * 0.5, body_bot - 12.0].iter() {
        dot(&mut pm, bx0 - 22.0, *yy, 2.4, &soft);
        dot(&mut pm, bx1 + 22.0, *yy, 2.4, &soft);
    }

    // tines: lengths log-spaced (short -> long), two staggered rows
    let acc_t = rng.below(n_t);
    let mut tips: Vec<(f32, f32)> = Vec::with_capacity(n_t);
    for i in 0..n_t {
        let t = i as f32 / (n_t - 1).max(1) as f32;
        let x = bx0 + 26.0 + (bx1 - bx0 - 52.0) * t;
        let len = 90.0 + 250.0 * (1.0 - t).powf(rng.uniform_f32(0.8, 1.3));
        let stagger = if i % 2 == 0 { 0.0 } else { 16.0 };
        let top_y = body_top - 18.0 - len - stagger;
        let is_acc = i == acc_t;
        let paint = if is_acc { &acc } else { &ink };
        let w = if is_acc { 4.4 } else { 3.2 };
        L(&mut pm, x, top_y, x, body_top - 6.0, w, paint);
        // tip marker dot
        if is_acc {
            note_f(&mut pm, x, top_y - 6.0, 3.8, &acc);
        } else if rng.bernoulli(0.3) {
            note_h(&mut pm, x, top_y - 6.0, 3.0, 1.4, &ink);
        } else {
            note_f(&mut pm, x, top_y - 6.0, 3.0, &ink);
        }
        // buzz ring on some tines
        if rng.bernoulli(0.25) && !is_acc {
            ring(&mut pm, x, top_y + len * 0.3, 4.0, 1.1, &ghost);
        }
        // mounting tick at the bar
        L(&mut pm, x - 4.0, body_top - 6.0, x + 4.0, body_top - 6.0, 1.6, paint);
        tips.push((x, top_y - 6.0));
    }
    // the bar the tines pass through
    L(&mut pm, bx0 + 8.0, body_top - 6.0, bx1 - 8.0, body_top - 6.0, 3.6, &ink);

    // tuning rail above with pitch ticks
    let ry = 92.0;
    L(&mut pm, bx0, ry, bx1, ry, 1.2, &ghost);
    for (i, &(x, _)) in tips.iter().enumerate() {
        L(&mut pm, x, ry, x, ry - (if i == acc_t { 7.0 } else { 4.0 }), if i == acc_t { 1.8 } else { 1.0 }, if i == acc_t { &acc } else { &ghost });
        dot(&mut pm, x, ry - (if i == acc_t { 11.0 } else { 8.0 }), 1.4, if i == acc_t { &acc } else { &ghost });
    }
    pm
}

// ---------------------------------------------------------------------------
// 24. FIELD DRILL — DOT SETS
// ---------------------------------------------------------------------------

/// A marching drill chart: ghost yard lines with hash marks, the previous
/// set as hollow dots, paths sweeping to the current filled set, the next
/// set as tiny dots, a drum major diamond at the front, and a counts
/// timeline arrow along the top.
fn drum_corps(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.35);
    let soft = solid_a(pal.ink, 0.6);

    let fy0 = 122.0f32;
    let fy1 = 520.0f32;
    let n_m = rng.int(20, 29) as usize; // 20..28 marchers

    // yard lines + hashes
    let yards = rng.int(7, 11) as usize;
    let field = solid_a(pal.muted, 0.45);
    for i in 0..=yards {
        let x = 64.0 + 472.0 * i as f32 / yards as f32;
        L(&mut pm, x, fy0, x, fy1, 1.0, &field);
        if i % 2 == 0 {
            dot(&mut pm, x, fy1 + 16.0, 1.8, &field);
        }
        // dotted half-yard line between
        if i < yards {
            let hx = x + 472.0 / yards as f32 * 0.5;
            let mut yy = fy0 + 8.0;
            while yy < fy1 {
                L(&mut pm, hx, yy, hx, (yy + 6.0).min(fy1), 0.9, &ghost);
                yy += 14.0;
            }
        }
    }
    for k in 0..6 {
        let y = fy0 + (fy1 - fy0) * k as f32 / 5.0;
        L(&mut pm, 50.0, y, 64.0, y, 1.8, &field);
        L(&mut pm, 536.0, y, 550.0, y, 1.8, &field);
        dot(&mut pm, 46.0, y, 1.6, &field);
        dot(&mut pm, 554.0, y, 1.6, &field);
    }

    // the current set: a parametric formation
    let shape = rng.int(0, 4);
    let cx = rng.uniform_f32(250.0, 350.0);
    let cy = rng.uniform_f32(290.0, 340.0);
    let scale = rng.uniform_f32(120.0, 175.0);
    let cur: Vec<(f32, f32)> = (0..n_m)
        .map(|i| {
            let t = i as f32 / n_m as f32;
            match shape {
                0 => (cx + (t - 0.5) * scale * 2.4, cy + (t * TAU * 2.0).cos() * scale * 0.42),
                1 => (cx + (t - 0.5) * scale * 2.6, cy + (t - 0.5) * scale * 1.2),
                2 => (cx + ((i % 6) as f32 - 2.5) * scale * 0.44, cy + ((i / 6) as f32 - (n_m as f32 / 12.0)) * scale * 0.4),
                _ => (cx + (t - 0.5) * scale * 2.8, cy + (if i % 2 == 0 { -1.0 } else { 1.0 }) * scale * 0.35 + (t - 0.5) * scale * 0.3),
            }
        })
        .collect();
    // previous and next sets: drift + rotation
    let drift_prev = (rng.uniform_f32(-70.0, 70.0), rng.uniform_f32(-70.0, 70.0));
    let drift_next = (rng.uniform_f32(-80.0, 80.0), rng.uniform_f32(-80.0, 80.0));
    let prev: Vec<(f32, f32)> = cur
        .iter()
        .map(|&(x, y)| {
            let dx = x - cx;
            let dy = y - cy;
            (cx + dx * 0.82 + drift_prev.0 + rng.uniform_f32(-7.0, 7.0), cy + dy * 0.82 + drift_prev.1 + rng.uniform_f32(-7.0, 7.0))
        })
        .collect();
    let next: Vec<(f32, f32)> = cur
        .iter()
        .map(|&(x, y)| (x + drift_next.0 + rng.uniform_f32(-9.0, 9.0), y + drift_next.1 + rng.uniform_f32(-9.0, 9.0)))
        .collect();

    // paths from previous to current (the drill), with count ticks
    for i in 0..n_m {
        let (px, py) = prev[i];
        let (qx, qy) = cur[i];
        if px > 60.0 && px < 540.0 && py > fy0 - 10.0 && py < fy1 + 10.0 {
            stroke_quad_curve(&mut pm, s2(px), s2(py), s2(qx), s2(qy), rng.uniform_f32(0.12, 0.3), s2(1.2), &soft);
            // count ticks along the path
            for tt in [0.35f32, 0.7].iter() {
                let t = *tt;
                let mx = px + (qx - px) * t;
                let my = py + (qy - py) * t;
                let dx = qx - px;
                let dy = qy - py;
                let dl = (dx * dx + dy * dy).sqrt().max(1e-6);
                let nx = -dy / dl;
                let ny = dx / dl;
                L(&mut pm, mx - nx * 3.0, my - ny * 3.0, mx + nx * 3.0, my + ny * 3.0, 1.2, &soft);
            }
        }
        if qx > 60.0 && qx < 540.0 && qy > fy0 - 10.0 && qy < fy1 + 10.0 {
            // faint path to the next set
            let (nx, ny) = next[i];
            stroke_quad_curve(&mut pm, s2(qx), s2(qy), s2(nx), s2(ny), rng.uniform_f32(-0.2, 0.2), s2(0.9), &ghost);
        }
    }
    // dots: previous hollow, current filled noteheads, next tiny
    for i in 0..n_m {
        let (px, py) = prev[i];
        if px > 60.0 && px < 540.0 && py > fy0 - 10.0 && py < fy1 + 10.0 {
            ring(&mut pm, px, py, 3.2, 1.4, &field);
        }
    }
    for i in 0..n_m {
        let (qx, qy) = cur[i];
        if qx > 60.0 && qx < 540.0 && qy > fy0 - 10.0 && qy < fy1 + 10.0 {
            note_f(&mut pm, qx, qy, 3.5, &ink);
        }
        let (nx, ny) = next[i];
        if nx > 60.0 && nx < 540.0 && ny > fy0 - 10.0 && ny < fy1 + 10.0 {
            dot(&mut pm, nx, ny, 1.8, &field);
        }
    }

    // the drum major: accent diamond on a podium at the front
    let dmx = cx + rng.uniform_f32(-30.0, 30.0);
    let dmy = 76.0;
    L(&mut pm, dmx, dmy - 12.0, dmx + 9.0, dmy, 2.0, &acc);
    L(&mut pm, dmx + 9.0, dmy, dmx, dmy + 12.0, 2.0, &acc);
    L(&mut pm, dmx, dmy + 12.0, dmx - 9.0, dmy, 2.0, &acc);
    L(&mut pm, dmx - 9.0, dmy, dmx, dmy - 12.0, 2.0, &acc);
    dot(&mut pm, dmx, dmy, 2.4, &acc);
    L(&mut pm, dmx - 16.0, dmy + 18.0, dmx + 16.0, dmy + 18.0, 2.2, &acc);

    // counts timeline arrow along the top
    let ty = 96.0;
    L(&mut pm, 64.0, ty, 536.0, ty, 3.0, &ink);
    L(&mut pm, 528.0, ty - 5.5, 536.0, ty, 3.0, &ink);
    L(&mut pm, 528.0, ty + 5.5, 536.0, ty, 3.0, &ink);
    let counts = rng.int(8, 17) as usize;
    for c in 0..counts {
        let x = 76.0 + 460.0 * c as f32 / (counts - 1).max(1) as f32;
        let strong = c % 4 == 0;
        L(&mut pm, x, ty, x, ty + (if strong { 9.0 } else { 4.5 }), if strong { 2.0 } else { 1.1 }, &ink);
        if strong {
            dot(&mut pm, x, ty + 15.0, 2.0, &ink);
        }
    }
    // set number tallies at the right edge
    for s in 0..3usize {
        let y = 150.0 + s as f32 * 30.0;
        L(&mut pm, 548.0, y - 6.0, 548.0, y, 1.2, &field);
        L(&mut pm, 548.0, y, 548.0 + 8.0 + 10.0 * s as f32, y, 1.2, &field);
        for d in 0..=s {
            if s == 1 {
                ring(&mut pm, 553.0 + 10.0 * d as f32, y - 7.0, 2.0, 1.0, &field);
            } else {
                dot(&mut pm, 553.0 + 10.0 * d as f32, y - 7.0, 2.0, if s == 2 { &acc } else { &ink });
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 25. SINE ÉTUDE — PHASE CANON
// ---------------------------------------------------------------------------

/// A phase canon (Reich etude): stacked strands of gentle sines whose phase
/// advances row by row into a diagonal braid, each strand carrying
/// noteheads and stems so it reads as notated melody, unison marker rules,
/// beat dots, the drifting voice accented.
fn sine_etude(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ghost = solid_a(pal.muted, 0.35);

    let n = rng.int(9, 14) as usize; // 9..13 strands
    let y0 = 108.0f32;
    let y1 = 486.0f32;
    let gx0 = 76.0f32;
    let gx1 = 524.0f32;
    let dphi = rng.uniform_f32(0.35, 0.75); // phase step between strands
    let acc_row = n - 1;

    let y_at = |i: usize| y0 + (y1 - y0) * i as f32 / (n - 1).max(1) as f32;

    // unison marker rules: columns where the ensemble passes through phase zero
    let waves = rng.uniform_f32(2.2, 3.6);
    for m in 0..3usize {
        let u = (m as f32 + 0.5) / 3.0;
        let x = gx0 + (gx1 - gx0) * u;
        L(&mut pm, x, y0 - 26.0, x, y1 + 22.0, 0.8, &ghost);
        dot(&mut pm, x, y0 - 30.0, 1.4, &ghost);
    }

    for i in 0..n {
        let yb = y_at(i);
        let is_acc = i == acc_row;
        let amp = rng.uniform_f32(18.0, 40.0) * (1.0 - (i as f32 / n as f32) * 0.3);
        let phi = i as f32 * dphi;
        let c = if is_acc { pal.accent } else { lerp(pal.ink, pal.muted, ((i as f32 / n as f32) * 0.5) as f64) };
        let w = if is_acc { 2.8 } else { 1.5 };
        // the strand
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(160);
        let n_s = 150;
        for j in 0..=n_s {
            let t = j as f32 / n_s as f32;
            pts.push((gx0 + (gx1 - gx0) * t, yb + amp * (waves * TAU * t + phi).sin()));
        }
        polyline(&mut pm, &P(&pts), s2(w), &solid(c));
        // noteheads riding the strand
        let stride = 30.0f32;
        let mut x = gx0 + stride * 0.5;
        let mut k = 0usize;
        while x < gx1 - 8.0 {
            let t = (x - gx0) / (gx1 - gx0);
            let y = yb + amp * (waves * TAU * t + phi).sin();
            let a = if is_acc { 1.0 } else { 0.5 + 0.4 * (1.0 - i as f32 / n as f32) };
            let paint = solid_a(c, a);
            if k % 3 == 0 && !is_acc {
                note_h(&mut pm, x, y, 2.5, 1.1, &paint);
            } else {
                note_f(&mut pm, x, y, if is_acc { 3.0 } else { 2.4 }, &paint);
            }
            if k % 3 == 1 {
                stem(&mut pm, x + 2.2, y, 12.0, true, 1.0, &paint);
            }
            x += stride;
            k += 1;
        }
        // row end dot + number
        dot(&mut pm, gx1 + 8.0, yb, 2.2, &solid(c));
    }

    // beat dots along the bottom
    let by = 526.0;
    let beats = rng.int(10, 17) as usize;
    for b in 0..beats {
        let x = gx0 + (gx1 - gx0) * b as f32 / (beats - 1).max(1) as f32;
        if b % 4 == 0 {
            dot(&mut pm, x, by, 2.6, &ink);
        } else {
            ring(&mut pm, x, by, 1.9, 1.1, &ghost);
        }
    }
    // canon bracket over the outer strands at the left
    L(&mut pm, gx0 - 24.0, y_at(0) - 8.0, gx0 - 24.0, y_at(n - 1) + 8.0, 1.6, &ink);
    L(&mut pm, gx0 - 24.0, y_at(0) - 8.0, gx0 - 19.0, y_at(0) - 8.0, 1.6, &ink);
    L(&mut pm, gx0 - 24.0, y_at(n - 1) + 8.0, gx0 - 19.0, y_at(n - 1) + 8.0, 1.6, &ink);
    dot(&mut pm, gx0 - 24.0, (y_at(0) + y_at(n - 1)) * 0.5, 2.0, &acc);
    // fermata at the end of the accented strand
    fermata(&mut pm, gx1 - 4.0, y_at(acc_row) - 34.0, 9.0, 1.6, &acc);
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
