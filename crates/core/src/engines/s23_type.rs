//! FAMILY: type — TYPOGRAPHIC CONSTRUCTION
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * letterforms are GEOMETRY: a constructed single-line stroke alphabet
//!     (drawn as segments, never fonts) plus greeked word bars for body text
//!   * type set in structures — columns, stacks, grids, rules, specimen
//!     furniture: hairline rules, tick rows, registration corner marks
//!   * the five palette tones used as INK WEIGHTS (hairline → solid)
//!   * ONE accent moment per plate (a rubricated initial, a river, a
//!     printer's mark)
//!
//! Every engine is a DISTINCT algorithm and draws all seeded variation
//! from the Pcg64 stream, so different books get different constructions.

use crate::canvas::{fill_circle, line, polyline, solid, solid_a, stroke_circle,
    fill_rect, stroke_rect, fill_rounded_rect, quad_edge_points, stroke_quad_curve};
use crate::palette::{lerp, Palette};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2};
use tiny_skia::Pixmap;

// const FAMILY: &str = "type";
// const FAMILY_LABEL: &str = "TYPOGRAPHIC CONSTRUCTION";

pub static DEFS: &[EngineDef] = &[
        EngineDef {
            name: "type_river_columns",
            label: "TYPE RIVER - COLUMN RAPIDS",
            families: &["sepia", "bone", "ivory"],
            draw: river_columns,
        },
        EngineDef {
            name: "type_giant_glyph",
            label: "GIANT GLYPH - HAIRLINE SERIF",
            families: &["noir", "bone", "destijl"],
            draw: giant_glyph,
        },
        EngineDef {
            name: "type_concrete",
            label: "CONCRETE POEM - STAIR LINES",
            families: &["rye", "sepia", "ivory"],
            draw: concrete,
        },
        EngineDef {
            name: "type_stack",
            label: "TYPE STACK - REPEATED TITLE FADE",
            families: &["oxblood", "sepia", "noir"],
            draw: stack,
        },
        EngineDef {
            name: "type_grid_gylphs",
            label: "GLYPH GRID - SORTING ORDER",
            families: &["warmgray", "bone", "ivory"],
            draw: grid_gylphs,
        },
        EngineDef {
            name: "type_punchcard",
            label: "PUNCH CARD - 80 COLUMN FIELD",
            families: &["ivory", "noir", "salt"],
            draw: punchcard,
        },
        EngineDef {
            name: "type_letterpress",
            label: "LETTERPRESS GALLEY - LOCKED FORM",
            families: &["charcoal", "night", "noir"],
            draw: letterpress,
        },
        EngineDef {
            name: "type_morse",
            label: "MORSE FIELD - DIT DAH WEAVE",
            families: &["indigo", "ultramarine", "abyss"],
            draw: morse,
        },
        EngineDef {
            name: "type_lorem_bloom",
            label: "LOREM BLOOM - JUSTIFIED BLOBS",
            families: &["sepia", "rye", "ivory"],
            draw: lorem_bloom,
        },
        EngineDef {
            name: "type_kerning",
            label: "KERNING PAIRS - SPACING STUDY",
            families: &["noir", "bone", "warmgray"],
            draw: kerning,
        },
        EngineDef {
            name: "type_vertical",
            label: "VERTICAL SET - CJK STACKING",
            families: &["night", "charcoal", "abyss"],
            draw: vertical,
        },
        EngineDef {
            name: "type_ornament",
            label: "PRINTER FLEURON - BORDER CHAIN",
            families: &["destijl", "oxblood", "sepia"],
            draw: ornament,
        },
        EngineDef {
            name: "type_dashes",
            label: "DASH GRAMMAR - RULING SYSTEM",
            families: &["noir", "bone", "warmgray"],
            draw: dashes,
        },
        EngineDef {
            name: "type_underline",
            label: "UNDERLINE STUDY - WEIGHT CASCADE",
            families: &["ultramarine", "destijl", "bone"],
            draw: underline,
        },
        EngineDef {
            name: "type_dot_matrix",
            label: "DOT MATRIX POEM - PIN STRIKES",
            families: &["ivory", "noir", "bone"],
            draw: dot_matrix,
        },
        EngineDef {
            name: "type_boustrophedon",
            label: "OX-TURN LINES - ALTERNATE DIRECTION",
            families: &["sepia", "rye", "moss"],
            draw: boustrophedon,
        },
        EngineDef {
            name: "type_blind_emboss",
            label: "BLIND EMBOSS - DEBOSS ONLY",
            families: &["warmgray", "ivory", "bone"],
            draw: blind_emboss,
        },
        EngineDef {
            name: "type_index",
            label: "INDEX ENTRIES - LEADER DOTS",
            families: &["rye", "sepia", "ivory"],
            draw: index,
        },
        EngineDef {
            name: "type_column_just",
            label: "FULLY JUSTIFIED - HYPHEN RIVER",
            families: &["bone", "ivory", "warmgray"],
            draw: column_just,
        },
        EngineDef {
            name: "type_dropcaps",
            label: "DROP CAP FIELD - INITIAL LADDER",
            families: &["oxblood", "carnelian", "sepia"],
            draw: dropcaps,
        },
        EngineDef {
            name: "type_width",
            label: "WIDTH STUDY - CONDENSED TO EXTENDED",
            families: &["noir", "salt", "bone"],
            draw: width,
        },
        EngineDef {
            name: "type_ink_swatch",
            label: "INK SWATCH - GREYSCALE WEDGE",
            families: &["noir", "bone", "ivory"],
            draw: ink_swatch,
        },
        EngineDef {
            name: "type_variable_axes",
            label: "VARIABLE AXES GRID - WEIGHT X WIDTH",
            families: &["bone", "ivory", "warmgray"],
            draw: variable_axes,
        },
        EngineDef {
            name: "type_strike",
            label: "STRIKETHROUGH POEM - REVISION MARKS",
            families: &["destijl", "oxblood", "noir"],
            draw: strike,
        },
        EngineDef {
            name: "type_orphan",
            label: "WIDOWS & ORPHANS - LINE SHAPES",
            families: &["salt", "ice", "bone"],
            draw: orphan,
        },
];

// ===========================================================================
// shared helpers — logical coordinates are 0..600, scaled by s2() on draw
// ===========================================================================

const TAU: f32 = std::f32::consts::TAU;

fn sp(pts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect()
}

/// Dashed polyline over logical coordinates (dash/gap in logical units).
fn dashed_polyline(
    pm: &mut Pixmap,
    pts: &[(f32, f32)],
    w: f32,
    paint: &tiny_skia::Paint,
    dash: f32,
    gap: f32,
) {
    if pts.len() < 2 {
        return;
    }
    let w = s2(w);
    let dash = s2(dash).max(2.0);
    let gap = s2(gap).max(2.0);
    let scaled = sp(pts);
    let mut on = true;
    let mut pen = 0.0f32;
    let mut cur = scaled[0];
    for &tgt in &scaled[1..] {
        let dx = tgt.0 - cur.0;
        let dy = tgt.1 - cur.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-6 {
            continue;
        }
        let ux = dx / len;
        let uy = dy / len;
        let mut pos = 0.0f32;
        while pos < len {
            let unit = if on { dash } else { gap };
            let step = (unit - pen).min(len - pos).max(0.5);
            let p0 = (cur.0 + ux * pos, cur.1 + uy * pos);
            let p1 = (cur.0 + ux * (pos + step), cur.1 + uy * (pos + step));
            if on {
                line(pm, p0.0, p0.1, p1.0, p1.1, w, paint);
            }
            pos += step;
            pen += step;
            if pen >= unit - 0.25 {
                on = !on;
                pen = 0.0;
            }
        }
        cur = tgt;
    }
}

/// Constructed single-line stroke alphabet. Coordinates in a unit box:
/// x in 0..0.62 (advance 0.68), y 0 = cap height, 1 = baseline.
fn glyph(ch: char) -> Vec<Vec<(f32, f32)>> {
    match ch {
        'A' => vec![vec![(0.0, 1.0), (0.30, 0.0), (0.60, 1.0)], vec![(0.13, 0.64), (0.47, 0.64)]],
        'B' => vec![
            vec![(0.0, 0.0), (0.0, 1.0)],
            vec![(0.0, 0.0), (0.42, 0.0), (0.53, 0.09), (0.42, 0.19), (0.0, 0.19)],
            vec![(0.0, 0.47), (0.46, 0.47), (0.58, 0.60), (0.46, 0.74), (0.0, 0.98)],
        ],
        'C' => vec![vec![
            (0.56, 0.11), (0.40, 0.0), (0.18, 0.0), (0.04, 0.15), (0.0, 0.34),
            (0.0, 0.66), (0.04, 0.85), (0.18, 1.0), (0.40, 1.0), (0.56, 0.89),
        ]],
        'D' => vec![
            vec![(0.0, 0.0), (0.0, 1.0)],
            vec![(0.0, 0.0), (0.36, 0.0), (0.53, 0.16), (0.60, 0.38), (0.60, 0.62), (0.53, 0.84), (0.36, 1.0), (0.0, 1.0)],
        ],
        'E' => vec![
            vec![(0.56, 0.0), (0.0, 0.0), (0.0, 1.0), (0.56, 1.0)],
            vec![(0.0, 0.50), (0.44, 0.50)],
        ],
        'F' => vec![
            vec![(0.56, 0.0), (0.0, 0.0), (0.0, 1.0)],
            vec![(0.0, 0.50), (0.44, 0.50)],
        ],
        'G' => vec![vec![
            (0.62, 0.11), (0.46, 0.0), (0.20, 0.0), (0.05, 0.16), (0.0, 0.36),
            (0.0, 0.64), (0.05, 0.84), (0.20, 1.0), (0.44, 1.0), (0.60, 0.90),
            (0.60, 0.62), (0.40, 0.62),
        ]],
        'H' => vec![
            vec![(0.0, 0.0), (0.0, 1.0)],
            vec![(0.60, 0.0), (0.60, 1.0)],
            vec![(0.0, 0.50), (0.60, 0.50)],
        ],
        'I' => vec![
            vec![(0.30, 0.0), (0.30, 1.0)],
            vec![(0.10, 0.0), (0.50, 0.0)],
            vec![(0.10, 1.0), (0.50, 1.0)],
        ],
        'J' => vec![vec![(0.50, 0.0), (0.50, 0.76), (0.40, 0.93), (0.24, 1.0), (0.10, 0.93), (0.04, 0.80)]],
        'K' => vec![
            vec![(0.0, 0.0), (0.0, 1.0)],
            vec![(0.58, 0.0), (0.0, 0.52)],
            vec![(0.22, 0.38), (0.58, 1.0)],
        ],
        'L' => vec![vec![(0.0, 0.0), (0.0, 1.0), (0.55, 1.0)]],
        'M' => vec![vec![(0.0, 1.0), (0.0, 0.0), (0.30, 0.44), (0.60, 0.0), (0.60, 1.0)]],
        'N' => vec![vec![(0.0, 1.0), (0.0, 0.0), (0.60, 1.0), (0.60, 0.0)]],
        'O' => vec![vec![
            (0.16, 0.0), (0.44, 0.0), (0.60, 0.16), (0.60, 0.84), (0.44, 1.0),
            (0.16, 1.0), (0.0, 0.84), (0.0, 0.16), (0.16, 0.0),
        ]],
        'P' => vec![
            vec![(0.0, 0.0), (0.0, 1.0)],
            vec![(0.0, 0.0), (0.42, 0.0), (0.55, 0.12), (0.42, 0.26), (0.0, 0.26)],
        ],
        'Q' => vec![
            vec![
                (0.16, 0.0), (0.44, 0.0), (0.60, 0.16), (0.60, 0.84), (0.44, 1.0),
                (0.16, 1.0), (0.0, 0.84), (0.0, 0.16), (0.16, 0.0),
            ],
            vec![(0.42, 0.76), (0.64, 0.98)],
        ],
        'R' => vec![
            vec![(0.0, 0.0), (0.0, 1.0)],
            vec![(0.0, 0.0), (0.42, 0.0), (0.55, 0.12), (0.42, 0.26), (0.0, 0.26)],
            vec![(0.30, 0.26), (0.60, 1.0)],
        ],
        'S' => vec![vec![
            (0.56, 0.11), (0.42, 0.0), (0.18, 0.0), (0.03, 0.11), (0.03, 0.25),
            (0.16, 0.34), (0.44, 0.43), (0.58, 0.56), (0.58, 0.76), (0.42, 1.0),
            (0.16, 1.0), (0.02, 0.90),
        ]],
        'T' => vec![vec![(0.0, 0.0), (0.60, 0.0)], vec![(0.30, 0.0), (0.30, 1.0)]],
        'U' => vec![vec![
            (0.0, 0.0), (0.0, 0.76), (0.12, 0.93), (0.30, 1.0), (0.48, 0.93),
            (0.60, 0.76), (0.60, 0.0),
        ]],
        'V' => vec![vec![(0.0, 0.0), (0.30, 1.0), (0.60, 0.0)]],
        'W' => vec![vec![(0.0, 0.0), (0.15, 1.0), (0.30, 0.46), (0.45, 1.0), (0.60, 0.0)]],
        'X' => vec![vec![(0.0, 0.0), (0.60, 1.0)], vec![(0.60, 0.0), (0.0, 1.0)]],
        'Y' => vec![
            vec![(0.0, 0.0), (0.30, 0.44)],
            vec![(0.60, 0.0), (0.30, 0.44), (0.30, 1.0)],
        ],
        'Z' => vec![vec![(0.0, 0.0), (0.60, 0.0), (0.0, 1.0), (0.60, 1.0)]],
        '0' => vec![vec![
            (0.16, 0.0), (0.44, 0.0), (0.60, 0.16), (0.60, 0.84), (0.44, 1.0),
            (0.16, 1.0), (0.0, 0.84), (0.0, 0.16), (0.16, 0.0),
        ]],
        '1' => vec![vec![(0.10, 0.16), (0.30, 0.0), (0.30, 1.0)], vec![(0.12, 1.0), (0.48, 1.0)]],
        '2' => vec![
            vec![(0.02, 0.20), (0.18, 0.05), (0.42, 0.0), (0.56, 0.15), (0.50, 0.31), (0.02, 0.72)],
            vec![(0.02, 0.99), (0.58, 0.99)],
        ],
        '3' => vec![
            vec![(0.03, 0.12), (0.20, 0.0), (0.44, 0.0), (0.56, 0.12), (0.46, 0.26), (0.30, 0.33)],
            vec![(0.34, 0.36), (0.54, 0.46), (0.58, 0.64), (0.44, 0.84), (0.20, 1.0), (0.02, 0.90)],
        ],
        '4' => vec![
            vec![(0.44, 0.0), (0.44, 1.0)],
            vec![(0.0, 0.54), (0.44, 0.0)],
            vec![(0.0, 0.54), (0.56, 0.54)],
        ],
        '5' => vec![
            vec![(0.54, 0.0), (0.08, 0.0), (0.05, 0.36)],
            vec![(0.16, 0.30), (0.42, 0.36), (0.55, 0.52), (0.46, 0.74), (0.22, 0.84), (0.02, 0.74)],
        ],
        '6' => vec![vec![
            (0.50, 0.05), (0.22, 0.18), (0.08, 0.48), (0.05, 0.72), (0.17, 0.92),
            (0.37, 1.0), (0.53, 0.90), (0.56, 0.70), (0.44, 0.57), (0.24, 0.57), (0.09, 0.69),
        ]],
        '7' => vec![vec![(0.0, 0.0), (0.58, 0.0), (0.24, 1.0)]],
        '8' => vec![vec![
            (0.30, 0.0), (0.13, 0.06), (0.09, 0.20), (0.23, 0.32), (0.40, 0.41),
            (0.52, 0.56), (0.50, 0.78), (0.34, 1.0), (0.16, 0.96), (0.09, 0.78),
            (0.21, 0.63), (0.38, 0.53), (0.47, 0.35), (0.42, 0.11), (0.30, 0.0),
        ]],
        '9' => vec![
            vec![(0.10, 0.30), (0.24, 0.12), (0.44, 0.05), (0.55, 0.20), (0.52, 0.44), (0.34, 0.60), (0.12, 0.56), (0.06, 0.36)],
            vec![(0.52, 0.44), (0.46, 0.74), (0.30, 0.95), (0.08, 0.90)],
        ],
        '-' => vec![vec![(0.06, 0.52), (0.36, 0.52)]],
        _ => vec![vec![(0.0, 0.0), (0.62, 1.0)]],
    }
}

