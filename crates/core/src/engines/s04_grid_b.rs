//! FAMILY: grid — GRIDS & AUTOMATA
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * discrete cells; rule-driven structure; the grid itself is the
//!     protagonist of the plate
//!   * borders and alignment matter: hairline frames, ruler ticks,
//!     module counts that land on the plate margins
//!   * rules stay visible: gliders, waves, strata, relics — the CA state
//!     (or the tiling rule) is the image, not a texture pasted on top
//!   * palette discipline: quiet paper, ink-dominant cells, ONE accent
//!     moment per plate (a marked region, a hot trace, a pivot stripe)
//!
//! Every engine is a DISTINCT algorithm (not a parameter tweak of
//! another engine in this file) and draws all seeded variation from the
//! Pcg64 stream.

use crate::canvas::{
    blit_coverage, fbm, fill_circle, fill_rect, line, polyline, sample_bilinear, solid, solid_a,
    stroke_circle, stroke_rect,
};
use crate::palette::{lerp, Palette, Rgb};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2, ART, SS};
use tiny_skia::Pixmap;

// const FAMILY: &str = "grid";
// const FAMILY_LABEL: &str = "GRIDS & AUTOMATA";

const M: f32 = 36.0; // plate margin (logical)
const PLATE: f32 = 528.0; // plate extent: 36..564

pub static DEFS: &[EngineDef] = &[
        EngineDef {
            name: "grid_majority",
            label: "MAJORITY VOTE - ITERATED CONSENSUS",
            families: &["coldblue", "glacier", "ultramarine"],
            draw: majority,
        },
        EngineDef {
            name: "grid_life",
            label: "LIFE SPACETIME - GOSPER GLIDER GUN",
            families: &["abyss", "night", "indigo"],
            draw: life,
        },
        EngineDef {
            name: "grid_rule30",
            label: "RULE 30 SPACETIME - SINGLE SEED",
            families: &["noir", "ivory", "bone"],
            draw: rule30,
        },
        EngineDef {
            name: "grid_vichniac",
            label: "VICHNIAC MAJORITY - DITHERED DECAY",
            families: &["sepia", "rye", "warmgray"],
            draw: vichniac,
        },
        EngineDef {
            name: "grid_turing_1d",
            label: "1D REACTION STRIPES - STRIP CA STACK",
            families: &["moss", "meadow", "forest"],
            draw: turing_1d,
        },
        EngineDef {
            name: "grid_mosaic",
            label: "ROMAN MOSAIC - TESSERA GRADIENT",
            families: &["sepia", "rye", "bone"],
            draw: mosaic,
        },
        EngineDef {
            name: "grid_houndstooth",
            label: "HOUNDSTOOTH - BROKEN TWILL",
            families: &["destijl", "noir", "oxblood"],
            draw: houndstooth,
        },
        EngineDef {
            name: "grid_gingham",
            label: "GINGHAM CHECK - DUAL TONE WEAVE",
            families: &["sakura", "coldblue", "ice"],
            draw: gingham,
        },
        EngineDef {
            name: "grid_penrose",
            label: "PENROSE RHOMBS - DEFLATION TILES",
            families: &["ultramarine", "glacier", "indigo"],
            draw: penrose,
        },
        EngineDef {
            name: "grid_nubian_weave",
            label: "NUBIAN WEAVE - STRIP CLOTH",
            families: &["carnelian", "oxblood", "sepia"],
            draw: nubian_weave,
        },
        EngineDef {
            name: "grid_circuit",
            label: "PCB TRACE - ROUTED GRID",
            families: &["abyss", "night", "charcoal"],
            draw: circuit,
        },
        EngineDef {
            name: "grid_led",
            label: "LED MATRIX - SCROLLING GLYPH FIELD",
            families: &["abyss", "night", "charcoal"],
            draw: led,
        },
        EngineDef {
            name: "grid_pixelsort",
            label: "PIXEL SORT - ROW COLLAPSE",
            families: &["noir", "bone", "ivory"],
            draw: pixelsort,
        },
        EngineDef {
            name: "grid_qr",
            label: "DENSE CODE - MODULE FIELD",
            families: &["noir", "ivory", "salt"],
            draw: qr,
        },
        EngineDef {
            name: "grid_hatch_patches",
            label: "CROSSHATCH FIELD - ANGLE PATCHES",
            families: &["warmgray", "sepia", "rye"],
            draw: hatch_patches,
        },
        EngineDef {
            name: "grid_brick",
            label: "BRICK BOND - RUNNING COURSES",
            families: &["oxblood", "carnelian", "rye"],
            draw: brick,
        },
        EngineDef {
            name: "grid_hex",
            label: "HEX AUTOMATA - HONEYCOMB LIFE",
            families: &["rye", "sepia", "moss"],
            draw: hex_aut,
        },
        EngineDef {
            name: "grid_tri",
            label: "TRIANGULATION - DELAUNAY MESH",
            families: &["glacier", "coldblue", "salt"],
            draw: tri,
        },
        EngineDef {
            name: "grid_maze_tree",
            label: "MAZE GENERATION - GROWING TREE",
            families: &["indigo", "ultramarine", "night"],
            draw: maze_tree,
        },
        EngineDef {
            name: "grid_kufic",
            label: "KUFIC SQUARES - INTERLACED BORDER",
            families: &["destijl", "oxblood", "carnelian"],
            draw: kufic,
        },
        EngineDef {
            name: "grid_semicircle_courses",
            label: "SEMICIRCLE TILES - ZIGZAG COURSE",
            families: &["ultramarine", "coldblue", "indigo"],
            draw: semicircle_courses,
        },
        EngineDef {
            name: "grid_plaid",
            label: "MADRAS PLAID - OVERLAY STRIPES",
            families: &["meadow", "moss", "sakura"],
            draw: plaid,
        },
        EngineDef {
            name: "grid_tartan_sett",
            label: "SETT RECOMPOSED - CLAN GRID",
            families: &["oxblood", "sepia", "carnelian"],
            draw: tartan_sett,
        },
        EngineDef {
            name: "grid_op_tiles",
            label: "TROMPE TILE - FLAT-TO-3D",
            families: &["noir", "bone", "ivory"],
            draw: op_tiles,
        },
        EngineDef {
            name: "grid_minesweeper",
            label: "REVEALED GRID - FLOOD FILL",
            families: &["abyss", "night", "salt"],
            draw: minesweeper,
        },
];

// ---------------------------------------------------------------- helpers

/// Filled polygon in logical coordinates: rasterised with subsampled
/// scanline coverage and blitted as coloured ink (alpha in [0,1]).
fn fill_poly(pm: &mut Pixmap, pts: &[(f32, f32)], c: Rgb, alpha: f32) {
    let ss = SS as f32;
    let n = pts.len();
    if n < 3 || alpha <= 0.0 {
        return;
    }
    let dev: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (x * ss, y * ss)).collect();
    let mut minx = f32::MAX;
    let mut miny = f32::MAX;
    let mut maxx = f32::MIN;
    let mut maxy = f32::MIN;
    for &(x, y) in &dev {
        minx = minx.min(x);
        maxx = maxx.max(x);
        miny = miny.min(y);
        maxy = maxy.max(y);
    }
    let w = pm.width() as i32;
    let h = pm.height() as i32;
    let x0 = minx.floor().max(0.0) as i32;
    let y0 = miny.floor().max(0.0) as i32;
    let x1 = maxx.ceil().min(w as f32) as i32;
    let y1 = maxy.ceil().min(h as f32) as i32;
    let cw = (x1 - x0).max(0) as usize;
    let chh = (y1 - y0).max(0) as usize;
    if cw == 0 || chh == 0 || cw > w as usize || chh > h as usize {
        return;
    }
    let mut cov = vec![0u8; cw * chh];
    for r in 0..chh {
        let yr = y0 as f32 + r as f32;
        for sub in [0.25f32, 0.75f32] {
            let ys = yr + sub;
            let mut xs: Vec<f32> = Vec::with_capacity(8);
            for i in 0..n {
                let (ax, ay) = dev[i];
                let (bx, by) = dev[(i + 1) % n];
                if (ay <= ys) != (by <= ys) {
                    let t = (ys - ay) / (by - ay);
                    xs.push(ax + t * (bx - ax));
                }
            }
            if xs.len() < 2 {
                continue;
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mut k = 0;
            while k + 1 < xs.len() {
                let (xa, xb) = (xs[k], xs[k + 1]);
                k += 2;
                if xb <= x0 as f32 || xa >= x0 as f32 + cw as f32 {
                    continue;
                }
                let pa = ((xa - x0 as f32).max(0.0)).floor() as usize;
                let pb = ((xb - x0 as f32).max(0.0)).ceil().min(cw as f32) as usize;
                if pb <= pa {
                    continue;
                }
                for px in pa..pb {
                    let pl = x0 as f32 + px as f32;
                    let l = pl.max(xa);
                    let rr = (pl + 1.0).min(xb);
                    if rr > l {
                        let add = (rr - l) * 0.5 * 255.0 * alpha;
                        let v = cov[r * cw + px] as f32 + add;
                        cov[r * cw + px] = v.min(255.0) as u8;
                    }
                }
            }
        }
    }
    blit_coverage(pm, &cov, cw, chh, x0, y0, c);
}

// ---------------------------------------------------------------- helpers

/// Corner tick marks for the plate furniture (surveyor's crop marks).
fn corner_ticks(pm: &mut Pixmap, pal: &Palette, inset: f32, len: f32, alpha: f32) {
    let p = solid_a(pal.muted, alpha);
    let l = M + inset;
    let r = M + PLATE - inset;
    let t = M + inset;
    let b = M + PLATE - inset;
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
// 1. grid_majority — MAJORITY VOTE - ITERATED CONSENSUS
//
// Moore-neighbourhood majority rule run from a coin-flip field until
// consensus: the regions that survive are washed with the tone of the
// step at which they last changed ("consensus time"), and the frozen
// boundaries between opposing regions are inked. The two largest
// consensus regions are labelled with accent survey rings.

fn majority(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = rng.int(26, 34) as usize;
    let steps = rng.int(24, 40) as usize;
    let p0 = rng.uniform(0.42, 0.58);
    let mut a: Vec<u8> = (0..n * n).map(|_| rng.bernoulli(p0) as u8).collect();
    let mut b = a.clone();
    let mut freeze = vec![0u8; n * n];
    for s in 1..=steps {
        let mut changed = false;
        for y in 0..n {
            for x in 0..n {
                let mut c = 0usize;
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        let yy = (y as i64 + dy).clamp(0, n as i64 - 1) as usize;
                        let xx = (x as i64 + dx).clamp(0, n as i64 - 1) as usize;
                        c += a[yy * n + xx] as usize;
                    }
                }
                let v = if c >= 5 { 1 } else { 0 };
                b[y * n + x] = v;
                if v != a[y * n + x] {
                    freeze[y * n + x] = s as u8;
                    changed = true;
                }
            }
        }
        std::mem::swap(&mut a, &mut b);
        if !changed {
            break;
        }
    }
    let mut pm = art_pixmap();
    let cs = PLATE / n as f32;
    // tonal wash of the surviving regions, tone = consensus time
    for y in 0..n {
        for x in 0..n {
            if a[y * n + x] == 0 {
                continue;
            }
            let t = freeze[y * n + x] as f64 / steps.max(1) as f64;
            let tone = lerp(pal.ink, pal.muted, t);
            fill_rect(
                &mut pm,
                s2(M + x as f32 * cs + 0.4),
                s2(M + y as f32 * cs + 0.4),
                s2(cs - 0.8),
                s2(cs - 0.8),
                &solid_a(tone, 0.42),
            );
        }
    }
    // frozen consensus boundaries
    let ink = solid(pal.ink);
    for y in 0..n {
        for x in 0..n {
            let v = a[y * n + x];
            let x0 = M + x as f32 * cs;
            let y0 = M + y as f32 * cs;
            if x + 1 < n && a[y * n + x + 1] != v {
                line(&mut pm, s2(x0 + cs), s2(y0), s2(x0 + cs), s2(y0 + cs), 1.4, &ink);
            }
            if y + 1 < n && a[(y + 1) * n + x] != v {
                line(&mut pm, s2(x0), s2(y0 + cs), s2(x0 + cs), s2(y0 + cs), 1.4, &ink);
            }
        }
    }
    // plate furniture
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.1, &solid_a(pal.muted, 0.7));
    corner_ticks(&mut pm, pal, 8.0, 6.0, 0.8);
    // accent: label the largest consensus regions at their centroids
    let mut label = vec![-1i32; n * n];
    let mut regions: Vec<(usize, f32, f32)> = Vec::new();
    for y in 0..n {
        for x in 0..n {
            if a[y * n + x] == 0 || label[y * n + x] >= 0 {
                continue;
            }
            let id = regions.len() as i32;
            let mut stack = vec![(x, y)];
            label[y * n + x] = id;
            let (mut sz, mut sx, mut sy) = (0usize, 0f32, 0f32);
            while let Some((cx, cy)) = stack.pop() {
                sz += 1;
                sx += cx as f32;
                sy += cy as f32;
                for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                    let xx = cx as i64 + dx;
                    let yy = cy as i64 + dy;
                    if xx < 0 || yy < 0 || xx >= n as i64 || yy >= n as i64 {
                        continue;
                    }
                    let i = yy as usize * n + xx as usize;
                    if label[i] < 0 && a[i] == 1 {
                        label[i] = id;
                        stack.push((xx as usize, yy as usize));
                    }
                }
            }
            regions.push((sz, sx / sz as f32, sy / sz as f32));
        }
    }
    regions.sort_by(|u, v| v.0.cmp(&u.0));
    let acc = solid(pal.accent);
    for k in 0..regions.len().min(2) {
        let (_, cx, cy) = regions[k];
        let px = M + cx * cs + cs / 2.0;
        let py = M + cy * cs + cs / 2.0;
        stroke_circle(&mut pm, s2(px), s2(py), s2(cs * 0.85), 1.8, &acc);
        fill_circle(&mut pm, s2(px), s2(py), s2(2.2), &acc);
    }
    pm
}

// ------------------------------------------------------------------
// 2. grid_life — LIFE SPACETIME - GOSPER GLIDER GUN
//
// A Conway Life universe photographed with the shutter open: every
// generation is accumulated into an exposure field (still lifes burn
// black, blinkers smoulder, gliders leave diagonal streaks). A Gosper
// glider gun sits at the top firing into a random soup band below;
// the gun itself is the accent.

const GUN: [(i64, i64); 36] = [
    (24, 0),
    (22, 1), (24, 1),
    (12, 2), (13, 2), (20, 2), (21, 2), (34, 2), (35, 2),
    (11, 3), (15, 3), (20, 3), (21, 3), (34, 3), (35, 3),
    (0, 4), (1, 4), (10, 4), (16, 4), (20, 4), (21, 4),
    (0, 5), (1, 5), (10, 5), (14, 5), (16, 5), (17, 5), (22, 5), (24, 5),
    (10, 6), (16, 6), (24, 6),
    (11, 7), (15, 7),
    (12, 8), (13, 8),
];

fn life(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let w = 92usize;
    let h = 112usize;
    let gens = 260usize;
    let mut cur = vec![0u8; w * h];
    let mut next = vec![0u8; w * h];
    // soup band across the lower part of the universe
    let band_top = (h as f64 * rng.uniform(0.55, 0.65)) as usize;
    let soup_p = rng.uniform(0.26, 0.34);
    for y in band_top..h {
        for x in 0..w {
            if rng.bernoulli(soup_p) {
                cur[y * w + x] = 1;
            }
        }
    }
    // the gun, aimed down-right into the soup
    let gx = rng.int(4, 14) as i64;
    let gy = rng.int(2, 5) as i64;
    for &(dx, dy) in GUN.iter() {
        let x = (gx + dx) as usize;
        let y = (gy + dy) as usize;
        if x < w && y < h {
            cur[y * w + x] = 1;
        }
    }
    let mut expo = vec![0f32; w * h];
    for _g in 0..gens {
        for y in 0..h {
            for x in 0..w {
                let mut c = 0u8;
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let xx = x as i64 + dx;
                        let yy = y as i64 + dy;
                        if xx >= 0 && yy >= 0 && xx < w as i64 && yy < h as i64 {
                            c += cur[(yy * w as i64 + xx) as usize];
                        }
                    }
                }
                let alive = cur[y * w + x] == 1;
                next[y * w + x] = ((alive && (c == 2 || c == 3)) || (!alive && c == 3)) as u8;
            }
        }
        std::mem::swap(&mut cur, &mut next);
        for i in 0..w * h {
            if cur[i] == 1 {
                expo[i] += 1.0;
            }
        }
    }
    let mut pm = art_pixmap();
    let cw = PLATE / w as f32;
    let chh = PLATE / h as f32;
    for y in 0..h {
        for x in 0..w {
            let e = expo[y * w + x];
            if e <= 0.0 {
                continue;
            }
            let a = 0.14 + 0.72 * (1.0 - (-e / 45.0).exp());
            // long-exposed cells read as pure ink; transients lean muted
            let tone = lerp(pal.ink, pal.muted, 0.65 * (-e / 80.0).exp() as f64);
            fill_rect(
                &mut pm,
                s2(M + x as f32 * cw + 0.3),
                s2(M + y as f32 * chh + 0.3),
                s2(cw - 0.6),
                s2(chh - 0.6),
                &solid_a(tone, a),
            );
        }
    }
    // the gun, burning in accent
    let acc = solid(pal.accent);
    for &(dx, dy) in GUN.iter() {
        let x = (gx + dx) as usize;
        let y = (gy + dy) as usize;
        if x < w && y < h && cur[y * w + x] == 1 {
            fill_rect(
                &mut pm,
                s2(M + x as f32 * cw + 0.3),
                s2(M + y as f32 * chh + 0.3),
                s2(cw - 0.6),
                s2(chh - 0.6),
                &acc,
            );
        }
    }
    // survey furniture: frame + generation ticks down the left margin
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.1, &solid_a(pal.muted, 0.6));
    let tick = solid_a(pal.muted, 0.75);
    for g in (0..gens).step_by(20) {
        let y = M + g as f32 / gens as f32 * PLATE;
        line(&mut pm, s2(M - 7.0), s2(y), s2(M - 1.0), s2(y), 1.1, &tick);
    }
    pm
}

// ------------------------------------------------------------------
// 3. grid_rule30 — RULE 30 SPACETIME - SINGLE SEED
//
// Elementary CA rule 30 grown from a single centre seed; the triangle
// spans the plate exactly (2R+1 columns for R generations). Mid-run
// "perturbation events" flip a cell and the wedge of divergence below
// them is marked with accent ticks and ruler lines.

fn rule30(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let rows = rng.int(26, 34) as usize;
    let cols = 2 * rows + 1;
    let mut row = vec![0u8; cols];
    row[cols / 2] = 1;
    let mut frames: Vec<Vec<u8>> = Vec::with_capacity(rows);
    // seeded perturbation events
    let nev = 1 + rng.below(3);
    let mut events: Vec<(usize, i64)> = Vec::new();
    for _ in 0..nev {
        events.push((rng.below(rows - 10) + 4, rng.int(-(rows as i64) / 2 + 2, rows as i64 / 2 - 2)));
    }
    for r in 0..rows {
        for (er, ec) in &events {
            if *er == r {
                let c = (cols as i64 / 2 + *ec).clamp(1, cols as i64 - 2) as usize;
                row[c] ^= 1;
            }
        }
        frames.push(row.clone());
        let mut next = vec![0u8; cols];
        for i in 0..cols {
            let l = if i > 0 { row[i - 1] } else { 0 };
            let c = row[i];
            let rr = if i + 1 < cols { row[i + 1] } else { 0 };
            next[i] = ((30u32 >> ((l << 2) | (c << 1) | rr)) & 1) as u8;
        }
        row = next;
    }
    let mut pm = art_pixmap();
    let cw = PLATE / cols as f32;
    let ch = PLATE / rows as f32;
    let ink = solid_a(pal.ink, 0.78);
    for (r, frame) in frames.iter().enumerate() {
        for (i, &v) in frame.iter().enumerate() {
            if v == 1 {
                fill_rect(
                    &mut pm,
                    s2(M + i as f32 * cw + 0.3),
                    s2(M + r as f32 * ch + 0.3),
                    s2(cw - 0.6),
                    s2(ch - 1.0),
                    &ink,
                );
            }
        }
    }
    // seed marker: accent tick above the first cell
    let acc = solid(pal.accent);
    fill_rect(
        &mut pm,
        s2(M + (cols / 2) as f32 * cw),
        s2(M - 5.0),
        s2(cw),
        s2(3.0),
        &acc,
    );
    // left ruler: ticks every 5 generations, long accent ticks at events
    let tick = solid_a(pal.muted, 0.8);
    for r in 0..rows {
        if r % 5 == 0 {
            let y = M + (r as f32 + 0.5) * ch;
            line(&mut pm, s2(M - 6.0), s2(y), s2(M - 1.0), s2(y), 1.0, &tick);
        }
    }
    for (er, _) in &events {
        let y = M + (*er as f32 + 0.5) * ch;
        line(&mut pm, s2(M - 11.0), s2(y), s2(M - 1.0), s2(y), 1.6, &acc);
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.1, &solid_a(pal.muted, 0.55));
    pm
}

// ------------------------------------------------------------------
// 4. grid_vichniac — VICHNIAC MAJORITY - DITHERED DECAY
//
// Vichniac's majority vote (self + 4 orthogonal neighbours) with
// annealed noise: the decaying dither freezes the coarsening and leaves
// a labyrinth of relic cells. Cells that never flipped once are inked
// solid; a few of those relics burn in accent.

fn vichniac(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = rng.int(46, 58) as usize;
    let steps = rng.int(18, 30) as usize;
    let eps0 = rng.uniform(0.05, 0.10);
    let mut a: Vec<u8> = (0..n * n).map(|_| rng.bernoulli(0.5) as u8).collect();
    let mut b = a.clone();
    let mut flips = vec![0u8; n * n];
    for s in 0..steps {
        let eps = eps0 * (1.0 - s as f64 / steps as f64).powf(1.4);
        for y in 0..n {
            for x in 0..n {
                let mut c = a[y * n + x];
                if y > 0 {
                    c += a[(y - 1) * n + x];
                }
                if y + 1 < n {
                    c += a[(y + 1) * n + x];
                }
                if x > 0 {
                    c += a[y * n + x - 1];
                }
                if x + 1 < n {
                    c += a[y * n + x + 1];
                }
                let mut v = (c >= 3) as u8;
                if rng.bernoulli(eps) {
                    v = 1 - v;
                }
                b[y * n + x] = v;
                if v != a[y * n + x] {
                    flips[y * n + x] += 1;
                }
            }
        }
        std::mem::swap(&mut a, &mut b);
    }
    let mut pm = art_pixmap();
    let cs = PLATE / n as f32;
    let tone = lerp(pal.ink, pal.muted, 0.18);
    let wash = solid_a(tone, 0.48);
    let relic = solid_a(pal.ink, 0.95);
    let mut relic_cells: Vec<usize> = Vec::new();
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            if a[i] == 0 {
                continue;
            }
            if flips[i] == 0 {
                fill_rect(
                    &mut pm,
                    s2(M + x as f32 * cs + 0.8),
                    s2(M + y as f32 * cs + 0.8),
                    s2(cs - 1.6),
                    s2(cs - 1.6),
                    &relic,
                );
                relic_cells.push(i);
            } else {
                fill_rect(
                    &mut pm,
                    s2(M + x as f32 * cs + 0.9),
                    s2(M + y as f32 * cs + 0.9),
                    s2(cs - 1.8),
                    s2(cs - 1.8),
                    &wash,
                );
            }
        }
    }
    // a few relics burn in accent
    if !relic_cells.is_empty() {
        let k = (2 + rng.below(4)).min(relic_cells.len());
        let picks = rng.sample_indices(relic_cells.len(), k);
        let acc = solid(pal.accent);
        for p in picks {
            let i = relic_cells[p];
            let (y, x) = (i / n, i % n);
            fill_rect(
                &mut pm,
                s2(M + x as f32 * cs + 0.5),
                s2(M + y as f32 * cs + 0.5),
                s2(cs - 1.0),
                s2(cs - 1.0),
                &acc,
            );
        }
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.1, &solid_a(pal.muted, 0.7));
    corner_ticks(&mut pm, pal, 8.0, 6.0, 0.8);
    pm
}

// ------------------------------------------------------------------
// 5. grid_turing_1d — 1D REACTION STRIPES - STRIP CA STACK
//
// Horizontal strata, each one a short stack of a different elementary
// CA (banding rules): some strata start from fresh noise, others
// inherit the last row of the stratum above so the "reaction"
// continues across the seam. Strata darken or lighten down the plate;
// every seam is ruled off.

fn turing_1d(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let cols = 40 + rng.below(11);
    let bands = 6 + rng.below(4);
    let rows: Vec<usize> = (0..bands).map(|_| 4 + rng.below(3)).collect();
    let total: usize = rows.iter().sum();
    let cw = PLATE / cols as f32;
    let chh = PLATE / total as f32;
    let rules: [u32; 15] = [30, 45, 60, 90, 105, 106, 110, 124, 150, 165, 73, 89, 101, 135, 57];
    let mut row: Vec<u8> = (0..cols).map(|_| rng.bernoulli(0.5) as u8).collect();
    let mut pm = art_pixmap();
    let dark_down = rng.bernoulli(0.5);
    let mut r_i = 0usize;
    for b in 0..bands {
        let rule = if b == 0 { 30 } else { rules[rng.below(rules.len())] };
        if b > 0 && rng.bernoulli(0.5) {
            for v in row.iter_mut() {
                *v = rng.bernoulli(0.5) as u8;
            }
        }
        let tb = b as f64 / (bands - 1).max(1) as f64;
        let tone = if dark_down {
            lerp(pal.ink, pal.muted, tb)
        } else {
            lerp(pal.muted, pal.ink, tb)
        };
        for r in 0..rows[b] {
            let alpha = if r == 0 { 0.85 } else { 0.52 };
            let paint = solid_a(tone, alpha);
            for i in 0..cols {
                if row[i] == 1 {
                    fill_rect(
                        &mut pm,
                        s2(M + i as f32 * cw + 0.35),
                        s2(M + r_i as f32 * chh + 0.4),
                        s2(cw - 0.7),
                        s2(chh - 0.9),
                        &paint,
                    );
                }
            }
            r_i += 1;
            let mut next = vec![0u8; cols];
            for i in 0..cols {
                let l = if i > 0 { row[i - 1] } else { 0 };
                let c = row[i];
                let rr = if i + 1 < cols { row[i + 1] } else { 0 };
                next[i] = ((rule >> ((l << 2) | (c << 1) | rr)) & 1) as u8;
            }
            row = next;
        }
        // seam ruling between strata
        if b + 1 < bands {
            let y = M + r_i as f32 * chh;
            let seam = solid_a(pal.muted, 0.65);
            line(&mut pm, s2(M), s2(y), s2(M + PLATE), s2(y), 1.0, &seam);
            line(&mut pm, s2(M - 6.0), s2(y), s2(M - 1.0), s2(y), 1.4, &seam);
            line(&mut pm, s2(M + PLATE + 1.0), s2(y), s2(M + PLATE + 6.0), s2(y), 1.4, &seam);
        }
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.1, &solid_a(pal.muted, 0.7));
    pm
}

// ------------------------------------------------------------------
// 6. grid_mosaic — ROMAN MOSAIC - TESSERA GRADIENT
//
// Hand-set tesserae: a jittered grid of stone tiles with grout gaps,
// tone-quantised over a dome (or fbm) field so the subject of the
// plate is the gradient itself. A few tesserae are missing (the
// restorer's gaps) and the brightest field cells fire in accent.

fn mosaic(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = 40 + rng.below(15);
    let cs = PLATE / n as f32;
    let fs = 72usize;
    let field = fbm(rng, fs, 3, 5);
    let cx0 = rng.uniform(0.28, 0.72);
    let cy0 = rng.uniform(0.28, 0.72);
    let radial = rng.bernoulli(0.6);
    let inset = rng.uniform_f32(0.9, 1.3);
    let levels = [0.10f32, 0.20, 0.32, 0.46, 0.62];
    let mut pm = art_pixmap();
    for y in 0..n {
        for x in 0..n {
            let fx = (x as f32 + 0.5) / n as f32 * fs as f32;
            let fy = (y as f32 + 0.5) / n as f32 * fs as f32;
            let f = sample_bilinear(&field, fs, fs, fx, fy) as f64;
            let dx = (x as f64 + 0.5) / n as f64 - cx0;
            let dy = (y as f64 + 0.5) / n as f64 - cy0;
            let d = (dx * dx + dy * dy).sqrt();
            let v = if radial {
                0.55 * (1.0 - d * 1.5).clamp(0.0, 1.0) + 0.45 * f
            } else {
                f
            };
            if rng.bernoulli(0.012) {
                continue; // missing tessera
            }
            let jx = rng.uniform_f32(-0.5, 0.5);
            let jy = rng.uniform_f32(-0.5, 0.5);
            let px = M + x as f32 * cs + inset + jx;
            let py = M + y as f32 * cs + inset + jy;
            let sz = cs - 2.0 * inset;
            if v > 0.93 && rng.bernoulli(0.6) {
                fill_rect(&mut pm, s2(px), s2(py), s2(sz), s2(sz), &solid(pal.accent));
            } else {
                let lv = ((v * 5.0).floor().clamp(0.0, 4.0)) as usize;
                fill_rect(
                    &mut pm,
                    s2(px),
                    s2(py),
                    s2(sz),
                    s2(sz),
                    &solid_a(pal.ink, levels[lv]),
                );
            }
        }
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.2, &solid_a(pal.muted, 0.7));
    corner_ticks(&mut pm, pal, 8.0, 6.0, 0.8);
    pm
}

// ------------------------------------------------------------------
// 7. grid_houndstooth — HOUNDSTOOTH - BROKEN TWILL
//
// The classic 4-and-4 broken twill: warp and weft striped 4 dark /
// 4 light, woven in a 2/2 twill so the checks break into teeth. A
// diagonal seam cuts the repeat: inside the band the twill inverts
// and burns in accent. Registration crosses mark the repeat corners.

fn houndstooth(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let reps = 5 + rng.below(4); // 8x8 repeats across
    let cell = PLATE / (reps * 8) as f32;
    let dark = lerp(pal.ink, pal.muted, 0.25);
    let wash = solid_a(dark, 0.72);
    let acc = solid(pal.accent);
    // diagonal seam band: |x - y - off| < w  (in cells)
    let off = rng.int(-(reps as i64) * 2, reps as i64 * 2);
    let bw = 2 + rng.below(3);
    let mut pm = art_pixmap();
    for y in 0..reps * 8 {
        for x in 0..reps * 8 {
            let warp_up = ((y as i64 - x as i64).rem_euclid(4)) < 2;
            let warp_dark = (x % 8) < 4;
            let weft_dark = (y % 8) < 4;
            let mut d = if warp_up { warp_dark } else { weft_dark };
            let in_seam = (x as i64 - y as i64 - off).abs() < bw as i64;
            if in_seam {
                d = !d;
            }
            if !d {
                continue;
            }
            let px = M + x as f32 * cell;
            let py = M + y as f32 * cell;
            if in_seam {
                fill_rect(&mut pm, s2(px + 0.3), s2(py + 0.3), s2(cell - 0.6), s2(cell - 0.6), &acc);
            } else {
                fill_rect(&mut pm, s2(px + 0.3), s2(py + 0.3), s2(cell - 0.6), s2(cell - 0.6), &wash);
            }
        }
    }
    // registration crosses at repeat corners
    let reg = solid_a(pal.ink, 0.85);
    for ry in 0..=reps {
        for rx in 0..=reps {
            let px = M + rx as f32 * 8.0 * cell;
            let py = M + ry as f32 * 8.0 * cell;
            let cl = cell * 1.2;
            line(&mut pm, s2(px - cl), s2(py), s2(px + cl), s2(py), 1.0, &reg);
            line(&mut pm, s2(px), s2(py - cl), s2(px), s2(py + cl), 1.0, &reg);
        }
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.2, &solid_a(pal.ink, 0.8));
    pm
}