/// Draw a word with the constructed stroke alphabet.
/// `x, y` = top-left of the cap box; `size` = cap height; `xs` = width-axis
/// scale; `w` = stroke weight (logical). Returns advance width used.
fn draw_word(
    pm: &mut Pixmap,
    word: &str,
    x: f32,
    y: f32,
    size: f32,
    xs: f32,
    w: f32,
    paint: &tiny_skia::Paint,
) -> f32 {
    let mut cx = x;
    for ch in word.chars() {
        for poly in glyph(ch) {
            let pts: Vec<(f32, f32)> = poly
                .iter()
                .map(|&(gx, gy)| (s2(cx + gx * size * xs), s2(y + gy * size)))
                .collect();
            polyline(pm, &pts, s2(w), paint);
        }
        cx += 0.68 * size * xs;
    }
    cx - x
}

/// Advance width of a word without drawing.
fn word_w(word: &str, size: f32, xs: f32) -> f32 {
    0.68 * size * xs * word.chars().count().max(1) as f32
}

/// A greeked (bar) word drawn as a rect; returns its width.
/// Justified greeked line: word bars stretched by gap calc to (about) fill
/// `w`. Returns the x-centres of the word gaps (for river tracking).
fn justified_line(
    rng: &mut Pcg64,
    pm: &mut Pixmap,
    x: f32,
    yb: f32,
    w: f32,
    h: f32,
    paint: &tiny_skia::Paint,
) -> Vec<f32> {
    let mut widths = Vec::new();
    let mut sum = 0.0f32;
    loop {
        let wl = (2 + rng.below(8)) as f32 * h * 0.60;
        let min_gaps = widths.len() as f32 * 4.0;
        if sum + min_gaps + wl > w || widths.len() >= 14 {
            break;
        }
        widths.push(wl);
        sum += wl;
    }
    if widths.len() < 2 {
        let wl = w.max(6.0).min(w);
        fill_rect(pm, s2(x), s2(yb - h), s2(wl), s2(h), paint);
        return vec![];
    }
    let gap = ((w - widths.iter().sum::<f32>()) / (widths.len() - 1) as f32).clamp(3.0, h * 2.6);
    let mut cursor = x;
    let mut gaps = Vec::new();
    for (i, &wl) in widths.iter().enumerate() {
        fill_rect(pm, s2(cursor), s2(yb - h), s2(wl), s2(h), paint);
        cursor += wl;
        if i + 1 < widths.len() {
            gaps.push(cursor + gap * 0.5);
            cursor += gap;
        }
    }
    gaps
}

/// Ragged line with fixed gap; returns the used width (no justification).
fn filled_line(
    rng: &mut Pcg64,
    pm: &mut Pixmap,
    x: f32,
    yb: f32,
    w: f32,
    h: f32,
    gap: f32,
    paint: &tiny_skia::Paint,
) -> f32 {
    let mut cursor = 0.0f32;
    loop {
        let wl = (2 + rng.below(8)) as f32 * h * 0.60;
        if cursor > 0.0 && cursor + gap + wl > w {
            break;
        }
        if cursor + wl > w {
            break;
        }
        if cursor > 0.0 {
            cursor += gap;
        }
        fill_rect(pm, s2(x + cursor), s2(yb - h), s2(wl), s2(h), paint);
        cursor += wl;
    }
    cursor
}

/// Specimen-sheet furniture: hairline rect + registration corner ticks.
fn sheet_frame(pm: &mut Pixmap, p_out: &tiny_skia::Paint, p_tick: &tiny_skia::Paint) {
    stroke_rect(pm, s2(38.0), s2(38.0), s2(524.0), s2(524.0), s2(1.1), p_out);
    for &(cx, cy) in &[(38.0, 38.0), (562.0, 38.0), (38.0, 562.0), (562.0, 562.0)] {
        line(pm, s2(cx - 8.0), s2(cy), s2(cx + 8.0), s2(cy), s2(0.8), p_tick);
        line(pm, s2(cx), s2(cy - 8.0), s2(cx), s2(cy + 8.0), s2(0.8), p_tick);
    }
}

// ===========================================================================
// 1. TYPE RIVER — justified columns with a tracked accent river
// ===========================================================================

fn river_columns(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    // running head
    let head = *rng.choose(&["RIVER", "RAPIDS", "COLUMN", "STREAM"]);
    draw_word(&mut pm, head, 60.0, 52.0, 14.0, 1.0, 0.95, &ink);
    let rule = solid_a(pal.muted, 0.6);
    line(&mut pm, s2(60.0), s2(80.0), s2(540.0), s2(80.0), s2(1.0), &rule);

    let ncol = 3 + rng.below(2); // 3..4 columns
    let gutter = 20.0;
    let colw = (480.0 - gutter * (ncol as f32 - 1.0)) / ncol as f32;
    let nlines = 24 + rng.below(5);
    let line_h = 15.5;
    let word_h = 8.6;
    let body = solid_a(pal.ink, 0.88);
    let accent = solid(pal.accent);

    for c in 0..ncol {
        let x = 60.0 + c as f32 * (colw + gutter);
        let mut river_x = x + rng.uniform_f32(12.0, (colw - 12.0).max(13.0));
        let mut river_pts: Vec<(f32, f32)> = Vec::new();
        for li in 0..nlines {
            let yb = 100.0 + li as f32 * line_h + word_h;
            let gaps = justified_line(rng, &mut pm, x, yb, colw, word_h, &body);
            // the river follows the real gap nearest its drifting position
            if !gaps.is_empty() {
                let mut best = gaps[0];
                let mut bd = 1e9f32;
                for &g in &gaps {
                    let d = (g - river_x).abs();
                    if d < bd {
                        bd = d;
                        best = g;
                    }
                }
                river_pts.push((best, yb - word_h * 0.5));
                river_x = best + rng.uniform_f32(-7.0, 7.0);
                river_x = river_x.clamp(x + 8.0, x + colw - 8.0);
            }
        }
        // draw the tracked river (accent moment)
        if river_pts.len() >= 2 {
            let scaled: Vec<(f32, f32)> = river_pts
                .iter()
                .map(|&(px, py)| (s2(px), s2(py)))
                .collect();
            polyline(&mut pm, &scaled, s2(1.5), &accent);
            for &(px, py) in river_pts.iter().step_by(4) {
                fill_circle(&mut pm, s2(px), s2(py), s2(1.6), &accent);
            }
        }
        // column rule
        if c + 1 < ncol {
            let rx = x + colw + gutter * 0.5;
            line(&mut pm, s2(rx), s2(96.0), s2(rx), s2(536.0), s2(0.8), &rule);
        }
    }
    // footnote rule + caption bars
    line(&mut pm, s2(60.0), s2(540.0), s2(220.0), s2(540.0), s2(1.0), &rule);
    filled_line(rng, &mut pm, 60.0, 552.0, 300.0, 6.0, 5.0, &soft);
    pm
}

// ===========================================================================
// 2. GIANT GLYPH — one huge letterform with construction lines
// ===========================================================================

fn giant_glyph(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    let letter = *rng.choose(&['A', 'E', 'F', 'H', 'K', 'N', 'R', 'T', 'X', 'Y', 'Z']);
    let size = 380.0 + rng.uniform_f32(-24.0, 36.0);
    let gw = word_w(&letter.to_string(), size, 1.0);
    let x = 300.0 - gw * 0.5 + rng.uniform_f32(-20.0, 20.0);
    let y = 92.0;
    let hair = solid_a(pal.muted, 0.55);

    // construction lines: cap, baseline, side bearings — full width
    line(&mut pm, s2(52.0), s2(y), s2(548.0), s2(y), s2(0.8), &hair);
    line(&mut pm, s2(52.0), s2(y + size), s2(548.0), s2(y + size), s2(0.8), &hair);
    line(&mut pm, s2(x), s2(52.0), s2(x), s2(548.0), s2(0.8), &hair);
    line(&mut pm, s2(x + gw), s2(52.0), s2(x + gw), s2(548.0), s2(0.8), &hair);
    // midline (x-height guess)
    let xm = y + size * 0.5;
    line(&mut pm, s2(52.0), s2(xm), s2(548.0), s2(xm), s2(0.7), &hair);

    // construction rays: extend each stroke's end segments
    for poly in glyph(letter) {
        if poly.len() >= 2 {
            let (a, b) = (poly[0], poly[1]);
            let dx = b.0 - a.0;
            let dy = b.1 - a.1;
            let l = (dx * dx + dy * dy).sqrt().max(1e-6);
            let ux = dx / l;
            let uy = dy / l;
            let ax = x + a.0 * size;
            let ay = y + a.1 * size;
            line(
                &mut pm,
                s2(ax - ux * 46.0),
                s2(ay - uy * 46.0),
                s2(ax),
                s2(ay),
                s2(0.8),
                &hair,
            );
        }
        if poly.len() >= 2 {
            let n = poly.len();
            let (a, b) = (poly[n - 2], poly[n - 1]);
            let dx = b.0 - a.0;
            let dy = b.1 - a.1;
            let l = (dx * dx + dy * dy).sqrt().max(1e-6);
            let ux = dx / l;
            let uy = dy / l;
            let bx = x + b.0 * size;
            let by = y + b.1 * size;
            line(
                &mut pm,
                s2(bx),
                s2(by),
                s2(bx + ux * 46.0),
                s2(by + uy * 46.0),
                s2(0.8),
                &hair,
            );
        }
    }

    // the glyph itself, hairline serifs at stroke terminals
    draw_word(&mut pm, &letter.to_string(), x, y, size, 1.0, size * 0.052, &ink);
    let serif_len = size * 0.085;
    let serif_w = size * 0.02;
    for poly in glyph(letter) {
        for &endpt in &[poly.first().copied(), poly.last().copied()] {
            if let Some((ex, ey)) = endpt {
                // perpendicular slab at the terminal
                let px = x + ex * size;
                let py = y + ey * size;
                line(&mut pm, s2(px), s2(py - serif_len), s2(px), s2(py + serif_len), s2(serif_w), &ink);
            }
        }
    }

    // accent dimension: cap-to-baseline measure with arrow chevrons
    let accent = solid(pal.accent);
    let dx_ = x + gw + 30.0;
    line(&mut pm, s2(dx_), s2(y), s2(dx_), s2(y + size), s2(1.4), &accent);
    for &aa in &[y, y + size] {
        let ay = s2(aa);
        line(&mut pm, s2(dx_ - 6.0), ay, s2(dx_ + 6.0), ay, s2(1.2), &accent);
    }
    // arrow chevrons pointing outward at both ends of the dimension
    for &(aa, dir) in &[(y, -1.0f32), (y + size, 1.0f32)] {
        let ay = s2(aa);
        for sgn in [-1.0f32, 1.0] {
            line(
                &mut pm,
                s2(dx_),
                ay,
                s2(dx_ + sgn * 5.0),
                ay - s2(dir * 5.0),
                s2(1.2),
                &accent,
            );
        }
    }
    // tick label at the dimension: small caption bars
    let cap = solid_a(pal.muted, 0.8);
    filled_line(rng, &mut pm, dx_ - 26.0, y + size * 0.55, 26.0, 5.0, 4.0, &cap);
    pm
}