// ------------------------------------------------------------------
// 8. grid_gingham — GINGHAM CHECK - DUAL TONE WEAVE
//
// Warp and weft stripe interference: single-covered cells wash light,
// doubly-covered cells dark; thread hairlines run through the cloth and
// a loose fringe hangs from the bottom selvedge.

fn gingham(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let sw = rng.uniform_f32(18.0, 30.0);
    let a_single = rng.uniform_f32(0.22, 0.28);
    let a_double = rng.uniform_f32(0.48, 0.58);
    let fringe_len = rng.uniform_f32(6.0, 14.0);
    let mut pm = art_pixmap();
    // thread hairlines (the weave)
    let thread = solid_a(pal.ink, 0.07);
    let mut x = M + sw * 0.5;
    while x < M + PLATE {
        line(&mut pm, s2(x), s2(M), s2(x), s2(M + PLATE), 0.8, &thread);
        x += 3.6;
    }
    let mut y = M + sw * 0.5;
    while y < M + PLATE {
        line(&mut pm, s2(M), s2(y), s2(M + PLATE), s2(y), 0.8, &thread);
        y += 3.6;
    }
    // stripe interference
    let mut y0 = M;
    let mut row_dark = false;
    while y0 < M + PLATE {
        let hh = sw.min(M + PLATE - y0);
        let mut x0 = M;
        let mut col_dark = false;
        while x0 < M + PLATE {
            let ww = sw.min(M + PLATE - x0);
            let a = if row_dark && col_dark {
                a_double
            } else if row_dark || col_dark {
                a_single
            } else {
                0.0
            };
            if a > 0.0 {
                fill_rect(&mut pm, s2(x0), s2(y0), s2(ww), s2(hh), &solid_a(pal.ink, a));
            }
            x0 += sw;
            col_dark = !col_dark;
        }
        y0 += sw;
        row_dark = !row_dark;
    }
    // selvedge: double rule top and bottom
    let edge = solid_a(pal.ink, 0.8);
    line(&mut pm, s2(M), s2(M - 3.0), s2(M + PLATE), s2(M - 3.0), 1.4, &edge);
    line(&mut pm, s2(M), s2(M + PLATE + 3.0), s2(M + PLATE), s2(M + PLATE + 3.0), 1.4, &edge);
    line(&mut pm, s2(M), s2(M), s2(M), s2(M + PLATE), 1.4, &edge);
    line(&mut pm, s2(M + PLATE), s2(M), s2(M + PLATE), s2(M + PLATE), 1.4, &edge);
    // fringe: one tassel per warp thread below the bottom selvedge
    let tassel = solid_a(pal.ink, 0.55);
    let mut k = 0;
    let mut fx = M;
    while fx < M + PLATE {
        let l = if k % 2 == 0 { fringe_len } else { fringe_len * 0.6 };
        line(
            &mut pm,
            s2(fx + 1.5),
            s2(M + PLATE + 5.0),
            s2(fx + 1.5),
            s2(M + PLATE + 5.0 + l + rng.uniform_f32(-1.5, 1.5)),
            2.4,
            &tassel,
        );
        fx += 3.0;
        k += 1;
    }
    pm
}

// ------------------------------------------------------------------
// 9. grid_penrose — PENROSE RHOMBS - DEFLATION TILES
//
// Penrose P3 rhombi via de Bruijn's pentagrid: five families of
// parallel lines, every crossing of two families dual to a thin or
// thick rhomb. Rhombs tone by type; vertices where five rhombi meet
// (the stars) are spotted in accent.

fn penrose(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let s = rng.uniform(30.0, 42.0); // rhomb edge, logical
    let rot = rng.uniform(0.0, std::f64::consts::TAU);
    let mut e: [(f64, f64); 5] = [(0.0, 0.0); 5];
    for (i, ev) in e.iter_mut().enumerate() {
        let a = rot + i as f64 * std::f64::consts::TAU / 5.0;
        *ev = (a.cos(), a.sin());
    }
    let gamma: [f64; 5] = [
        rng.uniform(0.0, 1.0),
        rng.uniform(0.0, 1.0),
        rng.uniform(0.0, 1.0),
        rng.uniform(0.0, 1.0),
        rng.uniform(0.0, 1.0),
    ];
    let r_max: i64 = 20;
    let cx = M + PLATE / 2.0;
    let cy = M + PLATE / 2.0;
    let mut rhombs: Vec<([(f64, f64); 4], bool)> = Vec::new(); // corners, is_thin
    for j in 0..5usize {
        for k in (j + 1)..5usize {
            let det = e[j].0 * e[k].1 - e[j].1 * e[k].0;
            if det.abs() < 1e-9 {
                continue;
            }
            for m in -r_max..=r_max {
                for n in -r_max..=r_max {
                    // intersection p of lines (j,m) and (k,n)
                    let rj = m as f64 + gamma[j];
                    let rk = n as f64 + gamma[k];
                    let px = (rj * e[k].1 - rk * e[j].1) / det;
                    let py = (rk * e[j].0 - rj * e[k].0) / det;
                    // dual vertex A = sum c_i e_i
                    let mut a = (0.0f64, 0.0f64);
                    let mut c = [0i64; 5];
                    for i in 0..5usize {
                        let ci = if i == j {
                            m
                        } else if i == k {
                            n
                        } else {
                            (px * e[i].0 + py * e[i].1 - gamma[i]).floor() as i64
                        };
                        c[i] = ci;
                        a.0 += ci as f64 * e[i].0;
                        a.1 += ci as f64 * e[i].1;
                    }
                    let (ax, ay) = (a.0 * s as f64 + cx as f64, a.1 * s as f64 + cy as f64);
                    let mut corners = [(ax, ay); 4];
                    corners[1] = (ax + e[j].0 as f64 * s as f64, ay + e[j].1 as f64 * s as f64);
                    corners[2] = (
                        ax + (e[j].0 + e[k].0) as f64 * s as f64,
                        ay + (e[j].1 + e[k].1) as f64 * s as f64,
                    );
                    corners[3] = (ax + e[k].0 as f64 * s as f64, ay + e[k].1 as f64 * s as f64);
                    // keep if it can touch the plate
                    let mut hit = false;
                    for cn in &corners {
                        if cn.0 > M as f64 - s as f64
                            && cn.0 < (M + PLATE) as f64 + s as f64
                            && cn.1 > M as f64 - s as f64
                            && cn.1 < (M + PLATE) as f64 + s as f64
                        {
                            hit = true;
                        }
                    }
                    if hit {
                        let dk = ((k + 5 - j) % 5) as i64;
                        let thin = dk == 2 || dk == 3;
                        rhombs.push((corners, thin));
                    }
                }
            }
        }
    }
    let mut pm = art_pixmap();
    // sort by y so overlaps render consistently
    rhombs.sort_by(|u, v| {
        (u.0[0].1 + u.0[2].1)
            .partial_cmp(&(v.0[0].1 + v.0[2].1))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let edge = solid_a(pal.ink, 0.5);
    for (corners, thin) in &rhombs {
        let pts: Vec<(f32, f32)> = corners.iter().map(|&(x, y)| (x as f32, y as f32)).collect();
        let alpha = if *thin { 0.26 } else { 0.13 };
        fill_poly(&mut pm, &pts, pal.ink, alpha as f32);
        polyline(&mut pm, &pts, 0.9, &edge);
    }
    // star clusters: vertices shared by >= 5 rhombi
    let mut verts: Vec<([i64; 5], (f64, f64))> = Vec::new();
    for j in 0..5usize {
        for k in (j + 1)..5usize {
            let det = e[j].0 * e[k].1 - e[j].1 * e[k].0;
            if det.abs() < 1e-9 {
                continue;
            }
            for m in -r_max..=r_max {
                for n in -r_max..=r_max {
                    let rj = m as f64 + gamma[j];
                    let rk = n as f64 + gamma[k];
                    let px = (rj * e[k].1 - rk * e[j].1) / det;
                    let py = (rk * e[j].0 - rj * e[k].0) / det;
                    let mut a = (0.0f64, 0.0f64);
                    let mut c = [0i64; 5];
                    for i in 0..5usize {
                        let ci = if i == j {
                            m
                        } else if i == k {
                            n
                        } else {
                            (px * e[i].0 + py * e[i].1 - gamma[i]).floor() as i64
                        };
                        c[i] = ci;
                        a.0 += ci as f64 * e[i].0;
                        a.1 += ci as f64 * e[i].1;
                    }
                    verts.push((c, a));
                }
            }
        }
    }
    verts.sort_by(|u, v| u.0.cmp(&v.0));
    let acc = solid(pal.accent);
    let mut i = 0;
    while i < verts.len() {
        let mut j = i + 1;
        while j < verts.len() && verts[j].0 == verts[i].0 {
            j += 1;
        }
        if j - i >= 5 {
            let (vx, vy) = verts[i].1;
            let px = vx * s as f64 + cx as f64;
            let py = vy * s as f64 + cy as f64;
            if px > M as f64 && px < (M + PLATE) as f64 && py > M as f64 && py < (M + PLATE) as f64 {
                fill_circle(&mut pm, px as f32, py as f32, 3.4, &acc);
                stroke_circle(&mut pm, px as f32, py as f32, 7.5, 1.3, &acc);
            }
        }
        i = j;
    }
    // mat the tiling to the plate: clear the margins back to paper so
    // the rhombi crop cleanly at the plate edge
    let paper = solid(pal.paper);
    fill_rect(&mut pm, 0.0, 0.0, s2(M), s2(ART), &paper);
    fill_rect(&mut pm, s2(M + PLATE), 0.0, s2(M), s2(ART), &paper);
    fill_rect(&mut pm, 0.0, 0.0, s2(ART), s2(M), &paper);
    fill_rect(&mut pm, 0.0, s2(M + PLATE), s2(ART), s2(M), &paper);
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.2, &solid_a(pal.ink, 0.9));
    pm
}

// ------------------------------------------------------------------
// 10. grid_nubian_weave — NUBIAN WEAVE - STRIP CLOTH
//
// Horizontal cloth strips sewn edge to edge, each woven with its own
// geometric pick pattern (zigzag, key, diamonds, checks...) in two or
// three tones; a slipped pick shifts a row here and there, and the
// weft hairlines run through everything. One strip sings in accent.

fn nubian_weave(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let nstrips = 6 + rng.below(4);
    let accent_strip = rng.below(nstrips);
    let mut pm = art_pixmap();
    // strip heights
    let mut heights: Vec<f32> = Vec::new();
    let mut total = 0.0f32;
    for _ in 0..nstrips {
        let h = rng.uniform_f32(48.0, 92.0);
        heights.push(h);
        total += h;
    }
    let scale = PLATE / total;
    let edge = solid_a(pal.ink, 0.85);
    let t0 = lerp(pal.ink, pal.muted, 0.0);
    let t1 = lerp(pal.ink, pal.muted, 0.55);
    let t2 = lerp(pal.ink, pal.muted, 0.8);
    let mut y0 = M;
    for (si, &h0) in heights.iter().enumerate() {
        let h = h0 * scale;
        let y1 = y0 + h;
        let tone_a = t0;
        let tone_b = if si == accent_strip { pal.accent } else { t1 };
        let tone_c = if si == accent_strip { lerp(pal.accent, pal.ink, 0.45) } else { t2 };
        // motif pitch
        let m = rng.uniform_f32(13.0, 20.0);
        let motif = rng.below(8);
        let slip = rng.bernoulli(0.7);
        let mut x = M;
        let mut idx = 0usize;
        while x < M + PLATE {
            let w = m.min(M + PLATE - x);
            let mut ox = x;
            if slip && (idx == heights.len() + rng.below(9)) {
                ox = x + m * 0.5;
            }
            draw_pick(&mut pm, ox, y0, w, h, motif, tone_a, tone_b, tone_c, idx);
            x += m;
            idx += 1;
        }
        // weft hairlines through the strip
        let weft = solid_a(pal.ink, 0.06);
        let mut wy = y0 + h * 0.5;
        while wy < y1 {
            line(&mut pm, s2(M), s2(wy), s2(M + PLATE), s2(wy), 0.7, &weft);
            wy += 3.4;
        }
        // seam
        line(&mut pm, s2(M), s2(y1), s2(M + PLATE), s2(y1), 1.2, &edge);
        y0 = y1;
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.3, &solid(pal.ink));
    pm
}

/// Draw one pick (motif cell) of the strip cloth.
fn draw_pick(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    motif: usize,
    a: Rgb,
    b: Rgb,
    c: Rgb,
    idx: usize,
) {
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    let pa = solid(a);
    let pb = solid(b);
    let pc = solid(c);
    match motif {
        0 => {
            // triangles up/down
            let up = idx % 2 == 0;
            let pts: Vec<(f32, f32)> = if up {
                vec![(x, y + h), (x + w, y + h), (cx, y)]
            } else {
                vec![(x, y), (x + w, y), (cx, y + h)]
            };
            fill_poly(pm, &pts, b, 0.85);
        }
        1 => {
            // diamonds with offset dots
            let pts: Vec<(f32, f32)> = vec![(cx, y), (x + w, cy), (cx, y + h), (x, cy)];
            fill_poly(pm, &pts, b, 0.8);
            fill_circle(pm, x + w * 0.15, cy, w * 0.07, &pc);
            fill_circle(pm, x + w * 0.85, cy, w * 0.07, &pc);
        }
        2 => {
            // checker 2x2
            fill_rect(pm, s2(x), s2(y), s2(w / 2.0), s2(h / 2.0), &pb);
            fill_rect(pm, s2(x + w / 2.0), s2(y + h / 2.0), s2(w / 2.0), s2(h / 2.0), &pb);
        }
        3 => {
            // greek key (stepped spiral)
            let t = w * 0.22;
            let pts: Vec<(f32, f32)> = vec![
                (x + t, y + h * 0.15),
                (x + w - t, y + h * 0.15),
                (x + w - t, y + h * 0.85),
                (x + t * 2.4, y + h * 0.85),
                (x + t * 2.4, y + h * 0.45),
                (x + w - t * 2.4, y + h * 0.45),
                (x + w - t * 2.4, y + h * 0.32),
            ];
            polyline(pm, &pts, t * 0.5, &solid(b));
        }
        4 => {
            // zigzag band
            let half = h / 2.0;
            let up = idx % 2 == 0;
            let pts: Vec<(f32, f32)> = if up {
                vec![(x, y + half), (cx, y), (x + w, y + half)]
            } else {
                vec![(x, y + half), (cx, y + h), (x + w, y + half)]
            };
            polyline(pm, &pts, w * 0.22, &solid(b));
        }
        5 => {
            // dots alternating height
            let dy = if idx % 2 == 0 { -h * 0.18 } else { h * 0.18 };
            fill_circle(pm, cx, cy + dy, w * 0.26, &pb);
        }
        6 => {
            // vertical stripes pair
            fill_rect(pm, s2(x + w * 0.2), s2(y), s2(w * 0.22), s2(h), &pb);
            fill_rect(pm, s2(x + w * 0.58), s2(y), s2(w * 0.22), s2(h), &pc);
        }
        _ => {
            // hourglass
            let pts: Vec<(f32, f32)> = vec![(x, y), (x + w, y), (cx, cy)];
            fill_poly(pm, &pts, b, 0.8);
            let pts2: Vec<(f32, f32)> = vec![(x, y + h), (x + w, y + h), (cx, cy)];
            fill_poly(pm, &pts2, b, 0.8);
        }
    }
    let _ = pa;
}

// ------------------------------------------------------------------
// 11. grid_circuit — PCB TRACE - ROUTED GRID
//
// Octilinear routing on a drill grid: traces leave component pins,
// bend at 45 degrees, jump crossings with via rings and end in pads;
// the unconnected grid points show as faint drill dots. One power
// trace runs in accent.

fn circuit(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let g = 36usize;
    let pitch = PLATE / g as f32;
    let ctr = |i: usize| M + i as f32 * pitch + pitch / 2.0;
    let mut occ = vec![0u8; g * g]; // 0 free, 1 trace, 2 component
    // components: IC footprints
    let n_ic = 4 + rng.below(3);
    let mut ics: Vec<(usize, usize, usize, usize)> = Vec::new();
    let mut tries = 0;
    while ics.len() < n_ic && tries < 80 {
        tries += 1;
        let w = 3 + rng.below(4);
        let h = 3 + rng.below(3);
        let x = 2 + rng.below(g - w - 4);
        let y = 2 + rng.below(g - h - 4);
        let mut ok = true;
        for dy in -1i64..=(h as i64) {
            for dx in -1i64..=(w as i64) {
                let xx = x as i64 + dx;
                let yy = y as i64 + dy;
                if xx < 0 || yy < 0 || xx >= g as i64 || yy >= g as i64 {
                    continue;
                }
                if occ[(yy * g as i64 + xx) as usize] != 0 {
                    ok = false;
                }
            }
        }
        if ok {
            for dy in 0..h {
                for dx in 0..w {
                    occ[(y + dy) * g + x + dx] = 2;
                }
            }
            ics.push((x, y, w, h));
        }
    }
    let mut pm = art_pixmap();
    // drill grid
    let dot = solid_a(pal.muted, 0.75);
    for y in 0..g {
        for x in 0..g {
            fill_circle(&mut pm, s2(ctr(x)), s2(ctr(y)), s2(1.25), &dot);
        }
    }
    // routes
    let n_tr = 15 + rng.below(11);
    let mut best: Vec<(f32, f32)> = Vec::new(); // longest trace (accent)
    for _t in 0..n_tr {
        // start: a pin beside an IC, else a random free cell
        let (mut x, mut y): (i64, i64) = if !ics.is_empty() && rng.bernoulli(0.75) {
            let &(ix, iy, iw, ih) = rng.choose(&ics);
            let side = rng.below(4);
            let (px, py) = match side {
                0 => (ix as i64 + rng.below(iw) as i64, iy as i64 - 1),
                1 => (ix as i64 + rng.below(iw) as i64, (iy + ih) as i64),
                2 => (ix as i64 - 1, iy as i64 + rng.below(ih) as i64),
                _ => ((ix + iw) as i64, iy as i64 + rng.below(ih) as i64),
            };
            (px, py)
        } else {
            (rng.below(g) as i64, rng.below(g) as i64)
        };
        if x < 0 || y < 0 || x >= g as i64 || y >= g as i64 || occ[(y * g as i64 + x) as usize] == 2 {
            continue;
        }
        // target: another IC pin
        let &(tx0, ty0, tw, th) = rng.choose(&ics);
        let side = rng.below(4);
        let (tx, ty): (i64, i64) = match side {
            0 => (tx0 as i64 + rng.below(tw) as i64, ty0 as i64 - 1),
            1 => (tx0 as i64 + rng.below(tw) as i64, (ty0 + th) as i64),
            2 => (tx0 as i64 - 1, ty0 as i64 + rng.below(th) as i64),
            _ => ((tx0 + tw) as i64, ty0 as i64 + rng.below(th) as i64),
        };
        let mut path: Vec<(f32, f32)> = vec![(ctr(x as usize), ctr(y as usize))];
        let mut len = 0usize;
        for _step in 0..90 {
            if x == tx && y == ty {
                break;
            }
            let dx = (tx - x).signum();
            let dy = (ty - y).signum();
            // candidate moves: diagonal, then axes
            let mut cand: Vec<(i64, i64)> = Vec::new();
            if dx != 0 && dy != 0 && rng.bernoulli(0.35) {
                cand.push((dx, dy));
            }
            let prefer_x = if (tx - x).abs() > (ty - y).abs() {
                rng.bernoulli(0.75)
            } else {
                rng.bernoulli(0.25)
            };
            if dx != 0 && prefer_x {
                cand.push((dx, 0));
            }
            if dy != 0 {
                cand.push((0, dy));
            }
            if dx != 0 && !prefer_x {
                cand.push((dx, 0));
            }
            cand.push((0, 1));
            cand.push((0, -1));
            cand.push((1, 0));
            cand.push((-1, 0));
            let mut moved = false;
            for (mx, my) in &cand {
                let nx = x + *mx;
                let ny = y + *my;
                if nx < 1 || ny < 1 || nx >= g as i64 - 1 || ny >= g as i64 - 1 {
                    continue;
                }
                let cell = occ[(ny * g as i64 + nx) as usize];
                if cell == 2 {
                    continue;
                }
                if cell == 1 && !rng.bernoulli(0.22) {
                    continue; // mostly route around, occasionally jump
                }
                x = nx;
                y = ny;
                occ[(y * g as i64 + x) as usize] = 1;
                path.push((ctr(x as usize), ctr(y as usize)));
                len += 1;
                moved = true;
                break;
            }
            if !moved {
                break;
            }
        }
        if path.len() < 3 {
            continue;
        }
        if path.len() > best.len() {
            best = path.clone();
        }
        let _ = len;
        polyline(
            &mut pm,
            &path.iter().map(|&(a, b)| (s2(a), s2(b))).collect::<Vec<_>>(),
            s2(1.8),
            &solid_a(pal.ink, 0.9),
        );
        // pads at both ends
        let (ex, ey) = (path[0].0, path[0].1);
        let (lx, ly) = (path[path.len() - 1].0, path[path.len() - 1].1);
        let pad = solid(pal.ink);
        fill_circle(&mut pm, s2(ex), s2(ey), s2(3.2), &pad);
        stroke_circle(&mut pm, s2(ex), s2(ey), s2(5.6), 1.3, &pad);
        fill_circle(&mut pm, s2(lx), s2(ly), s2(3.2), &pad);
        stroke_circle(&mut pm, s2(lx), s2(ly), s2(5.6), 1.3, &pad);
    }
    // the power trace: longest routed trace redrawn in accent
    if best.len() >= 3 {
        polyline(
            &mut pm,
            &best.iter().map(|&(a, b)| (s2(a), s2(b))).collect::<Vec<_>>(),
            s2(3.2),
            &solid(pal.accent),
        );
        let (ex, ey) = best[0];
        let (lx, ly) = best[best.len() - 1];
        fill_circle(&mut pm, s2(ex), s2(ey), s2(4.2), &solid(pal.accent));
        fill_circle(&mut pm, s2(lx), s2(ly), s2(4.2), &solid(pal.accent));
    }
    // ICs on top
    let body = solid_a(pal.ink, 0.16);
    let frame = solid(pal.ink);
    for &(ix, iy, iw, ih) in &ics {
        let x0 = M + ix as f32 * pitch;
        let y0 = M + iy as f32 * pitch;
        let w0 = iw as f32 * pitch;
        let h0 = ih as f32 * pitch;
        fill_rect(&mut pm, s2(x0), s2(y0), s2(w0), s2(h0), &body);
        stroke_rect(&mut pm, s2(x0), s2(y0), s2(w0), s2(h0), s2(1.6), &frame);
        // pin 1 dot + pin ticks
        fill_circle(&mut pm, s2(x0 + pitch * 0.5), s2(y0 + pitch * 0.5), s2(1.8), &frame);
        for k in 0..iw {
            let cx = x0 + (k as f32 + 0.5) * pitch;
            fill_circle(&mut pm, s2(cx), s2(y0 - pitch * 0.5), s2(1.7), &frame);
            fill_circle(&mut pm, s2(cx), s2(y0 + h0 + pitch * 0.5), s2(1.7), &frame);
        }
        for k in 0..ih {
            let cy = y0 + (k as f32 + 0.5) * pitch;
            fill_circle(&mut pm, s2(x0 - pitch * 0.5), s2(cy), s2(1.7), &frame);
            fill_circle(&mut pm, s2(x0 + w0 + pitch * 0.5), s2(cy), s2(1.7), &frame);
        }
    }
    // corner fiducials
    let fid = solid_a(pal.ink, 0.8);
    for &(fx, fy) in &[(M + 12.0, M + 12.0), (M + PLATE - 12.0, M + 12.0), (M + PLATE - 12.0, M + PLATE - 12.0)] {
        stroke_circle(&mut pm, s2(fx), s2(fy), s2(5.0), 1.2, &fid);
        line(&mut pm, s2(fx - 7.0), s2(fy), s2(fx + 7.0), s2(fy), 1.0, &fid);
        line(&mut pm, s2(fx), s2(fy - 7.0), s2(fx), s2(fy + 7.0), 1.0, &fid);
    }
    pm
}

// ------------------------------------------------------------------
// 12. grid_led — LED MATRIX - SCROLLING GLYPH FIELD
//
// A dot-matrix panel: every pixel is an LED — unlit cells glow faintly,
// blobby pseudo-glyphs scroll leftward with motion smear, and the
// leading glyph burns in accent.

fn led(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let g = 26 + rng.below(7); // square panel
    let pitch = PLATE / g as f32;
    let r = pitch * 0.30;
    // build blobby glyphs (5x7)
    let nglyph = 3 + rng.below(4);
    let mut glyphs: Vec<Vec<(usize, usize)>> = Vec::new();
    for _ in 0..nglyph {
        let mut cells = vec![false; 35];
        for _try in 0..6 {
            let mut cx = 2i64;
            let mut cy = 3i64;
            let mut set = vec![false; 35];
            for _mv in 0..42 {
                set[(cy * 5 + cx) as usize] = true;
                let d = rng.below(4);
                let (dx, dy) = match d {
                    0 => (1i64, 0i64),
                    1 => (-1, 0),
                    2 => (0, 1),
                    _ => (0, -1),
                };
                cx = (cx + dx).clamp(0, 4);
                cy = (cy + dy).clamp(0, 6);
            }
            // smoothing pass: keep coherent blobs only
            let mut keep = vec![false; 35];
            let mut cnt = 0;
            for y in 0..7i64 {
                for x in 0..5i64 {
                    let mut nb = 0;
                    for ddy in -1i64..=1 {
                        for ddx in -1i64..=1 {
                            let xx = x + ddx;
                            let yy = y + ddy;
                            if xx >= 0 && yy >= 0 && xx < 5 && yy < 7 && set[(yy * 5 + xx) as usize] {
                                nb += 1;
                            }
                        }
                    }
                    let i = (y * 5 + x) as usize;
                    if set[i] && nb >= 2 || !set[i] && nb >= 5 {
                        keep[i] = true;
                        cnt += 1;
                    }
                }
            }
            if cnt >= 6 {
                cells = keep;
                break;
            }
        }
        glyphs.push((0..35).filter(|&i| cells[i]).map(|i| (i % 5, i / 5)).collect());
    }
    let mut pm = art_pixmap();
    let unlit = solid_a(pal.muted, 0.32);
    // unlit LED field
    for y in 0..g {
        for x in 0..g {
            let px = M + x as f32 * pitch + pitch / 2.0;
            let py = M + y as f32 * pitch + pitch / 2.0;
            fill_circle(&mut pm, s2(px), s2(py), s2(r), &unlit);
        }
    }
    // place glyphs across the middle band, scrolling left: smear trails to the right
    let row0 = 4 + rng.below(g / 4);
    let row_h = 7.min(g - row0 - 4);
    let band = row0..row0 + row_h;
    let mut xs: Vec<usize> = Vec::new();
    let first = 2 + rng.below(4);
    let gap = 2 + rng.below(3);
    let mut x = first;
    for _gi in 0..nglyph {
        xs.push(x);
        x += 5 + gap;
    }
    for (gi, glyph) in glyphs.iter().enumerate() {
        let gx = xs[gi];
        let color = if gi == 0 { pal.accent } else { pal.ink };
        // three smear passes: current, +0.45 pitch, +0.9 pitch behind (right)
        for (pass, alpha) in [(0.0f32, 0.95f32), (0.45, 0.34), (0.95, 0.13)] {
            let paint = solid_a(color, alpha);
            for &(cxx, cyy) in glyph {
                let x = gx + cxx;
                let y = row0 + cyy;
                if x >= g || !band.contains(&y) {
                    continue;
                }
                let px = M + x as f32 * pitch + pitch / 2.0 + pass * pitch;
                let py = M + y as f32 * pitch + pitch / 2.0;
                fill_circle(&mut pm, s2(px), s2(py), s2(r * 1.12), &paint);
            }
        }
    }
    // panel frame + scan ticks
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.2, &solid_a(pal.muted, 0.6));
    let tick = solid_a(pal.muted, 0.75);
    for k in 0..g {
        if k % 5 == 0 {
            let x = M + k as f32 * pitch;
            line(&mut pm, s2(x), s2(M - 6.0), s2(x), s2(M - 1.0), 1.0, &tick);
            line(&mut pm, s2(x), s2(M + PLATE + 1.0), s2(x), s2(M + PLATE + 6.0), 1.0, &tick);
        }
    }
    pm
}

// ------------------------------------------------------------------
// 13. grid_pixelsort — PIXEL SORT - ROW COLLAPSE
//
// The glitch language: horizontal row bands where segment runs have
// their lengths sorted into rank order — long collapsed bars sink to
// one side, fine dust to the other. One band collapses completely;
// one bar is the glitch accent.

fn pixelsort(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let bands = 7 + rng.below(5);
    let heights: Vec<f32> = (0..bands).map(|_| rng.uniform_f32(42.0, 78.0)).collect();
    let total: f32 = heights.iter().sum();
    let scale = PLATE / total;
    let collapsed_band = rng.below(bands);
    let mut pm = art_pixmap();
    let mut y0 = M;
    for b in 0..bands {
        let h = heights[b] * scale;
        let row_h = rng.uniform_f32(4.5, 8.5);
        let tone_b = lerp(pal.ink, pal.muted, rng.uniform(0.15, 0.85));
        let rows = ((h / row_h).floor() as usize).max(1);
        for r in 0..rows {
            if rng.bernoulli(0.14) {
                continue; // dropped row
            }
            let ry = y0 + r as f32 * (h / rows as f32);
            let rh = h / rows as f32 - 1.4;
            if b == collapsed_band {
                // full collapse: one long bar the width of the plate
                let paint = solid_a(tone_b, 0.9);
                fill_rect(&mut pm, s2(M), s2(ry), s2(PLATE), s2(rh), &paint);
                continue;
            }
            // segment lengths
            let mut lens: Vec<f32> = Vec::new();
            let mut x = 0f32;
            while x < PLATE {
                let l = if rng.bernoulli(0.16) {
                    rng.uniform_f32(46.0, 150.0)
                } else {
                    rng.uniform_f32(4.0, 26.0)
                };
                lens.push(l);
                x += l + rng.uniform_f32(3.0, 16.0);
            }
            if lens.is_empty() {
                continue;
            }
            // sort: ascending or descending (seeded per row)
            if rng.bernoulli(0.5) {
                lens.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            } else {
                lens.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
            }
            let n_seg = lens.len();
            let mut sx = M;
            let accent_seg = if rng.bernoulli(0.06) { rng.below(n_seg) } else { usize::MAX };
            for (i, &l) in lens.iter().enumerate() {
                let w = l.min(M + PLATE - sx);
                if w <= 0.5 {
                    break;
                }
                let t = i as f64 / n_seg as f64;
                let tone = lerp(tone_b, pal.muted, t * 0.8);
                let alpha = rng.uniform_f32(0.5, 0.85);
                if i == accent_seg {
                    fill_rect(&mut pm, s2(sx), s2(ry), s2(w), s2(rh), &solid(pal.accent));
                } else {
                    fill_rect(&mut pm, s2(sx), s2(ry), s2(w), s2(rh), &solid_a(tone, alpha));
                }
                sx += w + rng.uniform_f32(3.0, 16.0);
                if sx >= M + PLATE {
                    break;
                }
            }
        }
        y0 += h;
    }
    pm
}