// ===========================================================================
// 3. CONCRETE POEM — line lengths stepped to draw a figure
// ===========================================================================

fn concrete(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    let shape = rng.below(4); // 0 diamond, 1 stairs, 2 wave, 3 wedge
    let nlines = 24 + rng.below(6);
    let maxw = 452.0;
    let x0 = 64.0;
    let line_h = 16.5;
    let word_h = 9.0;
    let body = solid_a(pal.ink, 0.9);
    let phase = rng.f64() as f32 * TAU;
    let freq = rng.uniform_f32(0.9, 1.5);

    for li in 0..nlines {
        let t = li as f32 / (nlines - 1) as f32;
        let f = match shape {
            0 => 1.0 - (2.0 * t - 1.0).abs(),           // diamond
            1 => (0.18 + 0.82 * ((t * 5.0).floor() / 5.0)).min(1.0), // stairs up
            2 => 0.30 + 0.70 * (0.5 + 0.5 * (t * TAU * freq + phase).sin()), // wave
            _ => 0.14 + 0.86 * t,                      // growing wedge
        };
        let w = (maxw * f.clamp(0.05, 1.0)).max(14.0);
        let centered = shape == 0 || shape == 2;
        let lx = if centered { x0 + (maxw - w) * 0.5 } else { x0 };
        let yb = 96.0 + li as f32 * line_h + word_h;
        filled_line(rng, &mut pm, lx, yb, w, word_h, 7.0, &body);
        // stair nosing tick for the stair shape
        if shape == 1 && li < nlines - 1 {
            let tn = (li + 1) as f32 / (nlines - 1) as f32;
            let fn_ = (0.18 + 0.82 * ((tn * 5.0).floor() / 5.0)).min(1.0);
            if fn_ > f {
                line(
                    &mut pm,
                    s2(lx + w),
                    s2(yb - word_h - 3.0),
                    s2(lx + w),
                    s2(yb + 4.0),
                    s2(0.9),
                    &soft,
                );
            }
        }
    }

    // the figure's title word (accent moment), centered low
    let word = *rng.choose(&["FORM", "POEM", "SHAPE", "LINE", "STEP", "WAVE"]);
    let size = 30.0;
    let wpx = word_w(word, size, 1.0);
    let accent = solid(pal.accent);
    draw_word(&mut pm, word, 300.0 - wpx * 0.5, 524.0, size, 1.0, 2.1, &accent);
    // flanking ticks
    line(&mut pm, s2(300.0 - wpx * 0.5 - 26.0), s2(538.0), s2(300.0 - wpx * 0.5 - 10.0), s2(538.0), s2(1.0), &soft);
    line(&mut pm, s2(300.0 + wpx * 0.5 + 10.0), s2(538.0), s2(300.0 + wpx * 0.5 + 26.0), s2(538.0), s2(1.0), &soft);
    pm
}

// ===========================================================================
// 4. TYPE STACK — repeated title, fading and drifting
// ===========================================================================

fn stack(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    let word = *rng.choose(&["TYPE", "INK", "PRESS", "PAPER", "FORM", "SORTS", "PROOF", "QUAD"]);
    let n = 9 + rng.below(5); // 9..13 repetitions
    let target_w = 340.0 + rng.uniform_f32(-30.0, 50.0);
    let size = target_w / (0.68 * word.chars().count() as f32);
    let drift = rng.uniform_f32(2.2, 5.2) * if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
    let y_top = 84.0;
    let span = 430.0;
    let step = span / n as f32;
    let live = n / 3;

    // hairline guides at the undrifted word box
    let gw = word_w(word, size, 1.0);
    let guide = solid_a(pal.muted, 0.45);
    line(&mut pm, s2(300.0 - gw * 0.5), s2(60.0), s2(300.0 - gw * 0.5), s2(548.0), s2(0.8), &guide);
    line(&mut pm, s2(300.0 + gw * 0.5), s2(60.0), s2(300.0 + gw * 0.5), s2(548.0), s2(0.8), &guide);

    for i in 0..n {
        let t = i as f32 / n as f32;
        let cx = 300.0 - gw * 0.5 + drift * i as f32;
        let alpha = 0.92 * (1.0 - 0.85 * t);
        let weight = (size * 0.075) * (1.0 - 0.62 * t);
        let y = y_top + i as f32 * step;
        if i == live {
            let accent = solid_a(pal.accent, 0.95);
            draw_word(&mut pm, word, cx, y, size, 1.0, weight.max(2.0), &accent);
        } else {
            let paint = solid_a(pal.ink, alpha.max(0.10));
            draw_word(&mut pm, word, cx, y, size, 1.0, weight.max(1.2), &paint);
        }
    }
    // baseline tick at the live repetition
    let accent_tick = solid(pal.accent);
    let ly = y_top + live as f32 * step + size;
    line(&mut pm, s2(300.0 - gw * 0.5 - 20.0), s2(ly), s2(300.0 - gw * 0.5 - 8.0), s2(ly), s2(1.4), &accent_tick);
    pm
}

// ===========================================================================
// 5. GLYPH GRID — pseudo-glyphs sorted by ink density
// ===========================================================================

fn grid_gylphs(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    let cols = 8;
    let rows = 6;
    let cell = 60.0;
    let gx0 = 62.0;
    let gy0 = 70.0;

    // generate pseudo-glyphs: 3..6 strokes in a unit cell
    let count = cols * rows;
    let mut glyphs: Vec<(Vec<(f32, f32, f32, f32)>, f32)> = Vec::new();
    for _ in 0..count {
        let nstrokes = 3 + rng.below(4);
        let mut strokes = Vec::new();
        let mut density = 0.0f32;
        for _ in 0..nstrokes {
            let x1 = rng.uniform_f32(6.0, 54.0);
            let y1 = rng.uniform_f32(6.0, 54.0);
            let x2 = rng.uniform_f32(6.0, 54.0);
            let y2 = rng.uniform_f32(6.0, 54.0);
            let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
            // bias toward structured strokes: axis-aligned half the time
            let (x2, y2) = if rng.bernoulli(0.5) {
                if rng.bernoulli(0.5) { (x1, y2) } else { (x2, y1) }
            } else {
                (x2, y2)
            };
            let len2 = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
            strokes.push((x1, y1, x2, y2));
            density += len2.max(len * 0.4);
        }
        glyphs.push((strokes, density));
    }
    // sort by density ascending — sparse glyphs first, dense last
    glyphs.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

    // cell hairlines
    let grid_line = solid_a(pal.muted, 0.32);
    for c in 0..=cols {
        let x = gx0 + c as f32 * cell;
        line(&mut pm, s2(x), s2(gy0), s2(x), s2(gy0 + rows as f32 * cell), s2(0.8), &grid_line);
    }
    for r in 0..=rows {
        let y = gy0 + r as f32 * cell;
        line(&mut pm, s2(gx0), s2(y), s2(gx0 + cols as f32 * cell), s2(y), s2(0.8), &grid_line);
    }

    let accent = solid(pal.accent);
    let last = count - 1;
    for (idx, (strokes, _)) in glyphs.iter().enumerate() {
        let c = idx % cols;
        let r = idx / cols;
        let x = gx0 + c as f32 * cell;
        let y = gy0 + r as f32 * cell;
        let rank = idx as f32 / (count - 1) as f32;
        let w = 0.7 + 1.7 * rank;
        if idx == last {
            for &(x1, y1, x2, y2) in strokes {
                line(&mut pm, s2(x + x1), s2(y + y1), s2(x + x2), s2(y + y2), s2(w), &accent);
            }
            stroke_rect(&mut pm, s2(x + 2.0), s2(y + 2.0), s2(cell - 4.0), s2(cell - 4.0), s2(1.4), &accent);
        } else {
            let p = solid(lerp(pal.muted, pal.ink, (0.25 + 0.75 * rank) as f64));
            for &(x1, y1, x2, y2) in strokes {
                line(&mut pm, s2(x + x1), s2(y + y1), s2(x + x2), s2(y + y2), s2(w), &p);
            }
        }
    }

    // density scale caption: tick ruler under the grid
    let ruler_y = gy0 + rows as f32 * cell + 26.0;
    line(&mut pm, s2(gx0), s2(ruler_y), s2(gx0 + cols as f32 * cell), s2(ruler_y), s2(0.9), &soft);
    for k in 0..=8 {
        let x = gx0 + cols as f32 * cell * k as f32 / 8.0;
        let len = if k % 4 == 0 { 8.0 } else { 4.0 };
        line(&mut pm, s2(x), s2(ruler_y), s2(x), s2(ruler_y - len), s2(0.9), &soft);
    }
    // tiny caption bars
    filled_line(rng, &mut pm, gx0, ruler_y + 16.0, 200.0, 5.0, 4.0, &soft);
    pm
}

// ===========================================================================
// 6. PUNCH CARD — 80-column field with guide ticks
// ===========================================================================

fn punchcard(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    // card outline with a cut corner (top-right)
    let (cx0, cy0, cx1, cy1) = (66.0, 148.0, 534.0, 452.0);
    let cut = 34.0;
    let card_pts = [
        (cx0, cy0),
        (cx1 - cut, cy0),
        (cx1, cy0 + cut * 0.7),
        (cx1, cy1),
        (cx0, cy1),
    ];
    let mut cp = card_pts
        .iter()
        .map(|&(x, y)| (s2(x), s2(y)))
        .collect::<Vec<_>>();
    if let Some(f) = cp.first().copied() {
        cp.push(f);
    }
    polyline(&mut pm, &cp, s2(2.2), &ink);
    // cut-corner hatch
    let hatch = solid_a(pal.muted, 0.6);
    for k in 0..5 {
        let t = k as f32 / 5.0;
        line(
            &mut pm,
            s2(cx1 - cut + t * cut),
            s2(cy0 + cut * 0.7),
            s2(cx1 - cut),
            s2(cy0 + (1.0 - t) * cut * 0.7),
            s2(0.8),
            &hatch,
        );
    }

    // column/row lattice
    let cols = 80;
    let nrows = 12;
    let px0 = 84.0;
    let pys = 14.6;
    let py0 = 218.0;
    let col_s = 5.5;
    let hole = solid_a(pal.ink, 0.92);

    // guide ticks every 10 columns, top and bottom of the field
    for c in (0..cols).step_by(10) {
        let x = px0 + c as f32 * col_s + 1.6;
        line(&mut pm, s2(x), s2(py0 - 10.0), s2(x), s2(py0 - 4.0), s2(0.9), &soft);
        line(
            &mut pm,
            s2(x),
            s2(py0 + (nrows - 1) as f32 * pys + 8.0),
            s2(x),
            s2(py0 + (nrows - 1) as f32 * pys + 14.0),
            s2(0.9),
            &soft,
        );
    }

    // punched data field
    for j in 0..nrows {
        for i in 0..cols {
            if !rng.bernoulli(0.26) {
                continue;
            }
            let hx = px0 + i as f32 * col_s;
            let hy = py0 + j as f32 * pys;
            // occasional hanging chad: a punched hole slightly offset
            let (ox, oy) = if rng.bernoulli(0.06) {
                (rng.uniform_f32(-1.2, 1.2), rng.uniform_f32(-1.2, 1.2))
            } else {
                (0.0, 0.0)
            };
            fill_rect(&mut pm, s2(hx + ox), s2(hy + oy - 2.8), s2(3.4), s2(5.6), &hole);
        }
    }

    // the encoded word (accent moment): letters as binary column patterns
    let word = *rng.choose(&["TYPE", "CARD", "PUNCH", "SORT", "READ"]);
    let accent = solid(pal.accent);
    let start_col = 14 + rng.below(10);
    for (k, ch) in word.chars().enumerate() {
        let idx = (ch as u32).wrapping_sub('A' as u32);
        let col = start_col + k as usize;
        let hx = px0 + col as f32 * col_s;
        for b in 0..6 {
            if idx & (1 << b) != 0 {
                let hy = py0 + (b + 2) as f32 * pys;
                fill_rect(&mut pm, s2(hx), s2(hy - 2.8), s2(3.4), s2(5.6), &accent);
            }
        }
        // column guide above the word's columns
        line(&mut pm, s2(hx + 1.6), s2(py0 - 12.0), s2(hx + 1.6), s2(py0 - 4.0), s2(1.4), &accent);
    }

    // feed-hole strip along the bottom of the card
    let fy = cy1 - 26.0;
    let mut fx = cx0 + 24.0;
    while fx < cx1 - 20.0 {
        fill_circle(&mut pm, s2(fx), s2(fy), s2(1.3), &hole);
        fx += 11.2;
    }

    // printed legend, top-left of the card
    draw_word(&mut pm, word, cx0 + 18.0, cy0 + 16.0, 15.0, 1.0, 1.0, &ink);
    let legend = solid_a(pal.muted, 0.8);
    filled_line(rng, &mut pm, cx0 + 18.0 + word_w(word, 15.0, 1.0) + 14.0, cy0 + 26.0, 200.0, 5.0, 4.0, &legend);
    // caption under the card
    filled_line(rng, &mut pm, 66.0, 476.0, 330.0, 6.0, 5.0, &soft);
    filled_line(rng, &mut pm, 66.0, 492.0, 240.0, 6.0, 5.0, &soft);
    pm
}

// ===========================================================================
// 7. LETTERPRESS GALLEY — locked form with furniture and quoins
// ===========================================================================

fn letterpress(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let paper_paint = solid(pal.paper);
    let hair = solid_a(pal.muted, 0.55);
    sheet_frame(&mut pm, &ink, &hair);

    // the chase
    stroke_rect(&mut pm, s2(64.0), s2(84.0), s2(472.0), s2(432.0), s2(2.4), &ink);
    stroke_rect(&mut pm, s2(71.0), s2(91.0), s2(458.0), s2(418.0), s2(0.9), &hair);

    // wood furniture: outlined empty bears with a diagonal
    let mut furniture = |x: f32, y: f32, w: f32, h: f32| {
        stroke_rect(&mut pm, s2(x), s2(y), s2(w), s2(h), s2(1.0), &hair);
        line(&mut pm, s2(x), s2(y), s2(x + w), s2(y + h), s2(0.8), &hair);
    };
    furniture(86.0, 106.0, 128.0, 32.0);
    furniture(386.0, 106.0, 128.0, 32.0);
    furniture(86.0, 452.0, 428.0, 30.0);

    // the locked display line: reversed type on an ink block
    let word = *rng.choose(&["PRESS", "PRINT", "INK", "TYPE", "FORM", "GALLEY"]);
    let size = 88.0;
    let pad = 17.0;
    let bw = word_w(word, size, 1.0) + pad * 2.0;
    let bh = size * 1.18;
    let bx = 300.0 - bw * 0.5;
    let by = 158.0;
    let block = solid_a(pal.ink, 0.96);
    fill_rect(&mut pm, s2(bx), s2(by), s2(bw), s2(bh), &block);
    draw_word(&mut pm, word, bx + pad, by + (bh - size) * 0.5, size, 1.0, size * 0.075, &paper_paint);
    // registration marks at the block corners
    for &(mx, my) in &[
        (bx - 10.0, by - 10.0),
        (bx + bw + 10.0, by - 10.0),
        (bx - 10.0, by + bh + 10.0),
        (bx + bw + 10.0, by + bh + 10.0),
    ] {
        stroke_circle(&mut pm, s2(mx), s2(my), s2(3.0), s2(0.9), &hair);
    }

    // rule + body lines of set type (solid bars of ink)
    line(&mut pm, s2(150.0), s2(292.0), s2(450.0), s2(292.0), s2(1.0), &hair);
    let body = solid_a(pal.ink, 0.92);
    for k in 0..5 {
        let yb = 316.0 + k as f32 * 27.0;
        let mut cursor = 140.0;
        while cursor < 420.0 {
            let wl = (2 + rng.below(8)) as f32 * 5.4;
            if cursor + wl > 420.0 {
                break;
            }
            fill_rect(&mut pm, s2(cursor), s2(yb - 8.6), s2(wl), s2(8.6), &body);
            cursor += wl + 7.0;
        }
    }

    // quoins: locking wedges (one in accent — the tightened quoin)
    let accent = solid(pal.accent);
    let mut quoin = |x: f32, y: f32, dir: f32, paint: &tiny_skia::Paint| {
        let pts = [(x, y - 14.0), (x + dir * 24.0, y), (x, y + 14.0)];
        let mut v = sp(&pts);
        if let Some(f) = v.first().copied() {
            v.push(f);
        }
        polyline(&mut pm, &v, s2(2.0), paint);
        line(&mut pm, s2(x), s2(y - 14.0), s2(x), s2(y + 14.0), s2(1.2), paint);
    };
    quoin(78.0, 240.0, 1.0, &ink);
    quoin(522.0, 240.0, -1.0, &accent);

    // caption: galley label
    let legend = solid_a(pal.muted, 0.85);
    draw_word(&mut pm, "PS", 86.0, 502.0, 13.0, 1.0, 0.9, &legend);
    filled_line(rng, &mut pm, 118.0, 512.0, 180.0, 5.0, 4.0, &legend);
    pm
}

// ===========================================================================
// 8. MORSE FIELD — dit/dah weave of one word
// ===========================================================================

fn morse_of(ch: char) -> &'static str {
    match ch {
        'A' => ".-",
        'B' => "-...",
        'C' => "-.-.",
        'D' => "-..",
        'E' => ".",
        'F' => "..-.",
        'G' => "--.",
        'H' => "....",
        'I' => "..",
        'J' => ".---",
        'K' => "-.-",
        'L' => ".-..",
        'M' => "--",
        'N' => "-.",
        'O' => "---",
        'P' => ".--.",
        'Q' => "--.-",
        'R' => ".-.",
        'S' => "...",
        'T' => "-",
        'U' => "..-",
        'V' => "...-",
        'W' => ".--",
        'X' => "-..-",
        'Y' => "-.--",
        'Z' => "--..",
        _ => ".",
    }
}

fn morse(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    let word = *rng.choose(&["SIGNAL", "CODE", "WAVE", "PULSE", "DASH", "SEND"]);
    let unit = 9.2 + rng.uniform_f32(-0.6, 1.2);
    let r = unit * 0.46;
    // width of one word instance
    let mut word_units = 0.0f32;
    for (i, ch) in word.chars().enumerate() {
        if i > 0 {
            word_units += 2.0;
        }
        for m in morse_of(ch).chars() {
            word_units += if m == '.' { 2.0 } else { 4.0 };
        }
    }
    let word_w_px = word_units * unit;
    let reps = ((480.0 / word_w_px.max(1.0)).floor() as usize).clamp(1, 3);
    let total_w = word_w_px * reps as f32 + (reps as f32 - 1.0) * 6.0 * unit;
    let nrows = 7 + rng.below(3);
    let row_step = 50.0;
    let y0 = 128.0;
    let accent_row = rng.below(nrows);
    let accent = solid(pal.accent);

    for row in 0..nrows {
        let cy = y0 + row as f32 * row_step;
        let alpha = 0.82 + rng.uniform_f32(-0.1, 0.1);
        let paint = if row == accent_row {
            &accent
        } else {
            let p = solid_a(pal.ink, alpha.max(0.55));
            // draw the row with this paint, then continue
            let mut x = 300.0 - total_w * 0.5;
            for rep in 0..reps {
                for (i, ch) in word.chars().enumerate() {
                    if i > 0 {
                        x += 2.0 * unit;
                    }
                    // letter boundary tick
                    line(&mut pm, s2(x), s2(cy + 14.0), s2(x), s2(cy + 18.0), s2(0.8), &soft);
                    for m in morse_of(ch).chars() {
                        if m == '.' {
                            fill_circle(&mut pm, s2(x + r), s2(cy), s2(r), &p);
                            x += 2.0 * unit;
                        } else {
                            fill_rounded_rect(
                                &mut pm,
                                s2(x),
                                s2(cy - r * 0.9),
                                s2(3.0 * unit),
                                s2(r * 1.8),
                                s2(r * 0.9),
                                &p,
                            );
                            x += 4.0 * unit;
                        }
                    }
                }
                if rep + 1 < reps {
                    x += 6.0 * unit;
                }
            }
            continue;
        };
        let mut x = 300.0 - total_w * 0.5;
        for rep in 0..reps {
            for (i, ch) in word.chars().enumerate() {
                if i > 0 {
                    x += 2.0 * unit;
                }
                line(&mut pm, s2(x), s2(cy + 14.0), s2(x), s2(cy + 18.0), s2(0.8), &soft);
                for m in morse_of(ch).chars() {
                    if m == '.' {
                        fill_circle(&mut pm, s2(x + r), s2(cy), s2(r), paint);
                        x += 2.0 * unit;
                    } else {
                        fill_rounded_rect(
                            &mut pm,
                            s2(x),
                            s2(cy - r * 0.9),
                            s2(3.0 * unit),
                            s2(r * 1.8),
                            s2(r * 0.9),
                            paint,
                        );
                        x += 4.0 * unit;
                    }
                }
            }
            if rep + 1 < reps {
                x += 6.0 * unit;
            }
        }
    }

    // legend: one dit, one dah, labelled with ticks
    let lx = 430.0;
    let ly = 84.0;
    fill_circle(&mut pm, s2(lx), s2(ly), s2(r), &ink);
    fill_rounded_rect(&mut pm, s2(lx + 22.0), s2(ly - r * 0.9), s2(3.0 * unit), s2(r * 1.8), s2(r * 0.9), &ink);
    line(&mut pm, s2(lx - 10.0), s2(ly + 14.0), s2(lx + 60.0), s2(ly + 14.0), s2(0.8), &soft);
    line(&mut pm, s2(lx - 10.0), s2(ly + 14.0), s2(lx - 10.0), s2(ly + 19.0), s2(0.8), &soft);
    line(&mut pm, s2(lx + 60.0), s2(ly + 14.0), s2(lx + 60.0), s2(ly + 19.0), s2(0.8), &soft);
    // header word + caption bars
    draw_word(&mut pm, word, 60.0, 62.0, 16.0, 1.0, 1.1, &ink);
    filled_line(rng, &mut pm, 60.0, 556.0 - 14.0, 300.0, 6.0, 5.0, &soft);
    pm
}

// ===========================================================================
// 9. LOREM BLOOM — paragraphs as a radial tone field
// ===========================================================================

fn lorem_bloom(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0 + rng.uniform_f32(-36.0, 36.0);
    let cy = 300.0 + rng.uniform_f32(-36.0, 36.0);
    let sigma = 170.0 + rng.uniform_f32(-14.0, 26.0);

    let line_h = 13.4;
    let word_h = 7.4;
    let gap = 6.0;
    let mut y = 62.0;
    while y < 548.0 {
        let mut x = 46.0;
        while x < 552.0 {
            let wl = (2 + rng.below(8)) as f32 * word_h * 0.60;
            if x + wl > 552.0 {
                break;
            }
            let mid = x + wl * 0.5;
            let d2 = (mid - cx) * (mid - cx) + (y - cy) * (y - cy);
            let a = (0.60 * (-(d2 / (2.0 * sigma * sigma))).exp()).max(0.06);
            if a > 0.10 {
                let paint = solid_a(pal.ink, a + rng.uniform_f32(-0.03, 0.03));
                fill_rect(&mut pm, s2(x), s2(y - word_h), s2(wl), s2(word_h), &paint);
            }
            x += wl + gap;
        }
        y += line_h;
    }

    // the seed word at the bloom core (accent moment)
    let word = *rng.choose(&["LOREM", "BLOOM", "FIELD", "TEXT", "TONE"]);
    let size = 22.0;
    let wpx = word_w(word, size, 1.0);
    let accent = solid(pal.accent);
    let ink = solid(pal.ink);
    // clear a quiet ring around the core: heavy paper-halo bars (skip: rely on low density)
    draw_word(&mut pm, word, cx - wpx * 0.5, cy - size * 0.5, size, 1.0, 1.7, &accent);
    // core ticks
    line(&mut pm, s2(cx - wpx * 0.5 - 18.0), s2(cy), s2(cx - wpx * 0.5 - 8.0), s2(cy), s2(1.0), &ink);
    line(&mut pm, s2(cx + wpx * 0.5 + 8.0), s2(cy), s2(cx + wpx * 0.5 + 18.0), s2(cy), s2(1.0), &ink);

    // corner registration ticks only (field plate)
    let soft = solid_a(pal.muted, 0.7);
    for &(tx, ty) in &[(38.0, 38.0), (562.0, 38.0), (38.0, 562.0), (562.0, 562.0)] {
        line(&mut pm, s2(tx - 8.0), s2(ty), s2(tx + 8.0), s2(ty), s2(0.8), &soft);
        line(&mut pm, s2(tx), s2(ty - 8.0), s2(tx), s2(ty + 8.0), s2(0.8), &soft);
    }
    pm
}

// ===========================================================================
// 10. KERNING PAIRS — loose/tight states with measurement brackets
// ===========================================================================

fn kerning(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    let pairs = ["AV", "LT", "WA", "TY", "VA", "RY", "KO"];
    let npairs = 5;
    let size = 58.0;
    let accent_row = rng.below(npairs);
    let accent = solid(pal.accent);
    let bbox = solid_a(pal.muted, 0.4);

    draw_word(&mut pm, "KERN", 60.0, 50.0, 15.0, 1.0, 1.0, &ink);
    line(&mut pm, s2(60.0), s2(74.0), s2(540.0), s2(74.0), s2(0.9), &soft);

    for row in 0..npairs {
        let pair = *rng.choose(&pairs);
        let chs: Vec<char> = pair.chars().collect();
        let y = 96.0 + row as f32 * 88.0;
        let loose_gap = 26.0 + rng.uniform_f32(0.0, 8.0);
        let tight_gap = rng.uniform_f32(4.0, 10.0);

        // left state: loose
        let lx = 84.0;
        draw_word(&mut pm, &chs[0].to_string(), lx, y, size, 1.0, 3.0, &ink);
        draw_word(&mut pm, &chs[1].to_string(), lx + 0.68 * size + loose_gap, y, size, 1.0, 3.0, &ink);
        // right state: tight
        let rx = 316.0;
        draw_word(&mut pm, &chs[0].to_string(), rx, y, size, 1.0, 3.0, &ink);
        draw_word(
            &mut pm,
            &chs[1].to_string(),
            rx + 0.68 * size + tight_gap,
            y,
            size,
            1.0,
            3.0,
            &ink,
        );

        // glyph bounding-box verticals (ink edges of the tight pair)
        for &(gx, gw) in &[
            (rx, 0.62 * size),
            (rx + 0.68 * size + tight_gap, 0.62 * size),
        ] {
            line(&mut pm, s2(gx), s2(y - 6.0), s2(gx), s2(y + size + 6.0), s2(0.8), &bbox);
            line(&mut pm, s2(gx + gw), s2(y - 6.0), s2(gx + gw), s2(y + size + 6.0), s2(0.8), &bbox);
        }
        // baseline + cap ticks under the loose state
        for &yy in &[y, y + size] {
            line(&mut pm, s2(lx - 6.0), s2(yy), s2(lx + 150.0), s2(yy), s2(0.7), &bbox);
        }

        // kerning arrows: pull together (accent on one row)
        let arrow_paint = if row == accent_row { &accent } else { &soft };
        let ay = y + size * 0.5;
        for k in 0..2 {
            let ax0 = 236.0 + k as f32 * 14.0;
            line(&mut pm, s2(ax0), s2(ay), s2(ax0 + 24.0), s2(ay), s2(1.6), arrow_paint);
            line(&mut pm, s2(ax0 + 24.0), s2(ay), s2(ax0 + 17.0), s2(ay - 4.5), s2(1.4), arrow_paint);
            line(&mut pm, s2(ax0 + 24.0), s2(ay), s2(ax0 + 17.0), s2(ay + 4.5), s2(1.4), arrow_paint);
        }
        // measurement bracket under the tight gap
        let b0 = rx + 0.62 * size;
        let b1 = rx + 0.68 * size + tight_gap;
        let by = y + size + 18.0;
        line(&mut pm, s2(b0), s2(by), s2(b1), s2(by), s2(0.9), &soft);
        line(&mut pm, s2(b0), s2(by - 4.0), s2(b0), s2(by + 4.0), s2(0.9), &soft);
        line(&mut pm, s2(b1), s2(by - 4.0), s2(b1), s2(by + 4.0), s2(0.9), &soft);
    }

    // footer caption
    filled_line(rng, &mut pm, 60.0, 548.0, 260.0, 6.0, 5.0, &soft);
    pm
}