// ------------------------------------------------------------------
// 14. grid_qr — DENSE CODE - MODULE FIELD
//
// A QR-like module field: three finder squares, timing lines, an
// alignment pattern, randomised data modules and two "message" runs
// hidden in the noise — one of them the accent. The quiet zone is
// ruled with a hairline.

fn qr(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = 29 + 2 * rng.below(3);
    let quiet = 2;
    let total = n + 2 * quiet;
    let cs = PLATE / total as f32;
    let mut m = vec![0u8; n * n]; // 0 off, 1 on, 2 accent, 3 on-light
    let mut res = vec![false; n * n];
    // finders
    let mut finder = |x0: usize, y0: usize| {
        for dy in 0..7usize {
            for dx in 0..7usize {
                let d = (dx as i64 - 3).abs().max((dy as i64 - 3).abs());
                let v = if d == 3 || d <= 1 { 1u8 } else { 0u8 };
                m[(y0 + dy) * n + x0 + dx] = v;
            }
        }
        // separator
        for dy in -1i64..8 {
            for dx in -1i64..8 {
                let xx = x0 as i64 + dx;
                let yy = y0 as i64 + dy;
                if xx >= 0 && yy >= 0 && xx < n as i64 && yy < n as i64 {
                    res[(yy * n as i64 + xx) as usize] = true;
                }
            }
        }
    };
    finder(0, 0);
    finder(n - 7, 0);
    finder(0, n - 7);
    // timing
    for i in 8..n - 8 {
        let v = if i % 2 == 0 { 1u8 } else { 0u8 };
        m[6 * n + i] = v;
        m[i * n + 6] = v;
        res[6 * n + i] = true;
        res[i * n + 6] = true;
    }
    // alignment 5x5 at (n-9, n-9)
    let ax0 = n - 9;
    for dy in 0..5usize {
        for dx in 0..5usize {
            let d = (dx as i64 - 2).abs().max((dy as i64 - 2).abs());
            let v = if d == 2 || d == 0 { 1u8 } else { 0u8 };
            m[(ax0 + dy) * n + ax0 + dx] = v;
            res[(ax0 + dy) * n + ax0 + dx] = true;
        }
    }
    // format strips (lighter modules)
    for i in 0..9 {
        for &(x, y) in &[(i, 8), (8, i), (n - 1 - i, 8), (8, n - 1 - i)] {
            let idx = y * n + x;
            if !res[idx] {
                m[idx] = if rng.bernoulli(0.5) { 3u8 } else { 0u8 };
                res[idx] = true;
            }
        }
    }
    // data
    for i in 0..n * n {
        if !res[i] {
            m[i] = rng.bernoulli(0.44) as u8;
        }
    }
    // hidden message runs
    let nruns = 2 + rng.below(2);
    let accent_run = rng.below(nruns);
    for r in 0..nruns {
        let row = 9 + rng.below(n - 14);
        let col = 8 + rng.below(n - 16);
        let len = 5 + rng.below(7);
        for k in 0..len {
            let idx = row * n + col + k;
            if col + k < n - 1 {
                m[idx] = if r == accent_run { 2u8 } else { 1u8 };
            }
        }
    }
    let mut pm = art_pixmap();
    let on = solid_a(pal.ink, 0.82);
    let light = solid_a(pal.ink, 0.5);
    let acc = solid(pal.accent);
    for y in 0..n {
        for x in 0..n {
            let v = m[y * n + x];
            if v == 0 {
                continue;
            }
            let px = M + (x + quiet) as f32 * cs + 0.4;
            let py = M + (y + quiet) as f32 * cs + 0.4;
            let sz = cs - 0.8;
            match v {
                2 => fill_rect(&mut pm, s2(px), s2(py), s2(sz), s2(sz), &acc),
                3 => fill_rect(&mut pm, s2(px), s2(py), s2(sz), s2(sz), &light),
                _ => fill_rect(&mut pm, s2(px), s2(py), s2(sz), s2(sz), &on),
            }
        }
    }
    // quiet zone ruling
    stroke_rect(
        &mut pm,
        s2(M),
        s2(M),
        s2(PLATE),
        s2(PLATE),
        1.1,
        &solid_a(pal.muted, 0.6),
    );
    pm
}

// ------------------------------------------------------------------
// 15. grid_hatch_patches — CROSSHATCH FIELD - ANGLE PATCHES
//
// Guillotine-partitioned patches, each hatched at its own angle and
// density, seams ruled in hairline; one patch hatches in accent, one
// patch is left bare paper (the reserve).

fn hatch_patches(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let target = 10 + rng.below(7);
    let mut rects: Vec<(f32, f32, f32, f32)> = vec![(M, M, PLATE, PLATE)];
    while rects.len() < target {
        rects.sort_by(|a, b| {
            (b.2 * b.3).partial_cmp(&(a.2 * a.3)).unwrap_or(std::cmp::Ordering::Equal)
        });
        let (x, y, w, h) = rects[0];
        let vert = w > h * 1.15;
        let horiz = h > w * 1.15;
        let vertical = if vert {
            true
        } else if horiz {
            false
        } else {
            rng.bernoulli(0.5)
        };
        let f = rng.uniform_f32(0.34, 0.66);
        if vertical {
            let xc = x + w * f;
            rects[0] = (x, y, xc - x, h);
            rects.push((xc, y, x + w - xc, h));
        } else {
            let yc = y + h * f;
            rects[0] = (x, y, w, yc - y);
            rects.push((x, yc, w, y + h - yc));
        }
    }
    let n = rects.len();
    let accent_patch = rng.below(n);
    let bare_patch = if n > 3 { rng.below(n) } else { usize::MAX };
    let mut pm = art_pixmap();
    for (i, &(x, y, w, h)) in rects.iter().enumerate() {
        if i == bare_patch {
            continue;
        }
        let angles = [0.0f32, 90.0, 45.0, 135.0, 30.0, 60.0, 120.0, 150.0];
        let weights = [3.0f64, 3.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0];
        let mut cum = Vec::new();
        let mut s = 0.0;
        for wgt in weights {
            s += wgt;
            cum.push(s);
        }
        let ang = angles[rng.weighted(&cum)].to_radians();
        let spacing = if i == accent_patch {
            rng.uniform_f32(4.0, 6.0)
        } else {
            rng.uniform_f32(5.5, 12.0)
        };
        let alpha = rng.uniform_f32(0.45, 0.85);
        let color = if i == accent_patch { pal.accent } else { pal.ink };
        let paint = solid_a(color, alpha);
        let cx = x + w / 2.0;
        let cy = y + h / 2.0;
        let diag = (w * w + h * h).sqrt();
        let (dx, dy) = (ang.cos(), ang.sin());
        let (nx, ny) = (-ang.sin(), ang.cos());
        let mut t = -diag / 2.0;
        while t <= diag / 2.0 {
            let px = cx + nx * t;
            let py = cy + ny * t;
            let ax = px - dx * (diag / 2.0 + 1.0);
            let ay = py - dy * (diag / 2.0 + 1.0);
            let bx = px + dx * (diag / 2.0 + 1.0);
            let by = py + dy * (diag / 2.0 + 1.0);
            if let Some((sx0, sy0, sx1, sy1)) = clip_seg_rect(ax, ay, bx, by, x, y, w, h) {
                line(&mut pm, s2(sx0), s2(sy0), s2(sx1), s2(sy1), 1.25, &paint);
            }
            t += spacing;
        }
    }
    // seams
    let seam = solid_a(pal.ink, 0.55);
    for &(x, y, w, h) in &rects {
        stroke_rect(&mut pm, s2(x), s2(y), s2(w), s2(h), 1.0, &seam);
    }
    pm
}

/// Liang-Barsky clip of segment to an axis-aligned rect.
fn clip_seg_rect(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    rx: f32,
    ry: f32,
    rw: f32,
    rh: f32,
) -> Option<(f32, f32, f32, f32)> {
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    let dx = x1 - x0;
    let dy = y1 - y0;
    let edges = [
        (-dx, x0 - rx),
        (dx, rx + rw - x0),
        (-dy, y0 - ry),
        (dy, ry + rh - y0),
    ];
    for (p, q) in edges {
        if p.abs() < 1e-9 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                if r > t1 {
                    return None;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    return None;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }
    Some((
        x0 + dx * t0,
        y0 + dy * t0,
        x0 + dx * t1,
        y0 + dy * t1,
    ))
}

// ------------------------------------------------------------------
// 16. grid_brick — BRICK BOND - RUNNING COURSES
//
// Running courses of stretched bricks with per-course bond offsets,
// clinkers, one soldier course of verticals and mortar gaps showing
// the paper. One brick fires in accent.

fn brick(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let courses = 14 + rng.below(5);
    let ch = PLATE / courses as f32;
    let bw = rng.uniform_f32(56.0, 84.0);
    let mortar = rng.uniform_f32(2.6, 3.6);
    let soldier_course = rng.below(courses);
    let mut pm = art_pixmap();
    for c in 0..courses {
        let y = M + c as f32 * ch;
        if c == soldier_course {
            // soldier course: standing bricks
            let sw = bw * 0.42;
            let mut x = M;
            while x < M + PLATE {
                let w = sw.min(M + PLATE - x);
                let bx0 = (x + mortar / 2.0).max(M);
                let bx1 = (x + w - mortar / 2.0).min(M + PLATE);
                if bx1 - bx0 > 4.0 {
                    let t = rng.uniform(0.2, 0.7);
                    fill_rect(
                        &mut pm,
                        s2(bx0),
                        s2(y + mortar / 2.0),
                        s2(bx1 - bx0),
                        s2(ch - mortar),
                        &solid_a(lerp(pal.ink, pal.muted, t as f64), 0.55),
                    );
                }
                x += sw + mortar;
            }
            continue;
        }
        let bond = rng.below(3);
        let off = match bond {
            0 => 0.0,
            1 => bw * [0.25f32, 0.5, 0.75][rng.below(3)],
            _ => rng.uniform_f32(0.0, bw),
        };
        let mut x = M - off;
        while x < M + PLATE {
            let w = bw.min(M + PLATE - x);
            // clip the visible brick to the plate (cut bricks at the jambs)
            let bx0 = (x + mortar / 2.0).max(M);
            let bx1 = (x + w - mortar / 2.0).min(M + PLATE);
            if bx1 - bx0 > 4.0 {
                let t = rng.uniform(0.25, 0.8);
                let tone = lerp(pal.ink, pal.muted, t as f64);
                let (paint, ypad) = if rng.bernoulli(0.02) {
                    (solid(pal.accent), y + mortar / 2.0)
                } else if rng.bernoulli(0.08) {
                    // clinker: overburnt brick
                    (solid_a(pal.ink, 0.8), y + mortar / 2.0)
                } else {
                    (solid_a(tone, 0.5), y + mortar / 2.0)
                };
                fill_rect(
                    &mut pm,
                    s2(bx0),
                    s2(ypad),
                    s2(bx1 - bx0),
                    s2(ch - mortar),
                    &paint,
                );
            }
            x += bw + mortar;
        }
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.3, &solid(pal.ink));
    pm
}

// ------------------------------------------------------------------
// 17. grid_hex — HEX AUTOMATA - HONEYCOMB LIFE
//
// A hexagonal majority automaton on a honeycomb board: cells vote
// with their six neighbours until the comb settles into two-tone
// blobs. Every cell keeps its honeycomb outline; the queen cell at
// the centre and her ring burn in accent.

fn hex_aut(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    const SQRT_3: f32 = 1.732_050_8;
    let r: i64 = 14 + rng.below(4) as i64; // board radius in cells
    // axial cells with |q|,|r|,|q+r| <= R
    let mut cells: Vec<(i64, i64)> = Vec::new();
    for q in -r..=r {
        for st in -r..=r {
            if q.abs().max(st.abs()).max((q + st).abs()) <= r {
                cells.push((q, st));
            }
        }
    }
    let n = cells.len();
    let lookup = |q: i64, st: i64| -> Option<usize> {
        if q.abs() > r || st.abs() > r || (q + st).abs() > r {
            return None;
        }
        cells.iter().position(|&(a, b)| a == q && b == st)
    };
    let p0 = rng.uniform(0.42, 0.58);
    let mut a: Vec<u8> = (0..n).map(|_| rng.bernoulli(p0) as u8).collect();
    let steps = 8 + rng.below(6);
    let mut b = a.clone();
    for s in 0..steps {
        let eps = 0.06 * (1.0 - s as f64 / steps as f64);
        let mut changed = false;
        for i in 0..n {
            let (q, st) = cells[i];
            let mut c = a[i];
            for (dq, ds) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)] {
                if let Some(j) = lookup(q + dq, st + ds) {
                    c += a[j];
                }
            }
            let mut v = (c >= 4) as u8;
            if rng.bernoulli(eps) {
                v = 1 - v;
            }
            b[i] = v;
            if v != a[i] {
                changed = true;
            }
        }
        std::mem::swap(&mut a, &mut b);
        if !changed {
            break;
        }
    }
    // geometry: pointy-top hexes
    let s = (PLATE * 0.98) / (SQRT_3 * (2.0 * r as f32 + 1.0));
    let cx = M + PLATE / 2.0;
    let cy = M + PLATE / 2.0;
    let to_px = |q: i64, st: i64| -> (f32, f32) {
        let x = s * SQRT_3 * (q as f32 + st as f32 / 2.0);
        let y = s * 1.5 * st as f32;
        (cx + x, cy + y)
    };
    let mut pm = art_pixmap();
    let grid = solid_a(pal.muted, 0.28);
    let hexof = |(px, py): (f32, f32)| -> Vec<(f32, f32)> {
        (0..6)
            .map(|k| {
                let ang = std::f32::consts::PI / 6.0 + k as f32 * std::f32::consts::FRAC_PI_3;
                (px + ang.cos() * s, py + ang.sin() * s)
            })
            .collect()
    };
    for i in 0..n {
        let (q, st) = cells[i];
        let pts = hexof(to_px(q, st));
        if a[i] == 1 {
            fill_poly(&mut pm, &pts, pal.ink, 0.62);
        }
        polyline(&mut pm, &pts, 0.8, &grid);
    }
    // queen cell: the centre hexagon and her six neighbours, in accent
    if lookup(0, 0).is_some() {
        let pts = hexof(to_px(0, 0));
        fill_poly(&mut pm, &pts, pal.accent, 0.95);
        for (dq, ds) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)] {
            if lookup(dq, ds).is_some() {
                let pts = hexof(to_px(dq, ds));
                polyline(&mut pm, &pts, 1.6, &solid(pal.accent));
            }
        }
    }
    pm
}

// ------------------------------------------------------------------
// 18. grid_tri — TRIANGULATION - DELAUNAY MESH
//
// Delaunay triangulation of a jittered lattice (a few nodes removed
// to open spans), faces toned by triangle quality — skinny faces go
// dark, equilateral faces stay light — with hairline mesh edges and
// the very worst faces outlined in accent.

fn tri(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let g = 12 + rng.below(4);
    let pitch = PLATE as f64 / g as f64;
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for j in 0..=g {
        for i in 0..=g {
            let edge = i == 0 || j == 0 || i == g || j == g;
            let jx = if edge { 0.0 } else { rng.uniform(-0.32, 0.32) };
            let jy = if edge { 0.0 } else { rng.uniform(-0.32, 0.32) };
            pts.push((
                M as f64 + i as f64 * pitch + jx * pitch,
                M as f64 + j as f64 * pitch + jy * pitch,
            ));
        }
    }
    // remove a few interior nodes (opens skinny spans)
    let n_remove = 2 + rng.below(4);
    for _ in 0..n_remove {
        let i = (1 + rng.below(g - 1)) * (g + 1) + (1 + rng.below(g - 1));
        if i < pts.len() {
            pts.remove(i);
        }
    }
    let tris = delaunay(&pts);
    let mut pm = art_pixmap();
    let mut faces: Vec<(f32, f32, f32)> = Vec::new(); // quality, cx, cy
    for t in &tris {
        let (ax, ay) = pts[t.0];
        let (bx, by) = pts[t.1];
        let (cxx, cyy) = pts[t.2];
        let ab = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
        let bc = ((cxx - bx).powi(2) + (cyy - by).powi(2)).sqrt();
        let ca = ((ax - cxx).powi(2) + (ay - cyy).powi(2)).sqrt();
        if ab < 1e-6 || bc < 1e-6 || ca < 1e-6 {
            continue;
        }
        // angles by law of cosines
        let ang = |o: f64, p: f64, q: f64| -> f64 {
            ((p * p + q * q - o * o) / (2.0 * p * q)).clamp(-1.0, 1.0).acos()
        };
        let a_op = ang(bc, ca, ab);
        let b_op = ang(ca, ab, bc);
        let c_op = ang(ab, bc, ca);
        let amin = a_op.min(b_op).min(c_op);
        let quality = (amin / (std::f64::consts::PI / 3.0)) as f32;
        let p = [(ax, ay), (bx, by), (cxx, cyy)];
        let cx = (p[0].0 + p[1].0 + p[2].0) / 3.0;
        let cy = (p[0].1 + p[1].1 + p[2].1) / 3.0;
        faces.push((quality, cx as f32, cy as f32));
        let dev: Vec<(f32, f32)> = p.iter().map(|&(x, y)| (x as f32, y as f32)).collect();
        // skinny faces dark and dense, good faces light and thin
        let tone = lerp(pal.ink, pal.muted, (0.08 + 0.84 * quality as f64).min(1.0));
        fill_poly(&mut pm, &dev, tone, 0.34 + 0.34 * quality);
    }
    // mesh edges
    let edge = solid_a(pal.ink, 0.6);
    for t in &tris {
        let (ax, ay) = pts[t.0];
        let (bx, by) = pts[t.1];
        let (cxx, cyy) = pts[t.2];
        let dev: Vec<(f32, f32)> = [(ax, ay), (bx, by), (cxx, cyy), (ax, ay)]
            .iter()
            .map(|&(x, y)| (x as f32, y as f32))
            .collect();
        polyline(&mut pm, &dev, 1.0, &edge);
    }
    // worst faces outlined in accent
    let mut by_q = faces.clone();
    by_q.sort_by(|u, v| u.0.partial_cmp(&v.0).unwrap_or(std::cmp::Ordering::Equal));
    let acc = solid(pal.accent);
    let n_acc = 3 + rng.below(3);
    for k in 0..n_acc.min(by_q.len()) {
        let (_, qx, qy) = by_q[k];
        stroke_circle(&mut pm, s2(qx), s2(qy), s2(6.0), 1.4, &acc);
    }
    // nodes
    let node = solid_a(pal.ink, 0.7);
    for &(x, y) in &pts {
        fill_circle(&mut pm, s2(x as f32), s2(y as f32), s2(1.15), &node);
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.2, &solid_a(pal.muted, 0.7));
    pm
}

/// Bowyer-Watson Delaunay triangulation; returns vertex index triples.
fn delaunay(pts: &[(f64, f64)]) -> Vec<(usize, usize, usize)> {
    let n = pts.len();
    let big = 1e5;
    let mut p: Vec<(f64, f64)> = pts.to_vec();
    let s0 = p.len();
    p.push((-big, -big));
    let s1 = p.len();
    p.push((2.0 * big, -big));
    let s2 = p.len();
    p.push((0.0, 2.0 * big));
    let mut tris: Vec<(usize, usize, usize)> = vec![(s0, s1, s2)];
    let in_circum = |t: &(usize, usize, usize), q: (f64, f64), pts: &[(f64, f64)]| -> bool {
        let (ax, ay) = pts[t.0];
        let (bx, by) = pts[t.1];
        let (cxx, cyy) = pts[t.2];
        let d = 2.0 * (ax * (by - cyy) + bx * (cyy - ay) + cxx * (ay - by));
        if d.abs() < 1e-12 {
            return false;
        }
        let ux = ((ax * ax + ay * ay) * (by - cyy) + (bx * bx + by * by) * (cyy - ay)
            + (cxx * cxx + cyy * cyy) * (ay - by))
            / d;
        let uy = ((ax * ax + ay * ay) * (cxx - bx) + (bx * bx + by * by) * (ax - cxx)
            + (cxx * cxx + cyy * cyy) * (bx - ax))
            / d;
        let r2 = (ax - ux) * (ax - ux) + (ay - uy) * (ay - uy);
        let dq = (q.0 - ux) * (q.0 - ux) + (q.1 - uy) * (q.1 - uy);
        dq < r2
    };
    for i in 0..n {
        let q = p[i];
        let mut bad: Vec<usize> = Vec::new();
        for (ti, t) in tris.iter().enumerate() {
            if in_circum(t, q, &p) {
                bad.push(ti);
            }
        }
        if bad.is_empty() {
            continue;
        }
        // boundary edges of the cavity: those appearing once
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for &ti in &bad {
            let (a, b, c) = tris[ti];
            edges.push((a, b));
            edges.push((b, c));
            edges.push((c, a));
        }
        let mut boundary: Vec<(usize, usize)> = Vec::new();
        for e in &edges {
            let mut cnt = 0;
            for f in &edges {
                if (f.0 == e.0 && f.1 == e.1) || (f.0 == e.1 && f.1 == e.0) {
                    cnt += 1;
                }
            }
            if cnt == 1 {
                boundary.push(*e);
            }
        }
        let mut keep: Vec<(usize, usize, usize)> = Vec::new();
        for (ti, t) in tris.iter().enumerate() {
            if !bad.contains(&ti) {
                keep.push(*t);
            }
        }
        tris = keep;
        for (a, b) in boundary {
            tris.push((a, b, i));
        }
    }
    tris.retain(|t| t.0 < n && t.1 < n && t.2 < n);
    tris
}

// ------------------------------------------------------------------
// 19. grid_maze_tree — MAZE GENERATION - GROWING TREE
//
// Growing-tree perfect maze (mostly-newest-cell selection = long
// corridor character, with random branch picks), walls drawn as ruled
// runs, and the unique solution from the west gate to the east gate
// inked in accent.

fn maze_tree(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let cs = 26 + rng.below(5);
    let pitch = PLATE / cs as f32;
    let idx = |x: usize, y: usize| y * cs + x;
    let mut walls = vec![15u8; cs * cs]; // N=1 E=2 S=4 W=8
    let mut visited = vec![false; cs * cs];
    let start = (0, 6 + rng.below(cs - 12));
    let exit = (cs - 1, 6 + rng.below(cs - 12));
    let (sx, sy) = start;
    let (ex, ey) = exit;
    let mut active: Vec<usize> = vec![idx(sx, sy)];
    visited[idx(sx, sy)] = true;
    let newest_bias = rng.uniform(0.55, 0.92);
    while !active.is_empty() {
        let pick = if rng.bernoulli(newest_bias) {
            active.len() - 1
        } else {
            rng.below(active.len())
        };
        let cur = active[pick];
        let (x, y) = (cur % cs, cur / cs);
        // unvisited neighbours
        let mut nbs: Vec<(usize, u8)> = Vec::new();
        if y > 0 && !visited[idx(x, y - 1)] {
            nbs.push((idx(x, y - 1), 1));
        }
        if x + 1 < cs && !visited[idx(x + 1, y)] {
            nbs.push((idx(x + 1, y), 2));
        }
        if y + 1 < cs && !visited[idx(x, y + 1)] {
            nbs.push((idx(x, y + 1), 4));
        }
        if x > 0 && !visited[idx(x - 1, y)] {
            nbs.push((idx(x - 1, y), 8));
        }
        if nbs.is_empty() {
            active.swap_remove(pick);
            continue;
        }
        let (nxt, dir) = nbs[rng.below(nbs.len())];
        let opp = match dir {
            1 => 4u8,
            2 => 8,
            4 => 1,
            _ => 2,
        };
        walls[cur] &= !dir;
        walls[nxt] &= !opp;
        visited[nxt] = true;
        active.push(nxt);
    }
    // solve: BFS through knocked walls
    let mut prev = vec![usize::MAX; cs * cs];
    let mut queue = std::collections::VecDeque::new();
    let s0 = idx(sx, sy);
    let e0 = idx(ex, ey);
    queue.push_back(s0);
    prev[s0] = s0;
    while let Some(cur) = queue.pop_front() {
        if cur == e0 {
            break;
        }
        let (x, y) = (cur % cs, cur / cs);
        let mut step = |nxi: Option<usize>| {
            if let Some(nx) = nxi {
                if prev[nx] == usize::MAX {
                    prev[nx] = cur;
                    queue.push_back(nx);
                }
            }
        };
        if walls[cur] & 1 == 0 && y > 0 {
            step(Some(idx(x, y - 1)));
        }
        if walls[cur] & 2 == 0 && x + 1 < cs {
            step(Some(idx(x + 1, y)));
        }
        if walls[cur] & 4 == 0 && y + 1 < cs {
            step(Some(idx(x, y + 1)));
        }
        if walls[cur] & 8 == 0 && x > 0 {
            step(Some(idx(x - 1, y)));
        }
    }
    let mut path = vec![e0];
    let mut cur = e0;
    while cur != s0 {
        cur = prev[cur];
        path.push(cur);
    }
    let mut pm = art_pixmap();
    let wall = solid(pal.ink);
    // wall runs: horizontal walls (N walls) then vertical (W walls)
    for y in 0..cs {
        let mut x = 0;
        while x < cs {
            if walls[idx(x, y)] & 1 != 0 || y == 0 {
                let x0 = x;
                while x < cs && (walls[idx(x, y)] & 1 != 0 || y == 0) {
                    x += 1;
                }
                let yy = M + y as f32 * pitch;
                line(
                    &mut pm,
                    s2(M + x0 as f32 * pitch),
                    s2(yy),
                    s2(M + x as f32 * pitch),
                    s2(yy),
                    1.7,
                    &wall,
                );
            } else {
                x += 1;
            }
        }
    }
    for y in 0..cs {
        let mut x = 0;
        while x < cs {
            if walls[idx(x, y)] & 8 != 0 || x == 0 {
                let x0 = x;
                while x < cs && (walls[idx(x, y)] & 8 != 0 || x == 0) {
                    x += 1;
                }
                let xx = M + x0 as f32 * pitch;
                line(
                    &mut pm,
                    s2(xx),
                    s2(M + y as f32 * pitch),
                    s2(xx),
                    s2(M + (y + 1) as f32 * pitch),
                    1.7,
                    &wall,
                );
            } else {
                x += 1;
            }
        }
    }
    // outer boundary with gate gaps
    let yy0 = M;
    let yy1 = M + cs as f32 * pitch;
    let mut segs: Vec<(f32, f32, f32, f32)> = vec![
        (M, yy0, M + PLATE, yy0),                       // top
        (M + PLATE, yy0, M + PLATE, yy1),               // right
        (M, yy1, M + PLATE, yy1),                       // bottom
        (M, yy0, M, yy1),                               // left
    ];
    // west gate at start row, east gate at exit row
    let gy0 = M + sy as f32 * pitch;
    let gy1 = M + (sy + 1) as f32 * pitch;
    let gy2 = M + ey as f32 * pitch;
    let gy3 = M + (ey + 1) as f32 * pitch;
    segs[3] = (M, yy0, M, gy0);
    segs.push((M, gy1, M, yy1));
    segs[1] = (M + PLATE, yy0, M + PLATE, gy2);
    segs.push((M + PLATE, gy3, M + PLATE, yy1));
    for (a, b, c, d) in segs {
        line(&mut pm, s2(a), s2(b), s2(c), s2(d), 1.7, &wall);
    }
    // solution path
    let pts: Vec<(f32, f32)> = path
        .iter()
        .rev()
        .map(|&i| {
            let (x, y) = (i % cs, i / cs);
            (s2(M + (x as f32 + 0.5) * pitch), s2(M + (y as f32 + 0.5) * pitch))
        })
        .collect();
    polyline(&mut pm, &pts, s2(2.8), &solid(pal.accent));
    // gate markers
    let acc = solid(pal.accent);
    fill_circle(&mut pm, s2(M - 4.0), s2(M + (sy as f32 + 0.5) * pitch), s2(3.0), &acc);
    fill_circle(
        &mut pm,
        s2(M + PLATE + 4.0),
        s2(M + (ey as f32 + 0.5) * pitch),
        s2(3.0),
        &acc,
    );
    pm
}

// ------------------------------------------------------------------
// 20. grid_kufic — KUFIC SQUARES - INTERLACED BORDER
//
// Square interlace border bands (module bars alternating with diagonal
// steps, ruled off with double pinstripes) frame a stepped-square
// core; the centre medallion is the accent.