// ===========================================================================
// 11. VERTICAL SET — stacked ideographs, mixed directions, seal marks
// ===========================================================================

fn vertical(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    // top and bottom rules only (column plate)
    line(&mut pm, s2(64.0), s2(58.0), s2(556.0), s2(58.0), s2(1.0), &ink);
    line(&mut pm, s2(64.0), s2(544.0), s2(556.0), s2(544.0), s2(1.0), &ink);

    let guide = solid_a(pal.muted, 0.25);
    let ncol = 13;
    let cell_paint = solid_a(pal.ink, 0.88);

    // the title column: real letters stacked (rightmost)
    let title = *rng.choose(&["STACK", "SET", "READ", "UPRIGHT"]);
    let tx = 540.0;
    let tsize = 22.0;
    for (i, ch) in title.chars().enumerate() {
        let y = 70.0 + i as f32 * 34.0;
        draw_word(&mut pm, &ch.to_string(), tx - tsize * 0.31, y, tsize, 1.0, 1.8, &ink);
        line(&mut pm, s2(tx - 15.0), s2(y + tsize + 4.0), s2(tx + 15.0), s2(y + tsize + 4.0), s2(0.7), &guide);
    }

    for c in 1..ncol {
        let cx = 540.0 - c as f32 * 38.0;
        let rotated = rng.bernoulli(0.28);
        // column guide between columns
        line(&mut pm, s2(cx + 19.0), s2(62.0), s2(cx + 19.0), s2(540.0), s2(0.7), &guide);
        let ncell = 14;
        for j in 0..ncell {
            let cy = 70.0 + j as f32 * 33.0 + 12.0;
            if rng.bernoulli(0.08) {
                continue; // occasional blank cell (paragraph break)
            }
            // pseudo-ideograph: 3..5 constructed strokes
            let nstrokes = 3 + rng.below(3);
            for _ in 0..nstrokes {
                let kind = rng.below(6);
                let (mut x1, mut y1, mut x2, mut y2) = match kind {
                    0 => (cx - 9.0, cy + rng.uniform_f32(-9.0, 9.0), cx + 9.0, cy + rng.uniform_f32(-9.0, 9.0)),
                    1 => (cx + rng.uniform_f32(-9.0, 9.0), cy - 10.0, cx + rng.uniform_f32(-9.0, 9.0), cy + 10.0),
                    2 => (cx - rng.uniform_f32(4.0, 10.0), cy - rng.uniform_f32(4.0, 10.0), cx + rng.uniform_f32(4.0, 10.0), cy + rng.uniform_f32(4.0, 10.0)),
                    3 => (cx - 8.0, cy - 8.0, cx - 8.0, cy + 8.0), // corner L part 1
                    4 => (cx - 8.0, cy - 8.0, cx + 8.0, cy - 8.0),
                    _ => (cx - 6.0, cy + 6.0, cx + 6.0, cy - 6.0),
                };
                if rng.bernoulli(0.3) {
                    std::mem::swap(&mut x1, &mut x2);
                }
                if rotated {
                    // quarter-turn around the cell centre
                    let (ax, ay) = (x1 - cx, y1 - cy);
                    let (bx, by) = (x2 - cx, y2 - cy);
                    x1 = cx - ay;
                    y1 = cy + ax;
                    x2 = cx - by;
                    y2 = cy + bx;
                }
                line(&mut pm, s2(x1), s2(y1), s2(x2), s2(y2), s2(1.7), &cell_paint);
            }
            // some cells carry a dot mark
            if rng.bernoulli(0.3) {
                let dx = rng.uniform_f32(-7.0, 7.0);
                let dy = rng.uniform_f32(-7.0, 7.0);
                fill_circle(&mut pm, s2(cx + dx), s2(cy + dy), s2(1.4), &cell_paint);
            }
        }
    }

    // seal marks (accent moment): hanko squares at two column feet
    let accent = solid(pal.accent);
    let paper_paint = solid(pal.paper);
    for _k in 0..2 {
        let c = 1 + rng.below((ncol - 1) as usize);
        let cx = 540.0 - c as f32 * 38.0;
        let sy = 508.0;
        fill_rect(&mut pm, s2(cx - 8.0), s2(sy - 8.0), s2(16.0), s2(16.0), &accent);
        fill_circle(&mut pm, s2(cx), s2(sy), s2(2.4), &paper_paint);
        line(&mut pm, s2(cx - 4.0), s2(sy + 3.0), s2(cx + 4.0), s2(sy + 3.0), s2(1.2), &paper_paint);
    }
    pm
}

// ===========================================================================
// 12. PRINTER FLEURON — ornament border chain with corner fans
// ===========================================================================

fn fleuron(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    ang: f32,
    scale: f32,
    paint: &tiny_skia::Paint,
) {
    let (ca, sa) = (ang.cos(), ang.sin());
    let tf = |px: f32, py: f32| -> (f32, f32) {
        (x + (px * ca - py * sa) * scale, y + (px * sa + py * ca) * scale)
    };
    // stem
    let a = tf(0.0, -11.0);
    let b = tf(0.0, 7.0);
    line(pm, s2(a.0), s2(a.1), s2(b.0), s2(b.1), s2(1.1 * scale), paint);
    // blade: two mirrored bulge curves forming an almond leaf
    for rad in [-0.32f32, 0.32] {
        let edge = quad_edge_points(0.0, 10.0, 0.0, -4.0, rad, 8);
        let pts: Vec<(f32, f32)> = edge.iter().map(|&p| tf(p.0, p.1)).collect();
        polyline(pm, &sp(&pts), s2(1.0 * scale), paint);
    }
    // side dots
    let d1 = tf(-5.0, 1.5);
    let d2 = tf(5.0, 1.5);
    fill_circle(pm, s2(d1.0), s2(d1.1), s2(1.1 * scale), paint);
    fill_circle(pm, s2(d2.0), s2(d2.1), s2(1.1 * scale), paint);
}

fn ornament(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    let inset = 98.0;
    let step = 37.0;
    let accent = solid(pal.accent);
    let mark_idx = rng.below(40); // the printer's mark position in the chain
    let mut chain_i = 0usize;

    // chains along the four sides; fleurons point inward
    let mut x = inset + step;
    while x < 600.0 - inset - step * 0.5 {
        let paint = if chain_i == mark_idx { &accent } else { &ink };
        let sc = if chain_i == mark_idx { 1.35 } else { 1.0 };
        fleuron(&mut pm, x, inset, 0.0, sc, paint); // top, pointing down
        fleuron(&mut pm, x, 600.0 - inset, std::f32::consts::PI, sc, paint); // bottom
        chain_i += 1;
        x += step;
    }
    let mut y = inset + step;
    while y < 600.0 - inset - step * 0.5 {
        let paint = if chain_i == mark_idx { &accent } else { &ink };
        let sc = if chain_i == mark_idx { 1.35 } else { 1.0 };
        fleuron(&mut pm, inset, y, std::f32::consts::FRAC_PI_2, sc, paint); // left, pointing right
        fleuron(&mut pm, 600.0 - inset, y, -std::f32::consts::FRAC_PI_2, sc, paint);
        chain_i += 1;
        y += step;
    }

    // corner fans: quarter arc + two angled fleurons + dot
    for &(cx, cy, qa) in &[
        (inset, inset, 0.0f32),
        (600.0 - inset, inset, std::f32::consts::FRAC_PI_2),
        (600.0 - inset, 600.0 - inset, std::f32::consts::PI),
        (inset, 600.0 - inset, -std::f32::consts::FRAC_PI_2),
    ] {
        let arc = arc_pts_local(cx, cy, 30.0, qa, qa + std::f32::consts::FRAC_PI_2, 10);
        polyline(&mut pm, &sp(&arc), s2(1.0), &ink);
        let mid = qa + std::f32::consts::FRAC_PI_4;
        let fx = cx + 42.0 * (mid + std::f32::consts::FRAC_PI_2).cos();
        let fy = cy + 42.0 * (mid + std::f32::consts::FRAC_PI_2).sin();
        fleuron(&mut pm, fx, fy, mid + std::f32::consts::PI, 0.85, &ink);
        fill_circle(&mut pm, s2(cx), s2(cy), s2(2.6), &ink);
    }

    // inner hairline rect (the text frame the border serves)
    let inner = solid_a(pal.muted, 0.45);
    stroke_rect(&mut pm, s2(inset + 46.0), s2(inset + 46.0), s2(600.0 - 2.0 * inset - 92.0), s2(600.0 - 2.0 * inset - 92.0), s2(0.8), &inner);

    // center rosette
    let rcx = 300.0;
    let rcy = 258.0;
    for k in 0..8 {
        let a = k as f32 * TAU / 8.0 + 0.2;
        let p0 = (rcx + 10.0 * a.cos(), rcy + 10.0 * a.sin());
        let p1 = (rcx + 28.0 * a.cos(), rcy + 28.0 * a.sin());
        let p2 = (rcx + 44.0 * a.cos(), rcy + 44.0 * a.sin());
        line(&mut pm, s2(p0.0), s2(p0.1), s2(p1.0), s2(p1.1), s2(4.2), &ink);
        line(&mut pm, s2(p1.0), s2(p1.1), s2(p2.0), s2(p2.1), s2(1.6), &ink);
    }
    stroke_circle(&mut pm, s2(rcx), s2(rcy), s2(14.0), s2(0.9), &ink);
    fill_circle(&mut pm, s2(rcx), s2(rcy), s2(3.2), &accent);

    // greeked text block under the rosette (the framed page)
    let body = solid_a(pal.ink, 0.8);
    for k in 0..4 {
        let w = 190.0 + rng.uniform_f32(-30.0, 20.0);
        filled_line(
            rng,
            &mut pm,
            300.0 - w * 0.5,
            356.0 + k as f32 * 22.0 + 8.0,
            w,
            7.0,
            6.0,
            &body,
        );
    }
    pm
}

/// Local-coordinate arc (no canvas helper exists in this shape).
fn arc_pts_local(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, n: usize) -> Vec<(f32, f32)> {
    let n = n.max(2);
    let mut v = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        v.push((cx + r * a.cos(), cy + r * a.sin()));
    }
    v
}

// ===========================================================================
// 13. DASH GRAMMAR — a specimen of ruling system members
// ===========================================================================

fn dashes(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);
    let accent = solid(pal.accent);
    let accent_rule = rng.below(14);
    let mut spec_i = 0usize;
    let lx = 84.0;
    let lw = 436.0 + rng.uniform_f32(-12.0, 12.0);
    let mut y = 80.0 + rng.uniform_f32(0.0, 8.0);

    let label = |pm: &mut Pixmap, word: &str, yy: f32| {
        draw_word(pm, word, lx, yy, 12.0, 1.0, 0.9, &solid(pal.muted));
        line(
            pm,
            s2(lx),
            s2(yy + 17.0),
            s2(lx + lw),
            s2(yy + 17.0),
            s2(0.8),
            &solid_a(pal.muted, 0.5),
        );
    };

    // A: solid rule weights (preset chosen by seed)
    label(&mut pm, "RULE", y);
    y += 30.0;
    let row_a = 15.0 + rng.uniform_f32(0.0, 2.0);
    let weights: Vec<f32> = match rng.below(3) {
        0 => vec![0.8, 1.5, 2.4, 3.8, 6.0, 9.0],
        1 => vec![0.9, 1.8, 2.8, 4.4, 6.6],
        _ => vec![0.7, 1.2, 2.0, 3.0, 4.6, 6.8, 9.4],
    };
    for &w in &weights {
        let p = if spec_i == accent_rule { &accent } else { &ink };
        line(&mut pm, s2(lx), s2(y), s2(lx + lw), s2(y), s2(w), p);
        spec_i += 1;
        y += row_a;
    }
    y += 8.0;

    // B: thick-thin double rules
    label(&mut pm, "DOUBLE", y);
    y += 30.0;
    let row_b = 20.0 + rng.uniform_f32(0.0, 3.0);
    let w_jit = rng.uniform_f32(-0.4, 0.6);
    for w in [2.0f32 + w_jit, 3.4 + w_jit, 5.0 + w_jit] {
        let p = if spec_i == accent_rule { &accent } else { &ink };
        line(&mut pm, s2(lx), s2(y), s2(lx + lw), s2(y), s2(w), p);
        line(&mut pm, s2(lx), s2(y + w + 3.5), s2(lx + lw), s2(y + w + 3.5), s2(0.9), p);
        spec_i += 1;
        y += row_b;
    }
    y += 8.0;

    // C: dashed rules
    label(&mut pm, "DASH", y);
    y += 30.0;
    let row_c = 16.0 + rng.uniform_f32(0.0, 2.0);
    let dash_sets = [(15.0f32, 7.0), (9.0, 6.0), (4.5, 4.5), (12.0, 3.0)];
    let c_order = rng.below(4);
    for k in 0..3 {
        let idx = (c_order + k) % 4;
        let (d, g) = dash_sets[idx];
        let p = if spec_i == accent_rule { &accent } else { &ink };
        let pts = vec![(lx, y), (lx + lw, y)];
        dashed_polyline(&mut pm, &pts, 1.7, p, d, g);
        spec_i += 1;
        y += row_c;
    }
    y += 8.0;

    // D: dot leaders
    label(&mut pm, "LEAD", y);
    y += 30.0;
    let row_d = 15.0 + rng.uniform_f32(0.0, 2.0);
    let pitch_d = [5.2f32, 7.5, 10.5];
    let d_order = rng.below(3);
    for k in 0..2 {
        let p = if spec_i == accent_rule { &accent } else { &soft };
        let r = if k == 1 { 1.3 } else { 0.95 };
        let pitch = pitch_d[(d_order + k) % 3];
        let mut x = lx;
        while x < lx + lw {
            fill_circle(&mut pm, s2(x), s2(y), s2(r), p);
            x += pitch;
        }
        spec_i += 1;
        y += row_d;
    }
    y += 8.0;

    // E: em / en / hyphen bars, centred
    label(&mut pm, "EM EN", y);
    y += 30.0;
    let row_e = 13.0;
    let em_w = 88.0 + rng.uniform_f32(-8.0, 14.0);
    for &(bw, bh) in &[(em_w, 9.0), (em_w * 0.5, 9.0), (14.0, 3.2)] {
        let p = if spec_i == accent_rule { &accent } else { &ink };
        fill_rect(&mut pm, s2(300.0 - bw * 0.5), s2(y - bh * 0.5), s2(bw), s2(bh), p);
        spec_i += 1;
        y += row_e;
    }

    // footer ticks (only if they fit inside the frame)
    if y < 536.0 {
        line(&mut pm, s2(lx), s2(546.0), s2(lx + lw), s2(546.0), s2(0.8), &soft);
        for k in 0..10 {
            let x = lx + lw * k as f32 / 9.0;
            line(&mut pm, s2(x), s2(546.0), s2(x), s2(541.0), s2(0.8), &soft);
        }
    }
    pm
}

// ===========================================================================
// 14. UNDERLINE STUDY — a cascade of underline weights and styles
// ===========================================================================

fn underline(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);
    let body = solid_a(pal.ink, 0.88);
    let accent_line = 5 + rng.below(4);

    let n = 13;
    let line_h = 34.0;
    let x0 = 84.0;
    for i in 0..n {
        let yb = 92.0 + i as f32 * line_h;
        let tw = 320.0 + rng.uniform_f32(0.0, 120.0);
        let used = filled_line(rng, &mut pm, x0, yb, tw, 8.6, 7.0, &body);
        let uy = yb + 6.0;
        let uw = used + 8.0;
        let is_accent = i == accent_line;
        let p = if is_accent { solid(pal.accent) } else { solid(pal.ink) };
        let p2 = if is_accent { solid(pal.accent) } else { solid_a(pal.ink, 0.8) };
        let style = i % 8;
        match style {
            0 => line(&mut pm, s2(x0), s2(uy), s2(x0 + uw), s2(uy), s2(0.9), &p2),
            1 => line(&mut pm, s2(x0), s2(uy), s2(x0 + uw), s2(uy), s2(1.7), &p2),
            2 => line(&mut pm, s2(x0), s2(uy), s2(x0 + uw), s2(uy), s2(2.7), &p2),
            3 => line(&mut pm, s2(x0), s2(uy), s2(x0 + uw), s2(uy), s2(4.4), &p),
            4 => {
                line(&mut pm, s2(x0), s2(uy), s2(x0 + uw), s2(uy), s2(1.7), &p2);
                line(&mut pm, s2(x0), s2(uy + 5.5), s2(x0 + uw), s2(uy + 5.5), s2(1.7), &p2);
            }
            5 => {
                // wavy underline
                let phase = rng.f64() as f32 * TAU;
                let mut pts = Vec::new();
                let mut x = x0;
                while x <= x0 + uw {
                    pts.push((x, uy + 2.6 * (x * 0.32 + phase).sin()));
                    x += 4.0;
                }
                polyline(&mut pm, &sp(&pts), s2(1.3), &p2);
            }
            6 => {
                let mut x = x0 + 1.0;
                while x < x0 + uw {
                    fill_circle(&mut pm, s2(x), s2(uy), s2(1.0), &p2);
                    x += 5.4;
                }
            }
            _ => {
                let pts = vec![(x0, uy), (x0 + uw, uy)];
                dashed_polyline(&mut pm, &pts, 2.4, &p, 9.0, 5.0);
            }
        }
        // right-aligned page reference
        let num = format!("{}", 24 + rng.below(390));
        draw_word(&mut pm, &num, 512.0, yb - 12.0, 11.0, 1.0, 0.9, &soft);
    }

    // running head
    draw_word(&mut pm, "RULE", 84.0, 54.0, 14.0, 1.0, 1.0, &ink);
    line(&mut pm, s2(84.0), s2(76.0), s2(516.0), s2(76.0), s2(0.9), &soft);
    pm
}

// ===========================================================================
// 15. DOT MATRIX POEM — pin strikes with artifacts and misregistration
// ===========================================================================

/// Rasterise a stroke-font word onto a dot lattice.
fn dot_word(
    pm: &mut Pixmap,
    word: &str,
    x: f32,
    y: f32,
    size: f32,
    pitch: f32,
    r: f32,
    paint: &tiny_skia::Paint,
) {
    let mut cx = x;
    for ch in word.chars() {
        for poly in glyph(ch) {
            for seg in poly.windows(2) {
                let (x0, y0) = seg[0];
                let (x1, y1) = seg[1];
                let len = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt().max(1e-6);
                let n = ((len * size) / (pitch * 0.45)).ceil() as usize + 1;
                for k in 0..=n {
                    let t = k as f32 / n as f32;
                    let gx = cx + (x0 + (x1 - x0) * t) * size;
                    let gy = y + (y0 + (y1 - y0) * t) * size;
                    let px = (gx / pitch).round() * pitch;
                    let py = (gy / pitch).round() * pitch;
                    fill_circle(pm, s2(px), s2(py), s2(r), paint);
                }
            }
        }
        cx += 0.68 * size;
    }
}

/// A greeked word rendered as a grid of pin strikes.
fn dot_bar(
    rng: &mut Pcg64,
    pm: &mut Pixmap,
    x: f32,
    yb: f32,
    w: f32,
    h: f32,
    pitch: f32,
    r: f32,
    paint: &tiny_skia::Paint,
) {
    let mut yy = yb - h + r;
    while yy <= yb - r * 0.5 {
        let mut xx = x + r;
        while xx <= x + w - r * 0.5 {
            if rng.bernoulli(0.90) {
                fill_circle(pm, s2(xx), s2(yy), s2(r), paint);
                if rng.bernoulli(0.07) {
                    // double strike: a heavier pin hit
                    fill_circle(pm, s2(xx + 0.8), s2(yy + 0.9), s2(r), paint);
                }
            }
            xx += pitch;
        }
        yy += pitch;
    }
}

fn dot_matrix(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    // tractor-feed strips down both sides
    let feed = solid_a(pal.muted, 0.5);
    let mut fy = 66.0;
    while fy < 540.0 {
        fill_circle(&mut pm, s2(52.0), s2(fy), s2(1.9), &feed);
        fill_circle(&mut pm, s2(548.0), s2(fy), s2(1.9), &feed);
        fy += 27.0;
    }
    line(&mut pm, s2(64.0), s2(44.0), s2(64.0), s2(556.0), s2(0.7), &feed);
    line(&mut pm, s2(536.0), s2(44.0), s2(536.0), s2(556.0), s2(0.7), &feed);

    // headline: dot-rasterised glyph + accent misregistration pass
    let head = *rng.choose(&["DOTS", "PRINT", "POEM", "PIN", "STRIKE"]);
    let size = 118.0;
    let hw = word_w(head, size, 1.0);
    let hx = 300.0 - hw * 0.5;
    let hy = 78.0;
    let pitch = 7.0;
    let accent = solid_a(pal.accent, 0.6);
    dot_word(&mut pm, head, hx + 2.8, hy + 2.2, size, pitch, 1.8, &accent);
    dot_word(&mut pm, head, hx, hy, size, pitch, 1.8, &ink);

    // body: dot-matrix greeked lines
    let nlines = 12 + rng.below(3);
    let line_h = 26.0;
    let misfeed = 3 + rng.below(nlines - 3);
    let body = solid_a(pal.ink, 0.82);
    for li in 0..nlines {
        let yb = 248.0 + li as f32 * line_h;
        if yb > 540.0 {
            break;
        }
        let shift = if li == misfeed { 9.0 } else { 0.0 };
        let mut cursor = 84.0 + shift;
        while cursor < 516.0 {
            let wl = (2 + rng.below(8)) as f32 * 5.2;
            if cursor + wl > 516.0 {
                break;
            }
            dot_bar(rng, &mut pm, cursor, yb, wl, 9.0, 4.6, 1.0, &body);
            cursor += wl + 8.0;
        }
        // hairline guide for the misfeed line
        if li == misfeed {
            line(&mut pm, s2(74.0), s2(yb + 5.0), s2(530.0), s2(yb + 5.0), s2(0.7), &soft);
        }
    }
    pm
}

// ===========================================================================
// 16. BOUSTROPHEDON — ox-turn lines with U-turn connectors
// ===========================================================================

fn boustrophedon(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);
    let body = solid_a(pal.ink, 0.88);
    let accent = solid(pal.accent);
    let accent_turn = 2 + rng.below(9);

    let n = 13;
    let line_h = 33.0;
    let (x0, x1) = (76.0, 524.0);
    let w = x1 - x0;
    let word_h = 9.0;

    for li in 0..n {
        let yb = 96.0 + li as f32 * line_h;
        let l2r = li % 2 == 0;
        // generate the line's words first
        let mut widths = Vec::new();
        let mut sum = 0.0f32;
        loop {
            let wl = (2 + rng.below(8)) as f32 * word_h * 0.60;
            if sum + 7.0 + wl > w || widths.len() >= 12 {
                break;
            }
            widths.push(wl);
            sum += wl + 7.0;
        }
        if widths.is_empty() {
            continue;
        }
        // draw left-to-right or right-to-left
        let mut cursor = if l2r { x0 } else { x1 };
        for &wl in widths.iter() {
            let wx = if l2r { cursor } else { cursor - wl };
            fill_rect(&mut pm, s2(wx), s2(yb - word_h), s2(wl), s2(word_h), &body);
            cursor = if l2r { cursor + wl + 7.0 } else { cursor - wl - 7.0 };
        }
        // leading-edge direction chevrons
        let (chx, dir) = if l2r { (x0 - 16.0, 1.0) } else { (x1 + 16.0, -1.0) };
        let cy = yb - word_h * 0.5;
        for c in 0..2 {
            let bx = chx + c as f32 * 6.0 * dir;
            line(&mut pm, s2(bx), s2(cy - 4.0), s2(bx + 5.0 * dir), s2(cy), s2(1.3), &soft);
            line(&mut pm, s2(bx), s2(cy + 4.0), s2(bx + 5.0 * dir), s2(cy), s2(1.3), &soft);
        }
        // the ox-turn: bulging connector to the next line
        if li + 1 < n {
            let y_a = yb + 4.0;
            let y_b = yb + line_h - 6.0;
            let turn_paint = if li == accent_turn { &accent } else { &soft };
            let cx = if l2r { x1 } else { x0 };
            let rad = if l2r { 0.45 } else { -0.45 };
            let pts = vec![(cx - 6.0, y_a), (cx - 6.0, y_b)];
            dashed_polyline(&mut pm, &pts, 1.5, turn_paint, 4.0, 3.0);
            stroke_quad_curve(&mut pm, s2(cx), s2(y_a), s2(cx), s2(y_b), rad, s2(1.5), turn_paint);
        }
    }

    // running head
    draw_word(&mut pm, "OX", 76.0, 54.0, 14.0, 1.0, 1.0, &ink);
    line(&mut pm, s2(76.0), s2(78.0), s2(524.0), s2(78.0), s2(0.9), &soft);
    pm
}

// ===========================================================================
// 17. BLIND EMBOSS — deboss-only lettering, light from the top-left
// ===========================================================================