fn kufic(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mmod = rng.uniform_f32(12.0, 16.0);
    let gap = rng.uniform_f32(5.0, 8.0);
    let ink = solid_a(pal.ink, 0.9);
    let mut pm = art_pixmap();
    // two border bands, each 2 modules deep
    let mut bands: Vec<(f32, f32)> = Vec::new(); // (outer, inner) offsets from plate edge
    let b1o = M;
    let b1i = M + 2.0 * mmod;
    let b2o = b1i + gap;
    let b2i = b2o + 2.0 * mmod;
    bands.push((b1o, b1i));
    bands.push((b2o, b2i));
    for (bi, &(bo, bi_n)) in bands.iter().enumerate() {
        let depth = bi_n - bo;
        let step = 2.0 * mmod;
        let mut t = 0.0f32;
        let mut s = 0usize;
        // four sides of the band, drawn as horizontal top/bottom rails and vertical side rails
        // top rail
        while t < PLATE {
            let seg = step.min(PLATE - t);
            let bar = (s % 2 == 0) || seg < mmod * 1.2;
            if bar {
                // solid bar across both module rows
                fill_rect(&mut pm, s2(bo + t), s2(bo), s2(seg), s2(depth), &ink);
            } else {
                // interlace step: top row first half, bottom row second half
                fill_rect(
                    &mut pm,
                    s2(bo + t),
                    s2(bo),
                    s2(seg / 2.0),
                    s2(depth / 2.0),
                    &ink,
                );
                fill_rect(
                    &mut pm,
                    s2(bo + t + seg / 2.0),
                    s2(bo + depth / 2.0),
                    s2(seg / 2.0),
                    s2(depth / 2.0),
                    &ink,
                );
            }
            t += step;
            s += 1;
        }
        // bottom, left, right rails: same logic rotated
        t = 0.0;
        s = 0;
        while t < PLATE {
            let seg = step.min(PLATE - t);
            let bar = (s % 2 == 0) || seg < mmod * 1.2;
            let x = bo + t;
            let y = M + PLATE - bi_n;
            if bar {
                fill_rect(&mut pm, s2(x), s2(y), s2(seg), s2(depth), &ink);
            } else {
                fill_rect(&mut pm, s2(x), s2(y), s2(seg / 2.0), s2(depth / 2.0), &ink);
                fill_rect(
                    &mut pm,
                    s2(x + seg / 2.0),
                    s2(y + depth / 2.0),
                    s2(seg / 2.0),
                    s2(depth / 2.0),
                    &ink,
                );
            }
            t += step;
            s += 1;
        }
        t = 0.0;
        s = 0;
        while t < PLATE {
            let seg = step.min(PLATE - t);
            let bar = (s % 2 == 0) || seg < mmod * 1.2;
            let x = bo;
            let y = bo + t;
            if bar {
                fill_rect(&mut pm, s2(x), s2(y), s2(depth), s2(seg), &ink);
            } else {
                fill_rect(&mut pm, s2(x), s2(y), s2(depth / 2.0), s2(seg / 2.0), &ink);
                fill_rect(
                    &mut pm,
                    s2(x + depth / 2.0),
                    s2(y + seg / 2.0),
                    s2(depth / 2.0),
                    s2(seg / 2.0),
                    &ink,
                );
            }
            t += step;
            s += 1;
        }
        t = 0.0;
        s = 0;
        while t < PLATE {
            let seg = step.min(PLATE - t);
            let bar = (s % 2 == 0) || seg < mmod * 1.2;
            let x = M + PLATE - bi_n;
            let y = bo + t;
            if bar {
                fill_rect(&mut pm, s2(x), s2(y), s2(depth), s2(seg), &ink);
            } else {
                fill_rect(&mut pm, s2(x), s2(y), s2(depth / 2.0), s2(seg / 2.0), &ink);
                fill_rect(
                    &mut pm,
                    s2(x + depth / 2.0),
                    s2(y + seg / 2.0),
                    s2(depth / 2.0),
                    s2(seg / 2.0),
                    &ink,
                );
            }
            t += step;
            s += 1;
        }
        // corner blocks
        let d = depth;
        fill_rect(&mut pm, s2(bo), s2(bo), s2(d), s2(d), &ink);
        fill_rect(&mut pm, s2(M + PLATE - bi_n), s2(bo), s2(d), s2(d), &ink);
        fill_rect(&mut pm, s2(bo), s2(M + PLATE - bi_n), s2(d), s2(d), &ink);
        fill_rect(&mut pm, s2(M + PLATE - bi_n), s2(M + PLATE - bi_n), s2(d), s2(d), &ink);
        // pinstripes on band boundaries
        let pin = solid_a(pal.muted, 0.8);
        stroke_rect(&mut pm, s2(bo - 0.8), s2(bo - 0.8), s2(M + PLATE - bo + 1.6), s2(M + PLATE - bo + 1.6), 1.0, &pin);
        stroke_rect(&mut pm, s2(bi_n + 0.8), s2(bi_n + 0.8), s2(M + PLATE - bi_n - 1.6), s2(M + PLATE - bi_n - 1.6), 1.0, &pin);
        let _ = bi;
    }
    // stepped core: concentric stepped squares with corner notches
    let core = b2i + gap;
    let core_end = M + PLATE - core;
    let nlev = 3 + rng.below(3);
    let step_h = (core_end - core) / (2.0 * nlev as f32);
    for l in 0..nlev {
        let inset = l as f32 * step_h;
        let x0 = core + inset;
        let y0 = core + inset;
        let x1 = core_end - inset;
        let y1 = core_end - inset;
        let w = x1 - x0;
        stroke_rect(&mut pm, s2(x0), s2(y0), s2(w), s2(w), s2(2.2), &solid(pal.ink));
        // corner steps
        let st = step_h * 0.55;
        let cline = solid(pal.ink);
        for &(cx, cy, dx, dy) in &[
            (x0, y0, 1.0, 1.0),
            (x1, y0, -1.0, 1.0),
            (x1, y1, -1.0, -1.0),
            (x0, y1, 1.0, -1.0),
        ] {
            line(&mut pm, s2(cx + dx * st), s2(cy), s2(cx), s2(cy), s2(2.2), &cline);
            line(&mut pm, s2(cx), s2(cy + dy * st), s2(cx), s2(cy), s2(2.2), &cline);
        }
    }
    // centre medallion
    let cmid = (core + core_end) / 2.0;
    let med = mmod * 1.6;
    fill_rect(&mut pm, s2(cmid - med), s2(cmid - med), s2(2.0 * med), s2(2.0 * med), &solid(pal.accent));
    stroke_rect(
        &mut pm,
        s2(cmid - med - 5.0),
        s2(cmid - med - 5.0),
        s2(2.0 * med + 10.0),
        s2(2.0 * med + 10.0),
        s2(1.4),
        &solid(pal.ink),
    );
    pm
}

// ------------------------------------------------------------------
// 21. grid_semicircle_courses — SEMICIRCLE TILES - ZIGZAG COURSE
//
// Courses of semicircle tiles, azulejo style: each course bulges all
// up, all down, or zigzags tile by tile; an all-up course against an
// all-down one locks into a row of circles. Tile tone washes across
// the courses, every arc keeps its hairline grout edge, one tile is
// the accent.

fn semicircle_courses(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let courses = 7 + rng.below(3); // 7..9
    let ch = PLATE / courses as f32;
    let tw = ch * rng.uniform_f32(0.94, 1.34); // tile width (radius = w/2)
    let grout = rng.uniform_f32(1.4, 2.4);
    let n_tiles = ((PLATE / tw).ceil() as usize).max(1);
    let acc_course = rng.below(courses);
    let acc_k = rng.below(n_tiles);
    let ramp = rng.uniform_f32(0.15, 0.6); // tone ramp across courses
    let mut pm = art_pixmap();
    for c in 0..courses {
        let pat = rng.below(3); // 0 all-up, 1 all-down, 2 zigzag
        let y = M + c as f32 * ch;
        let t = c as f32 / (courses - 1) as f32;
        let tone = lerp(pal.ink, pal.muted, (ramp + (1.0 - ramp) * t) as f64);
        let edge = solid_a(pal.ink, 0.75);
        let mut x = M;
        let mut k = 0usize;
        while x < M + PLATE {
            let w = tw.min(M + PLATE - x);
            if w > 3.0 {
                let r = (w / 2.0 - grout / 2.0).max(2.0);
                let cx = x + w / 2.0;
                let up = match pat {
                    0 => true,
                    1 => false,
                    _ => k % 2 == 0,
                };
                // flat side rides the course boundary
                let cy = if up { y + ch } else { y };
                let a0 = if up { std::f32::consts::PI } else { 0.0 };
                let pts: Vec<(f32, f32)> = (0..=20)
                    .map(|i| {
                        let ang = a0 + std::f32::consts::PI * i as f32 / 20.0;
                        (cx + ang.cos() * r, cy + ang.sin() * r)
                    })
                    .collect();
                if c == acc_course && k == acc_k {
                    fill_poly(&mut pm, &pts, pal.accent, 0.92);
                    polyline(&mut pm, &pts, 1.4, &solid(pal.accent));
                } else {
                    fill_poly(&mut pm, &pts, tone, 0.52);
                    polyline(&mut pm, &pts, 1.0, &edge);
                }
            }
            x += tw;
            k += 1;
        }
        // course boundary grout hairline
        line(
            &mut pm,
            s2(M),
            s2(y),
            s2(M + PLATE),
            s2(y),
            0.9,
            &solid_a(pal.muted, 0.4),
        );
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.3, &solid(pal.ink));
    pm
}

// ------------------------------------------------------------------
// 22. grid_plaid — MADRAS PLAID - OVERLAY STRIPES
//
// Two-scale crossed stripes: bold translucent warp and weft bands on a
// field of fine thread stripes. At every crossing a checker rule decides
// over/under — the under band is drawn with a gap so the weave notch
// reads — and each bold band carries flanking pinstripes. One warp band
// and one weft band are the accent pair.

struct PlaidBand {
    pos: f32, // centre
    w: f32,
    t: f64, // tone
}

fn plaid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let nb = 4 + rng.below(3); // bold bands per direction
    let nth = 7 + rng.below(7); // fine threads per direction
    let gen_bands = |rng: &mut Pcg64, n: usize| -> Vec<PlaidBand> {
        // slot partition: n bands, each centred in its slot, width a
        // fraction of the slot — never overlapping
        let cuts = rng.sample_indices(120, n);
        let mut cs: Vec<f32> = cuts.iter().map(|&c| c as f32 / 119.0).collect();
        cs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut out = Vec::new();
        for (i, &c) in cs.iter().enumerate() {
            let lo = if i == 0 { 0.0 } else { (c + cs[i - 1]) / 2.0 };
            let hi = if i + 1 < n { (c + cs[i + 1]) / 2.0 } else { 1.0 };
            let slot = (hi - lo) * PLATE;
            let w = slot * rng.uniform_f32(0.30, 0.62);
            out.push(PlaidBand {
                pos: M + lo * PLATE + (hi - lo) * PLATE / 2.0,
                w,
                t: rng.uniform(0.05, 0.75),
            });
        }
        out
    };
    let v = gen_bands(rng, nb);
    let h = gen_bands(rng, nb);
    let fine_v: Vec<PlaidBand> = (0..nth)
        .map(|_| PlaidBand {
            pos: rng.uniform_f32(M + 6.0, M + PLATE - 6.0),
            w: rng.uniform_f32(1.6, 4.4),
            t: rng.uniform(0.1, 0.8),
        })
        .collect();
    let fine_h: Vec<PlaidBand> = (0..nth)
        .map(|_| PlaidBand {
            pos: rng.uniform_f32(M + 6.0, M + PLATE - 6.0),
            w: rng.uniform_f32(1.6, 4.4),
            t: rng.uniform(0.1, 0.8),
        })
        .collect();
    let acc_v = rng.below(v.len());
    let acc_h = rng.below(h.len());
    let mut pm = art_pixmap();

    // fine threads first (they ride at the bottom of the weave)
    for b in &fine_v {
        let tone = lerp(pal.ink, pal.muted, b.t);
        fill_rect(
            &mut pm,
            s2(b.pos - b.w / 2.0),
            s2(M),
            s2(b.w),
            s2(PLATE),
            &solid_a(tone, 0.6),
        );
    }
    for b in &fine_h {
        let tone = lerp(pal.ink, pal.muted, b.t);
        fill_rect(
            &mut pm,
            s2(M),
            s2(b.pos - b.w / 2.0),
            s2(PLATE),
            s2(b.w),
            &solid_a(tone, 0.6),
        );
    }

    // bold bands with weave notches: under band breaks at each crossing
    let notch = 1.8;
    for (hi_, hb) in h.iter().enumerate() {
        let over_v: Vec<&PlaidBand> = v
            .iter()
            .filter(|vb| (vb.pos * 13.0 + hb.pos * 7.0 + hi_ as f32) as i64 % 2 == 0)
            .collect();
        // segment the horizontal band around crossings where warp is over
        let mut cuts: Vec<(f32, f32)> = over_v
            .iter()
            .map(|vb| (vb.pos - vb.w / 2.0 - notch, vb.pos + vb.w / 2.0 + notch))
            .collect();
        cuts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut segs: Vec<(f32, f32)> = Vec::new();
        let mut cur = M;
        for (a, b) in &cuts {
            if *a > cur {
                segs.push((cur, (*a).min(M + PLATE)));
            }
            cur = cur.max(*b);
        }
        if cur < M + PLATE {
            segs.push((cur, M + PLATE));
        }
        let is_acc = hi_ == acc_h;
        for (a, b) in &segs {
            if b - a < 1.0 {
                continue;
            }
            let (tone, alpha) = if is_acc {
                (pal.accent, 0.5)
            } else {
                (lerp(pal.ink, pal.muted, hb.t), 0.34)
            };
            fill_rect(
                &mut pm,
                s2(*a),
                s2(hb.pos - hb.w / 2.0),
                s2(b - a),
                s2(hb.w),
                &solid_a(tone, alpha),
            );
            // pinstripe pair flanking the band
            let pin = solid_a(if is_acc { pal.accent } else { lerp(pal.ink, pal.muted, hb.t) }, 0.85);
            for d in [-1.0f32, 1.0f32] {
                let yy = hb.pos + d * (hb.w / 2.0 + 2.6);
                line(&mut pm, s2(*a), s2(yy), s2(*b), s2(yy), 1.1, &pin);
            }
        }
    }
    for (vi_, vb) in v.iter().enumerate() {
        let over_h: Vec<&PlaidBand> = h
            .iter()
            .filter(|hb| (vb.pos * 13.0 + hb.pos * 7.0 + vi_ as f32) as i64 % 2 == 1)
            .collect();
        let mut cuts: Vec<(f32, f32)> = over_h
            .iter()
            .map(|hb| (hb.pos - hb.w / 2.0 - notch, hb.pos + hb.w / 2.0 + notch))
            .collect();
        cuts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut segs: Vec<(f32, f32)> = Vec::new();
        let mut cur = M;
        for (a, b) in &cuts {
            if *a > cur {
                segs.push((cur, (*a).min(M + PLATE)));
            }
            cur = cur.max(*b);
        }
        if cur < M + PLATE {
            segs.push((cur, M + PLATE));
        }
        let is_acc = vi_ == acc_v;
        for (a, b) in &segs {
            if b - a < 1.0 {
                continue;
            }
            let (tone, alpha) = if is_acc {
                (pal.accent, 0.5)
            } else {
                (lerp(pal.ink, pal.muted, vb.t), 0.34)
            };
            fill_rect(
                &mut pm,
                s2(vb.pos - vb.w / 2.0),
                s2(*a),
                s2(vb.w),
                s2(b - a),
                &solid_a(tone, alpha),
            );
            let pin = solid_a(if is_acc { pal.accent } else { lerp(pal.ink, pal.muted, vb.t) }, 0.85);
            for d in [-1.0f32, 1.0f32] {
                let xx = vb.pos + d * (vb.w / 2.0 + 2.6);
                line(&mut pm, s2(xx), s2(*a), s2(xx), s2(*b), 1.1, &pin);
            }
        }
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.2, &solid_a(pal.ink, 0.8));
    pm
}

// ------------------------------------------------------------------
// 23. grid_tartan_sett — SETT RECOMPOSED - CLAN GRID
//
// A tartan sett defined once (stripe widths in modules plus tones),
// mirrored about its axis, repeated across the plate: the same
// sequence runs as both warp and weft so every crossing double-inks.
// One stripe pair is the clan pivot in accent. The cloth gets a
// woven border frame and fringe ticks top and bottom.