fn blind_emboss(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let paper_paint = solid(pal.paper);
    let shadow1 = solid_a(pal.muted, 0.62);
    let shadow2 = solid_a(pal.muted, 0.26);

    // toned laid-paper field: varied translucent wash bands
    let n_bands = 11;
    let band_h = 520.0 / n_bands as f32;
    for b in 0..n_bands {
        let a = 0.055 + rng.uniform_f32(0.0, 0.05);
        let wash = solid_a(pal.muted, a);
        fill_rect(&mut pm, s2(40.0), s2(40.0 + b as f32 * band_h), s2(520.0), s2(band_h + 1.0), &wash);
    }
    // laid lines and chain lines (paper structure)
    let laid = solid_a(pal.muted, 0.12);
    let mut ty = 44.0;
    while ty < 558.0 {
        line(&mut pm, s2(40.0), s2(ty), s2(560.0), s2(ty), s2(0.7), &laid);
        ty += 7.0;
    }
    let chain = solid_a(pal.muted, 0.16);
    let mut cx_ = 92.0;
    while cx_ < 520.0 {
        line(&mut pm, s2(cx_), s2(40.0), s2(cx_), s2(560.0), s2(0.9), &chain);
        cx_ += 92.0;
    }

    // embossed frame: shadow rule + paper rule punched through the tone
    stroke_rect(&mut pm, s2(52.0), s2(52.0), s2(502.0), s2(502.0), s2(1.2), &shadow1);
    stroke_rect(&mut pm, s2(49.5), s2(49.5), s2(502.0), s2(502.0), s2(1.2), &paper_paint);

    // the big debossed word: twin shadows + paper strokes
    let word = *rng.choose(&["BLIND", "RAISED", "PAPER", "PRESS"]);
    let size = 118.0;
    let wpx = word_w(word, size, 1.0);
    let wx = 300.0 - wpx * 0.5 + rng.uniform_f32(-10.0, 10.0);
    let wy = 116.0;
    let stroke_w = size * 0.062;
    draw_word(&mut pm, word, wx + 4.2, wy + 4.8, size, 1.0, stroke_w, &shadow2);
    draw_word(&mut pm, word, wx + 2.1, wy + 2.4, size, 1.0, stroke_w, &shadow1);
    draw_word(&mut pm, word, wx, wy, size, 1.0, stroke_w, &paper_paint);

    // embossed rule
    line(&mut pm, s2(174.0), s2(288.0), s2(426.0), s2(288.0), s2(1.8), &shadow1);
    line(&mut pm, s2(171.8), s2(285.8), s2(423.8), s2(285.8), s2(1.8), &paper_paint);

    // embossed greeked lines: shadow bar + paper bar
    let nlines = 6 + rng.below(2);
    for k in 0..nlines {
        let yb = 326.0 + k as f32 * 30.0;
        let mut cursor = 130.0;
        while cursor < 470.0 {
            let wl = (2 + rng.below(8)) as f32 * 5.4;
            if cursor + wl > 470.0 {
                break;
            }
            fill_rect(&mut pm, s2(cursor + 2.2), s2(yb - 9.0 + 2.2), s2(wl), s2(9.0), &shadow1);
            fill_rect(&mut pm, s2(cursor), s2(yb - 9.0), s2(wl), s2(9.0), &paper_paint);
            cursor += wl + 8.0;
        }
    }

    // the only inked element: a printer's chop (accent moment)
    let accent = solid(pal.accent);
    fill_rect(&mut pm, s2(482.0), s2(500.0), s2(24.0), s2(5.0), &accent);
    fill_circle(&mut pm, s2(470.0), s2(502.5), s2(2.4), &accent);
    pm
}

// ===========================================================================
// 18. INDEX ENTRIES — leader dots and page numbers as data
// ===========================================================================

fn index(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);
    let body = solid_a(pal.ink, 0.85);
    let dots = solid_a(pal.muted, 0.6);
    let accent = solid(pal.accent);
    let accent_entry = rng.below(38);

    draw_word(&mut pm, "INDEX", 60.0, 52.0, 14.0, 1.0, 1.0, &ink);
    line(&mut pm, s2(60.0), s2(76.0), s2(540.0), s2(76.0), s2(0.9), &soft);

    let cols = [(60.0, 292.0), (308.0, 540.0)];
    let mut entry_i = 0usize;
    for &(cx0, cx1) in &cols {
        let n = 19;
        let mut y = 104.0;
        let mut sep = rng.below(5);
        let mut letter = b'A' + rng.below(20) as u8;
        for _ in 0..n {
            if y > 530.0 {
                break;
            }
            // section separator every few entries
            if sep == 0 {
                line(&mut pm, s2(cx0), s2(y - 8.0), s2(cx1), s2(y - 8.0), s2(0.8), &soft);
                let lc = (letter as char).to_string();
                draw_word(&mut pm, &lc, cx0, y + 4.0, 17.0, 1.0, 1.2, &soft);
                y += 30.0;
                sep = 4 + rng.below(3);
                letter = letter.wrapping_add(1 + rng.below(4) as u8);
            }
            sep -= 1;
            let sub = rng.bernoulli(0.25);
            let indent = if sub { 18.0 } else { 0.0 };
            let is_acc = entry_i == accent_entry;
            let word_paint = if is_acc { &accent } else { &body };
            // one or two greeked words
            let w1 = (2 + rng.below(7)) as f32 * 4.6;
            fill_rect(&mut pm, s2(cx0 + indent), s2(y - 7.0), s2(w1), s2(7.0), word_paint);
            let mut text_end = cx0 + indent + w1 + 5.0;
            if !sub && rng.bernoulli(0.4) {
                let w2 = (2 + rng.below(5)) as f32 * 4.2;
                fill_rect(&mut pm, s2(text_end + 5.0), s2(y - 7.0), s2(w2), s2(7.0), word_paint);
                text_end += 5.0 + w2 + 5.0;
            }
            // page number, right-aligned
            let num = format!("{}", 20 + rng.below(380));
            let nw = word_w(&num, 10.0, 1.0);
            let num_paint = if is_acc { &accent } else { &soft };
            draw_word(&mut pm, &num, cx1 - nw, y - 9.0, 10.0, 1.0, 0.9, num_paint);
            // leader dots between text and number
            let mut x = text_end + 6.0;
            let dot_paint = if is_acc { &accent } else { &dots };
            while x < cx1 - nw - 8.0 {
                fill_circle(&mut pm, s2(x), s2(y - 3.5), s2(0.9), dot_paint);
                x += 5.6;
            }
            y += 20.0;
            entry_i += 1;
        }
        // column rule between the two columns
        if cx0 < 300.0 {
            line(&mut pm, s2(300.0), s2(88.0), s2(300.0), s2(534.0), s2(0.7), &soft);
        }
    }
    pm
}

// ===========================================================================
// 19. FULLY JUSTIFIED — hyphenation with gray rivers visualised
// ===========================================================================

fn column_just(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);
    let body = solid_a(pal.ink, 0.85);
    let river_wash = solid_a(pal.ink, 0.08);
    let accent = solid(pal.accent);

    let bx = 74.0;
    let bw = 452.0;
    let nlines = 34;
    let line_h = 13.6;
    let word_h = 8.0;

    // two drifting river tracks
    let mut rivers = [
        bx + rng.uniform_f32(40.0, bw - 40.0),
        bx + rng.uniform_f32(40.0, bw - 40.0),
    ];
    let river_on = [rng.bernoulli(0.85), rng.bernoulli(0.7)];

    for li in 0..nlines {
        let yb = 100.0 + li as f32 * line_h;
        let gaps = justified_line(rng, &mut pm, bx, yb, bw, word_h, &body);
        // hyphenation: a hanging accent hyphen at the line end
        if li + 1 < nlines && rng.bernoulli(0.38) {
            fill_rect(&mut pm, s2(bx + bw - 7.0), s2(yb - 4.6), s2(7.0), s2(2.3), &accent);
        }
        // track the rivers through the nearest gaps
        if !gaps.is_empty() {
            for k in 0..2 {
                if !river_on[k] {
                    continue;
                }
                let mut best = gaps[0];
                let mut bd = 1e9f32;
                for &g in &gaps {
                    let d = (g - rivers[k]).abs();
                    if d < bd {
                        bd = d;
                        best = g;
                    }
                }
                fill_rect(
                    &mut pm,
                    s2(best - 5.0),
                    s2(yb - word_h - 2.4),
                    s2(10.0),
                    s2(word_h + 4.8),
                    &river_wash,
                );
                rivers[k] = (best + rng.uniform_f32(-6.0, 6.0)).clamp(bx + 10.0, bx + bw - 10.0);
            }
        }
    }

    // head and tail rules
    line(&mut pm, s2(bx), s2(86.0), s2(bx + bw), s2(86.0), s2(2.2), &ink);
    line(&mut pm, s2(bx), s2(578.0 - 4.0), s2(bx + bw), s2(578.0 - 4.0), s2(2.2), &ink);
    // hyphen legend at the foot: two accent hyphens + caption
    fill_rect(&mut pm, s2(bx), s2(556.0), s2(7.0), s2(2.3), &accent);
    let _ = &soft;
    filled_line(rng, &mut pm, bx + 16.0, 560.0, 160.0, 5.0, 4.0, &soft);
    pm
}

// ===========================================================================
// 20. DROP CAP FIELD — an initial ladder, largest rubricated
// ===========================================================================

fn dropcaps(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);
    let body = solid_a(pal.ink, 0.85);
    let accent = solid(pal.accent);

    draw_word(&mut pm, "INITIAL", 80.0, 50.0, 13.0, 1.0, 0.95, &ink);
    line(&mut pm, s2(80.0), s2(72.0), s2(540.0), s2(72.0), s2(0.9), &soft);

    let sizes = [112.0f32, 72.0, 50.0, 34.0];
    let line_h = 15.0;
    let mut y = 90.0;
    for (li, &s) in sizes.iter().enumerate() {
        let cap_x = 80.0;
        let cap_w = 0.68 * s;
        let letter = *rng.choose(&['A', 'D', 'G', 'H', 'M', 'P', 'R', 'S', 'T']);
        // the largest initial is rubricated (accent moment)
        if li == 0 {
            stroke_rect(&mut pm, s2(cap_x - 7.0), s2(y - 7.0), s2(cap_w + 14.0), s2(s + 14.0), s2(1.3), &accent);
            draw_word(&mut pm, &letter.to_string(), cap_x, y, s, 1.0, s * 0.075, &accent);
        } else {
            draw_word(&mut pm, &letter.to_string(), cap_x, y, s, 1.0, s * 0.07, &ink);
        }
        // greeked lines beside the cap, indented to clear it
        let n_beside = (((s + 6.0) / line_h).ceil() as usize).max(2);
        let tx = cap_x + cap_w + 14.0;
        for k in 0..n_beside {
            let yb = y + k as f32 * line_h + 9.0;
            if yb > 540.0 {
                break;
            }
            filled_line(rng, &mut pm, tx, yb, 540.0 - tx, 8.2, 6.0, &body);
        }
        // full-width lines under the cap block
        let block_bottom = y + n_beside as f32 * line_h;
        for k in 0..2 {
            let yb = block_bottom + k as f32 * line_h + 9.0;
            if yb > 540.0 {
                break;
            }
            filled_line(rng, &mut pm, 80.0, yb, 460.0, 8.2, 6.0, &body);
        }
        y = block_bottom + 2.0 * line_h + 6.0;
        if li + 1 < sizes.len() {
            line(&mut pm, s2(80.0), s2(y), s2(540.0), s2(y), s2(0.8), &soft);
            let num = format!("{}", li + 1);
            draw_word(&mut pm, &num, 62.0, y - 10.0, 9.0, 1.0, 0.8, &soft);
            y += 12.0;
        }
    }
    pm
}

// ===========================================================================
// 21. WIDTH STUDY — the same letter across the width axis
// ===========================================================================

fn width(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    let letter = *rng.choose(&['H', 'N', 'E', 'K', 'M', 'W', 'Z']);
    let n = 8;
    let size = 46.0;
    let x_max = 1.6f32;
    // find the instance closest to normal width (the accent row)
    let mut idx_normal = 0usize;
    let mut bestd = 99.0f32;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let xs = 0.45 * (x_max / 0.45).powf(t);
        let d = (xs - 1.0).abs();
        if d < bestd {
            bestd = d;
            idx_normal = i;
        }
    }
    let accent = solid(pal.accent);
    let bbox = solid_a(pal.muted, 0.4);

    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let xs = 0.45 * (x_max / 0.45).powf(t);
        let adv = 0.68 * size * xs;
        let y = 92.0 + i as f32 * 54.0;
        let x = 210.0 - adv * 0.5;
        // metric hairlines: cap and baseline across the row zone
        line(&mut pm, s2(84.0), s2(y), s2(346.0), s2(y), s2(0.7), &bbox);
        line(&mut pm, s2(84.0), s2(y + size), s2(346.0), s2(y + size), s2(0.7), &bbox);
        // advance-edge verticals
        line(&mut pm, s2(x - 5.0), s2(y - 6.0), s2(x - 5.0), s2(y + size + 6.0), s2(0.9), &bbox);
        line(
            &mut pm,
            s2(x + adv + 5.0),
            s2(y - 6.0),
            s2(x + adv + 5.0),
            s2(y + size + 6.0),
            s2(0.9),
            &bbox,
        );
        // the glyph
        let paint = if i == idx_normal { &accent } else { &ink };
        draw_word(&mut pm, &letter.to_string(), x, y, size, xs, 3.0, paint);
        // width-axis data bar on the right
        let bl = adv * 3.35;
        let by = y + size * 0.5 - 4.0;
        let bar_paint = if i == idx_normal { &accent } else { &soft };
        fill_rect(&mut pm, s2(380.0), s2(by), s2(bl), s2(8.0), bar_paint);
        line(
            &mut pm,
            s2(380.0 + bl),
            s2(by - 3.0),
            s2(380.0 + bl),
            s2(by + 11.0),
            s2(0.9),
            &soft,
        );
    }

    // axis ruler under the bars
    let ry = 540.0;
    line(&mut pm, s2(380.0), s2(ry), s2(556.0), s2(ry), s2(0.9), &soft);
    for k in 0..8 {
        let x = 380.0 + 176.0 * k as f32 / 7.0;
        line(&mut pm, s2(x), s2(ry), s2(x), s2(ry - 5.0), s2(0.9), &soft);
    }
    draw_word(&mut pm, "WIDTH", 84.0, 52.0, 13.0, 1.0, 0.95, &ink);
    line(&mut pm, s2(84.0), s2(74.0), s2(346.0), s2(74.0), s2(0.9), &soft);
    pm
}

// ===========================================================================
// 22. INK SWATCH — a typographic greyscale wedge by overprint
// ===========================================================================

fn ink_swatch(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    let letter = *rng.choose(&['T', 'I', 'E', 'H']);
    let nb = 9;
    let band_w = 52.0;
    let x0 = 66.0;
    let y0 = 150.0;
    let y1 = 430.0;
    let target_band = 5;
    let accent = solid(pal.accent);
    let overprint = solid_a(pal.ink, 0.13);

    for k in 0..nb {
        let x = x0 + k as f32 * band_w;
        let imp = 1 + (k * 7) / 8; // 1..8 impressions
        let solid_band = k == nb - 1;
        // tile the band with the letter
        for row in 0..10 {
            for col in 0..2 {
                let tile_x = x + 4.0 + col as f32 * 26.0;
                let tile_y = y0 + 10.0 + row as f32 * 28.0;
                if tile_y > y1 - 24.0 {
                    continue;
                }
                if solid_band {
                    draw_word(&mut pm, &letter.to_string(), tile_x, tile_y, 22.0, 1.0, 2.4, &ink);
                } else {
                    for _m in 0..imp {
                        let jx = rng.uniform_f32(-1.4, 1.4);
                        let jy = rng.uniform_f32(-1.4, 1.4);
                        draw_word(&mut pm, &letter.to_string(), tile_x + jx, tile_y + jy, 22.0, 1.0, 1.9, &overprint);
                    }
                }
            }
        }
        // band separator
        if k > 0 {
            line(&mut pm, s2(x), s2(y0 - 10.0), s2(x), s2(y1 + 10.0), s2(0.8), &soft);
        }
        // top tick per band
        line(&mut pm, s2(x + band_w * 0.5), s2(y0 - 18.0), s2(x + band_w * 0.5), s2(y0 - 10.0), s2(0.9), &soft);
        if k == target_band {
            // the calibration band (accent moment)
            fill_rect(&mut pm, s2(x + 10.0), s2(y0 - 32.0), s2(band_w - 20.0), s2(5.0), &accent);
            line(&mut pm, s2(x + band_w * 0.5), s2(y0 - 27.0), s2(x + band_w * 0.5), s2(y0 - 18.0), s2(1.2), &accent);
        }
    }

    // density ruler under the wedge
    let ry = y1 + 34.0;
    line(&mut pm, s2(x0), s2(ry), s2(x0 + nb as f32 * band_w), s2(ry), s2(0.9), &soft);
    for k in 0..=nb {
        let x = x0 + nb as f32 * band_w * k as f32 / nb as f32;
        let len = if k % 3 == 0 { 8.0 } else { 4.0 };
        line(&mut pm, s2(x), s2(ry), s2(x), s2(ry - len), s2(0.9), &soft);
    }
    draw_word(&mut pm, "GREY", x0, 112.0, 14.0, 1.0, 1.0, &ink);
    filled_line(rng, &mut pm, x0 + 60.0, 122.0, 200.0, 6.0, 5.0, &soft);
    pm
}

// ===========================================================================
// 23. VARIABLE AXES — weight x width matrix of one letter
// ===========================================================================

fn variable_axes(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);

    let letter = *rng.choose(&['R', 'K', 'N', 'B', 'G', 'S', 'H']);
    let n = 6;
    let cell = 74.0;
    let gx0 = 78.0;
    let gy0 = 82.0;
    let size = 42.0;
    let accent = solid(pal.accent);
    let sel_c = rng.below(n);
    let sel_r = rng.below(n);

    // cell grid hairlines
    let grid_line = solid_a(pal.muted, 0.32);
    for c in 0..=n {
        let x = gx0 + c as f32 * cell;
        line(&mut pm, s2(x), s2(gy0), s2(x), s2(gy0 + n as f32 * cell), s2(0.8), &grid_line);
    }
    for r in 0..=n {
        let y = gy0 + r as f32 * cell;
        line(&mut pm, s2(gx0), s2(y), s2(gx0 + n as f32 * cell), s2(y), s2(0.8), &grid_line);
    }

    for r in 0..n {
        let wfrac = 0.025 + r as f32 * 0.028; // weight axis
        for c in 0..n {
            let xs = 0.55 + c as f32 * 0.19; // width axis
            let cellx = gx0 + c as f32 * cell;
            let celly = gy0 + r as f32 * cell;
            let adv = 0.68 * size * xs;
            let x = cellx + (cell - adv) * 0.5;
            let y = celly + (cell - size) * 0.5 + 3.0;
            let selected = c == sel_c && r == sel_r;
            let paint = if selected { &accent } else { &ink };
            draw_word(&mut pm, &letter.to_string(), x, y, size, xs, size * wfrac, paint);
        }
    }

    // axes ticks: width across the top, weight down the left
    for c in 0..n {
        let x = gx0 + c as f32 * cell + cell * 0.5;
        line(&mut pm, s2(x), s2(gy0 - 6.0), s2(x), s2(gy0 - 1.0), s2(0.9), &soft);
    }
    for r in 0..n {
        let y = gy0 + r as f32 * cell + cell * 0.5;
        line(&mut pm, s2(gx0 - 6.0), s2(y), s2(gx0 - 1.0), s2(y), s2(0.9), &soft);
    }
    // selected instance: corner ticks
    let sx = gx0 + sel_c as f32 * cell;
    let sy = gy0 + sel_r as f32 * cell;
    for &(dx, dy) in &[(2.0, 2.0), (cell - 2.0, 2.0), (2.0, cell - 2.0), (cell - 2.0, cell - 2.0)] {
        let px = sx + dx;
        let py = sy + dy;
        let (hx, _hy) = if dx < 10.0 { (-1.0, 0.0) } else { (1.0, 0.0) };
        let (_vx, vy) = if dy < 10.0 { (0.0, -1.0) } else { (0.0, 1.0) };
        line(&mut pm, s2(px), s2(py), s2(px + hx * 9.0), s2(py), s2(1.6), &accent);
        line(&mut pm, s2(px), s2(py), s2(px), s2(py + vy * 9.0), s2(1.6), &accent);
    }
    // header + caption
    draw_word(&mut pm, "AXES", 78.0, 50.0, 13.0, 1.0, 0.95, &ink);
    filled_line(rng, &mut pm, 78.0, 556.0 - 14.0, 240.0, 6.0, 5.0, &soft);
    pm
}

// ===========================================================================
// 24. STRIKETHROUGH POEM — revision marks over greeked verses
// ===========================================================================

fn strike(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);
    let body = solid_a(pal.ink, 0.85);
    let accent = solid(pal.accent);

    draw_word(&mut pm, "EDIT", 80.0, 50.0, 13.0, 1.0, 0.95, &ink);
    line(&mut pm, s2(80.0), s2(72.0), s2(540.0), s2(72.0), s2(0.9), &soft);
    // margin rule
    line(&mut pm, s2(478.0), s2(84.0), s2(478.0), s2(540.0), s2(0.9), &soft);

    let n = 13;
    let line_h = 33.0;
    for i in 0..n {
        let yb = 102.0 + i as f32 * line_h;
        // build the line's words with positions
        let mut words: Vec<(f32, f32)> = Vec::new();
        let mut cursor = 80.0;
        while cursor < 452.0 {
            let wl = (2 + rng.below(7)) as f32 * 5.2;
            if cursor + wl > 452.0 {
                break;
            }
            words.push((cursor, wl));
            cursor += wl + 7.0;
        }
        if words.is_empty() {
            continue;
        }
        for &(wx, wl) in &words {
            fill_rect(&mut pm, s2(wx), s2(yb - 8.0), s2(wl), s2(8.0), &body);
        }
        // the edit
        let r = rng.f64();
        let nwords = words.len();
        if r < 0.18 {
            // strike the whole line
            let end = words[nwords - 1].0 + words[nwords - 1].1;
            line(&mut pm, s2(80.0), s2(yb - 3.5), s2(end), s2(yb - 3.5), s2(1.8), &ink);
        } else if r < 0.45 && nwords > 2 {
            // strike one word + stet dots beneath it
            let wi = 1 + rng.below(nwords - 1);
            let (wx, wl) = words[wi];
            line(&mut pm, s2(wx - 2.0), s2(yb - 11.0), s2(wx + wl + 2.0), s2(yb - 11.0), s2(1.8), &ink);
            let cxm = wx + wl * 0.5;
            for d in -1..=1 {
                fill_circle(&mut pm, s2(cxm + d as f32 * 4.0), s2(yb + 4.0), s2(0.9), &ink);
            }
        } else if r < 0.72 {
            // caret insert: new accent text above the line
            let wi = rng.below(nwords);
            let gap_x = words[wi].0 + words[wi].1 + 3.5;
            line(&mut pm, s2(gap_x - 4.0), s2(yb - 9.0), s2(gap_x), s2(yb - 15.0), s2(1.4), &accent);
            line(&mut pm, s2(gap_x + 4.0), s2(yb - 9.0), s2(gap_x), s2(yb - 15.0), s2(1.4), &accent);
            let iw = 14.0 + rng.uniform_f32(0.0, 14.0);
            fill_rect(&mut pm, s2(gap_x - iw * 0.5), s2(yb - 25.0), s2(iw), s2(6.0), &accent);
        }
        // margin query marks
        if rng.bernoulli(0.3) {
            let my = yb - 4.0;
            stroke_circle(&mut pm, s2(500.0), s2(my), s2(5.5), s2(0.9), &soft);
            line(&mut pm, s2(508.0), s2(my + 5.0), s2(516.0), s2(my + 11.0), s2(0.9), &soft);
            fill_rect(&mut pm, s2(526.0), s2(my - 3.0), s2(12.0), s2(5.0), &soft);
        }
    }
    // foot: the stet legend
    line(&mut pm, s2(80.0), s2(548.0), s2(140.0), s2(548.0), s2(1.8), &ink);
    for d in -1..=1 {
        fill_circle(&mut pm, s2(110.0 + d as f32 * 4.0), s2(548.0), s2(0.9), &ink);
    }
    pm
}

// ===========================================================================
// 25. WIDOWS & ORPHANS — page thumbnails of the problem shapes
// ===========================================================================

fn orphan(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    sheet_frame(&mut pm, &ink, &soft);
    let body = solid_a(pal.ink, 0.82);
    let accent = solid(pal.accent);

    // condition of each page: 0 full, 1 short, 2 overfull, 3 loose, 4 widow, 5 orphan
    let mut conds = [0usize; 12];
    for c in conds.iter_mut() {
        *c = rng.below(4);
    }
    conds[3] = 4; // the widow page
    conds[8] = 5; // the orphan page
    let pw = 104.0;
    let ph = 128.0;
    let col_s = 128.0;
    let row_s = 154.0;

    for pg in 0..12usize {
        let col = pg % 4;
        let row = pg / 4;
        let px = 56.0 + col as f32 * col_s;
        let py = 74.0 + row as f32 * row_s;
        let cond = conds[pg];
        // page frame
        stroke_rect(&mut pm, s2(px), s2(py), s2(pw), s2(ph), s2(1.1), &ink);
        // text area bounds
        let tx0 = px + 15.0;
        let tx1 = px + pw - 15.0;
        let ty0 = py + 18.0;
        let tyb = py + 104.0;
        let tw = tx1 - tx0;
        // bottom margin rule
        let margin_rule = solid_a(pal.muted, 0.4);
        line(&mut pm, s2(px + 4.0), s2(tyb), s2(px + pw - 4.0), s2(tyb), s2(0.7), &margin_rule);

        let mut draw_line = |ly: f32, lw: f32, paint: &tiny_skia::Paint| {
            let w = lw.min(tw).max(10.0);
            fill_rect(&mut pm, s2(tx0), s2(ly - 5.0), s2(w), s2(5.0), paint);
        };

        match cond {
            0 => {
                // full page
                for k in 0..9 {
                    let lw = tw * rng.uniform_f32(0.75, 1.0);
                    draw_line(ty0 + k as f32 * 8.2, lw, &body);
                }
            }
            1 => {
                // short page (half empty)
                for k in 0..5 {
                    let lw = tw * rng.uniform_f32(0.7, 1.0);
                    draw_line(ty0 + k as f32 * 8.2, lw, &body);
                }
            }
            2 => {
                // overfull: text runs past the bottom margin
                for k in 0..11 {
                    let ly = ty0 + k as f32 * 8.2;
                    if ly > py + ph - 8.0 {
                        break;
                    }
                    let lw = tw * rng.uniform_f32(0.75, 1.0);
                    draw_line(ly, lw, &body);
                }
            }
            3 => {
                // loose setting: fewer lines, open leading
                for k in 0..6 {
                    let lw = tw * rng.uniform_f32(0.7, 1.0);
                    draw_line(ty0 + k as f32 * 12.0, lw, &body);
                }
            }
            4 => {
                // WIDOW: one lone line at the top (accent)
                let lw = tw * rng.uniform_f32(0.4, 0.65);
                draw_line(ty0, lw, &accent);
                for k in 0..5 {
                    let lw = tw * rng.uniform_f32(0.75, 1.0);
                    draw_line(ty0 + 26.0 + k as f32 * 8.2, lw, &body);
                }
            }
            _ => {
                // ORPHAN: the paragraph ends with one lone line at the bottom (accent)
                for k in 0..5 {
                    let lw = tw * rng.uniform_f32(0.75, 1.0);
                    draw_line(ty0 + k as f32 * 8.2, lw, &body);
                }
                let lw = tw * rng.uniform_f32(0.4, 0.65);
                draw_line(ty0 + 26.0 + 5.0 * 8.2, lw, &accent);
            }
        }
        // caption bars under the page
        let cap_w = pw * rng.uniform_f32(0.4, 0.7);
        fill_rect(&mut pm, s2(px), s2(py + ph + 8.0), s2(cap_w), s2(4.0), &soft);
        line(&mut pm, s2(px + cap_w + 6.0), s2(py + ph + 10.0), s2(px + pw), s2(py + ph + 10.0), s2(0.7), &soft);
    }

    // legend row: the four condition marks
    let ly = 548.0;
    line(&mut pm, s2(56.0), s2(ly), s2(544.0), s2(ly), s2(0.8), &soft);
    let marks = [
        (56.0, 18.0, &ink),
        (150.0, 12.0, &ink),
        (240.0, 8.0, &ink),
        (330.0, 5.0, &accent),
    ];
    for &(mx, mw, mp) in &marks {
        fill_rect(&mut pm, s2(mx), s2(ly - 6.0), s2(mw), s2(4.0), mp);
        line(&mut pm, s2(mx), s2(ly - 12.0), s2(mx), s2(ly - 1.0), s2(0.7), &soft);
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