fn tartan_sett(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n_st = 4 + rng.below(3); // stripes in the half-sett
    let reps = 2 + rng.below(2); // full mirrored setts across the plate
    // half-sett: (width in modules, tone tier)
    let mut half: Vec<(usize, usize)> = Vec::new();
    for _ in 0..n_st {
        half.push((2 + rng.below(4), rng.below(4)));
    }
    let pivot = rng.below(n_st);
    let sett_mods: usize = half.iter().map(|&(w, _)| w).sum::<usize>() * 2;
    let m = PLATE / (sett_mods * reps) as f32; // module pitch
    // full mirrored stripe sequence: half, then the half reversed
    let mut seq: Vec<(usize, usize, bool)> = Vec::new();
    for (i, &(w, tier)) in half.iter().enumerate() {
        seq.push((w, tier, i == pivot));
    }
    for &(w, tier) in half.iter().rev() {
        seq.push((w, tier, false));
    }
    let mut pm = art_pixmap();
    let tone_of = |tier: usize, piv: bool| -> (Rgb, f32) {
        if piv {
            return (pal.accent, 0.55);
        }
        match tier {
            0 => (pal.ink, 0.52),
            1 => (pal.muted, 0.48),
            2 => (pal.ink, 0.20),
            _ => (pal.muted, 0.26),
        }
    };
    let thread = solid_a(pal.ink, 0.5);
    let mut draw_dirs = |horizontal: bool| {
        for r in 0..reps {
            let mut pos = M + r as f32 * sett_mods as f32 * m;
            for &(w, tier, piv) in &seq {
                let (c, a) = tone_of(tier, piv);
                let ww = w as f32 * m;
                if horizontal {
                    fill_rect(&mut pm, s2(M), s2(pos), s2(PLATE), s2(ww), &solid_a(c, a));
                    // thread-count hairlines at the stripe edges
                    line(&mut pm, s2(M), s2(pos), s2(M + PLATE), s2(pos), 0.8, &thread);
                    line(&mut pm, s2(M), s2(pos + ww), s2(M + PLATE), s2(pos + ww), 0.8, &thread);
                    if ww > 3.5 * m {
                        // woven centre thread on the broad stripes
                        line(&mut pm, s2(M), s2(pos + ww / 2.0), s2(M + PLATE), s2(pos + ww / 2.0), 0.8, &thread);
                    }
                } else {
                    fill_rect(&mut pm, s2(pos), s2(M), s2(ww), s2(PLATE), &solid_a(c, a));
                    line(&mut pm, s2(pos), s2(M), s2(pos), s2(M + PLATE), 0.8, &thread);
                    line(&mut pm, s2(pos + ww), s2(M), s2(pos + ww), s2(M + PLATE), 0.8, &thread);
                    if ww > 3.5 * m {
                        line(&mut pm, s2(pos + ww / 2.0), s2(M), s2(pos + ww / 2.0), s2(M + PLATE), 0.8, &thread);
                    }
                }
                pos += ww;
            }
        }
    };
    draw_dirs(true);
    draw_dirs(false);
    // sett fold hairlines (the mirror axes and repeats)
    let fold = solid_a(pal.ink, 0.30);
    for r in 0..=reps {
        let x = M + r as f32 * sett_mods as f32 * m;
        if x <= M + PLATE + 0.1 && x >= M - 0.1 {
            line(&mut pm, s2(x), s2(M), s2(x), s2(M + PLATE), 0.8, &fold);
            line(&mut pm, s2(M), s2(x), s2(M + PLATE), s2(x), 0.8, &fold);
        }
    }
    // woven border: double hairline frame
    let b1 = solid(pal.ink);
    stroke_rect(&mut pm, s2(M - 2.0), s2(M - 2.0), s2(PLATE + 4.0), s2(PLATE + 4.0), 1.6, &b1);
    stroke_rect(&mut pm, s2(M - 7.0), s2(M - 7.0), s2(PLATE + 14.0), s2(PLATE + 14.0), 1.0, &b1);
    // fringe ticks top and bottom (the selvage)
    let step = (m * 2.0).max(6.0);
    let mut x = M;
    while x <= M + PLATE + 0.1 {
        line(&mut pm, s2(x), s2(M - 7.0), s2(x), s2(M - 2.0), 1.0, &b1);
        line(&mut pm, s2(x), s2(M + PLATE + 2.0), s2(x), s2(M + PLATE + 7.0), 1.0, &b1);
        x += step;
    }
    pm
}

// ------------------------------------------------------------------
// 24. grid_op_tiles — TROMPE TILE - FLAT-TO-3D
//
// An isometric cube tiling that fades in row by row: the top course is
// a flat rhombus tiling, each course down grows taller side faces until
// the bottom reads as solid 3D cubes — the classic trompe-l'oeil
// transition. One cube near the bottom is the accent, ringed like a
// survey monument.

fn op_tiles(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    const SQRT_3: f32 = 1.732_050_8;
    let ncol = 8 + rng.below(3); // 8..10 columns of cubes across the plate
    let w = PLATE / ncol as f32; // top-diamond width
    let a = w / SQRT_3; // cube edge
    let rowh = 1.5 * a;
    let rows = (((PLATE - 2.0 * a) / rowh) as usize).max(5) + 1;
    let used = a * (2.0 + 1.5 * (rows - 1) as f32);
    let ybase = M + (PLATE - used) / 2.0; // vertical centring on the plate
    let ramp = rng.uniform_f32(0.85, 1.7); // transition speed
    let acc_j = rows.saturating_sub(2 + rng.below(2));
    let acc_i = 1 + rng.below((ncol - 2).max(2));
    let mut pm = art_pixmap();
    for j in 0..rows {
        let t = (j as f32 / (rows - 1) as f32).powf(ramp);
        let y = ybase + a / 2.0 + j as f32 * rowh; // diamond centre
        let odd = j % 2 == 1;
        let cols = if odd { ncol - 1 } else { ncol };
        let xoff = if odd { w / 2.0 } else { 0.0 };
        for i in 0..cols {
            let cx = M + w / 2.0 + i as f32 * w + xoff;
            let top = [
                (cx, y - a / 2.0),
                (cx + w / 2.0, y),
                (cx, y + a / 2.0),
                (cx - w / 2.0, y),
            ];
            let is_acc = j == acc_j && i == acc_i;
            let t_top = lerp(pal.ink, pal.muted, 0.72);
            let t_left = lerp(pal.ink, pal.muted, 0.42);
            let t_right = pal.ink;
            if is_acc {
                fill_poly(&mut pm, &top, pal.accent, 0.85);
                let left = [
                    (cx - w / 2.0, y),
                    (cx, y + a / 2.0),
                    (cx, y + a / 2.0 + a),
                    (cx - w / 2.0, y + a),
                ];
                let right = [
                    (cx, y + a / 2.0),
                    (cx + w / 2.0, y),
                    (cx + w / 2.0, y + a),
                    (cx, y + a / 2.0 + a),
                ];
                fill_poly(&mut pm, &left, pal.accent, 0.62);
                fill_poly(&mut pm, &right, pal.accent, 0.45);
            } else {
                fill_poly(&mut pm, &top, t_top, 0.24 + 0.14 * t);
                if t > 0.02 {
                    let sa = (0.58 * t).min(0.85);
                    let left = [
                        (cx - w / 2.0, y),
                        (cx, y + a / 2.0),
                        (cx, y + a / 2.0 + a),
                        (cx - w / 2.0, y + a),
                    ];
                    let right = [
                        (cx, y + a / 2.0),
                        (cx + w / 2.0, y),
                        (cx + w / 2.0, y + a),
                        (cx, y + a / 2.0 + a),
                    ];
                    fill_poly(&mut pm, &left, t_left, sa);
                    fill_poly(&mut pm, &right, t_right, sa * 0.85);
                }
            }
            // hairline edges: diamond always, verticals grow in
            let edge = solid_a(pal.ink, 0.55);
            let mut loop_pts: Vec<(f32, f32)> = top.to_vec();
            loop_pts.push(top[0]);
            polyline(&mut pm, &loop_pts, 0.9, &edge);
            if t > 0.12 {
                let ev = solid_a(pal.ink, 0.25 + 0.45 * t);
                line(&mut pm, s2(cx - w / 2.0), s2(y), s2(cx - w / 2.0), s2(y + a), 0.9, &ev);
                line(&mut pm, s2(cx + w / 2.0), s2(y), s2(cx + w / 2.0), s2(y + a), 0.9, &ev);
                line(&mut pm, s2(cx), s2(y + a / 2.0), s2(cx), s2(y + a / 2.0 + a), 0.9, &ev);
            }
        }
    }
    // survey ring on the accent cube (silhouette centre: diamond + a/2)
    let y_r = ybase + a / 2.0 + acc_j as f32 * rowh + a / 2.0;
    let x_r = M + w / 2.0 + acc_i as f32 * w + if acc_j % 2 == 1 { w / 2.0 } else { 0.0 };
    stroke_circle(&mut pm, s2(x_r), s2(y_r), s2(a * 1.15), 1.3, &solid(pal.accent));
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.2, &solid_a(pal.ink, 0.85));
    pm
}

// ------------------------------------------------------------------
// 25. grid_minesweeper — REVEALED GRID - FLOOD FILL
//
// A minesweeper board mid-game: a flood fill has swept open several
// regions (each region washed a slightly different tone), the frontier
// cells carry their counts as pip clusters like dice, the covered
// field stands in bevelled ink tiles, and the mines found so far are
// flagged in accent. The first-click cell keeps a survey ring.

fn minesweeper(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let cs = 22 + rng.below(5); // 22..26 cells per side
    let cell = PLATE / cs as f32;
    let n = cs * cs;
    let p_mine = rng.uniform(0.15, 0.20);
    let mines: Vec<bool> = (0..n).map(|_| rng.bernoulli(p_mine)).collect();
    let cnt = |x: i64, y: i64| -> i64 {
        let mut c = 0i64;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && nx < cs as i64 && ny < cs as i64 && mines[(ny * cs as i64 + nx) as usize] {
                    c += 1;
                }
            }
        }
        c
    };
    let idx = |x: i64, y: i64| (y * cs as i64 + x) as usize;
    // flood fill from a few safe seeds; expansion is slightly lossy so
    // the region boundaries come out organic
    let mut revealed = vec![false; n];
    let mut region = vec![0usize; n]; // 0 = covered, else region id
    let mut n_regions = 0usize;
    let mut seeds = 0;
    while seeds < 40 && n_regions < 4 {
        let si = rng.below(n);
        if mines[si] || revealed[si] || cnt((si % cs) as i64, (si / cs) as i64) != 0 {
            seeds += 1;
            continue;
        }
        n_regions += 1;
        let mut q = std::collections::VecDeque::new();
        q.push_back(si);
        revealed[si] = true;
        region[si] = n_regions;
        while let Some(cur) = q.pop_front() {
            let (x, y) = ((cur % cs) as i64, (cur / cs) as i64);
            if cnt(x, y) != 0 {
                continue; // numbered frontier does not propagate
            }
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= cs as i64 || ny >= cs as i64 {
                        continue;
                    }
                    let ni = idx(nx, ny);
                    if mines[ni] || revealed[ni] || !rng.bernoulli(0.92) {
                        continue;
                    }
                    revealed[ni] = true;
                    region[ni] = n_regions;
                    q.push_back(ni);
                }
            }
        }
        seeds += 1;
    }
    // frontier: covered cells adjacent to revealed cells become revealed
    let mut open2 = revealed.clone();
    for y in 0..cs as i64 {
        for x in 0..cs as i64 {
            let i = idx(x, y);
            if revealed[i] {
                continue;
            }
            let mut adj = false;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && nx < cs as i64 && ny < cs as i64 {
                        let j = idx(nx, ny);
                        if region[j] != 0 {
                            adj = true;
                        }
                    }
                }
            }
            if adj && !mines[i] {
                open2[i] = true;
                region[i] = usize::MAX; // frontier marker (keeps its number)
            }
        }
    }
    let mut pm = art_pixmap();
    // covered tiles: solid ink with a top bevel
    let cover = solid_a(pal.ink, 0.78);
    let bevel = solid_a(pal.muted, 0.5);
    for y in 0..cs {
        for x in 0..cs {
            let i = y * cs + x;
            if open2[i] {
                continue;
            }
            let (px, py) = (M + x as f32 * cell, M + y as f32 * cell);
            if mines[i] {
                // flagged mine in accent with an ink cross
                fill_rect(&mut pm, s2(px), s2(py), s2(cell), s2(cell), &solid_a(pal.accent, 0.88));
                let c = cell;
                line(&mut pm, s2(px + c * 0.3), s2(py + c * 0.3), s2(px + c * 0.7), s2(py + c * 0.7), 1.4, &solid(pal.ink));
                line(&mut pm, s2(px + c * 0.7), s2(py + c * 0.3), s2(px + c * 0.3), s2(py + c * 0.7), 1.4, &solid(pal.ink));
            } else {
                fill_rect(&mut pm, s2(px), s2(py), s2(cell), s2(cell), &cover);
                line(&mut pm, s2(px), s2(py), s2(px + cell), s2(py), 1.0, &bevel);
            }
        }
    }
    // revealed region washes
    for y in 0..cs {
        for x in 0..cs {
            let i = y * cs + x;
            let r = region[i];
            if !open2[i] || r == 0 || r == usize::MAX {
                continue;
            }
            let t = (r as f64) / 5.0;
            let tone = lerp(pal.ink, pal.muted, t.min(0.85));
            fill_rect(
                &mut pm,
                s2(M + x as f32 * cell),
                s2(M + y as f32 * cell),
                s2(cell),
                s2(cell),
                &solid_a(tone, 0.10),
            );
        }
    }
    // pip layouts for counts 1..8 (dice-like)
    let pip_pos = |k: i64| -> Vec<(f32, f32)> {
        let o = 0.26f32;
        let c = 0.5f32;
        match k {
            1 => vec![(c, c)],
            2 => vec![(o, o), (1.0 - o, 1.0 - o)],
            3 => vec![(o, o), (c, c), (1.0 - o, 1.0 - o)],
            4 => vec![(o, o), (1.0 - o, o), (o, 1.0 - o), (1.0 - o, 1.0 - o)],
            5 => vec![(o, o), (1.0 - o, o), (c, c), (o, 1.0 - o), (1.0 - o, 1.0 - o)],
            6 => vec![(o, o), (1.0 - o, o), (o, c), (1.0 - o, c), (o, 1.0 - o), (1.0 - o, 1.0 - o)],
            7 => vec![(o, o), (1.0 - o, o), (o, c), (1.0 - o, c), (c, c), (o, 1.0 - o), (1.0 - o, 1.0 - o)],
            _ => vec![(o, o), (1.0 - o, o), (o, c), (1.0 - o, c), (o, 1.0 - o), (1.0 - o, 1.0 - o), (c, o), (c, 1.0 - o)],
        }
    };
    let pip = solid(pal.ink);
    for y in 0..cs {
        for x in 0..cs {
            let i = y * cs + x;
            if !open2[i] || mines[i] {
                continue;
            }
            let k = cnt(x as i64, y as i64);
            if k == 0 {
                continue;
            }
            let (px, py) = (M + x as f32 * cell, M + y as f32 * cell);
            let r = cell * 0.085;
            for (fx, fy) in pip_pos(k) {
                fill_circle(&mut pm, s2(px + fx * cell), s2(py + fy * cell), s2(r), &pip);
            }
        }
    }
    // board grid hairlines
    let grid = solid_a(pal.muted, 0.35);
    for i in 0..=cs {
        let v = M + i as f32 * cell;
        line(&mut pm, s2(v), s2(M), s2(v), s2(M + PLATE), 0.7, &grid);
        line(&mut pm, s2(M), s2(v), s2(M + PLATE), s2(v), 0.7, &grid);
    }
    // first-click ring on a random revealed region cell
    for _ in 0..64 {
        let i = rng.below(n);
        if open2[i] && !mines[i] && region[i] != 0 {
            let (px, py) = (M + (i % cs) as f32 * cell, M + (i / cs) as f32 * cell);
            stroke_circle(
                &mut pm,
                s2(px + cell / 2.0),
                s2(py + cell / 2.0),
                s2(cell * 0.46),
                1.4,
                &solid(pal.accent),
            );
            break;
        }
    }
    stroke_rect(&mut pm, s2(M), s2(M), s2(PLATE), s2(PLATE), 1.4, &solid(pal.ink));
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
