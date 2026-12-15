//! taste.rs — the automated curator. Rust mirror of the round-6 Python
//! reference (`atlas_r6/taste6.py`, rubric v9). Pure raster mathematics,
//! no AI: every rejection carries a printable reason.
//!
//! Two layers:
//!   1. GATE  — hard vetoes with reasons ("blank", "adrift", "smudge"…).
//!      v9 lesson, locked here: a scalar gate may only kill the truly
//!      broken; it must never veto a composition class.  The v8 gate
//!      rejected delicate line compositions (the DLA crystals cover)
//!      and full-plate tonal fields (the mandelbrot cover) that the
//!      user explicitly loved.
//!   2. SCORE — a 0..100 ranking of every candidate, seven weighted
//!      terms: coverage, occupancy, spread, balance, texture,
//!      structure, void.
//!
//! `make_cover` renders several deterministic candidate takes and keeps
//! the best one that passes the gate, so no first-render oddity ever
//! ships. See the iteration logs in `atlas_r5/README.md` and
//! `atlas_r6/README.md`.

use crate::palette::Palette;
use tiny_skia::Pixmap;

pub const INK_SIZE: usize = 128;
pub const GRID: usize = 8;
pub const N_CELLS: usize = GRID * GRID;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub coverage: f32,
    pub occupancy: f32,
    pub spread: f32,
    pub balance: f32,
    pub void_: f32,
    pub texture: f32,
    pub structure: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Verdict {
    pub ok: bool,
    pub reason: Option<&'static str>,
    pub score: f32,
    pub metrics: Metrics,
}

/// Composite RGBA engine output onto its palette paper and measure the
/// ink map: 128x128 luminance deviation from the median (paper) tone.
/// Judging raw alpha ignores translucent strokes — that bug shipped
/// sparse covers in round 5.0 of the Python pipeline. (Pixmap pixels
/// are PREmultiplied, so `rgb + paper*(1-a)` is the exact composite.)
pub fn ink_map(art: &Pixmap, pal: &Palette) -> Vec<f32> {
    let w = art.width() as usize;
    let h = art.height() as usize;
    let px = art.data(); // premultiplied rgba8888, 4 bytes per pixel
    let paper = [
        pal.paper.r as f32,
        pal.paper.g as f32,
        pal.paper.b as f32,
    ];
    // composited luminance per pixel
    let mut luma = vec![0f32; w * h];
    for i in 0..(w * h) {
        let a = px[i * 4 + 3] as f32 / 255.0;
        let r = px[i * 4] as f32 + paper[0] * (1.0 - a);
        let g = px[i * 4 + 1] as f32 + paper[1] * (1.0 - a);
        let b = px[i * 4 + 2] as f32 + paper[2] * (1.0 - a);
        luma[i] = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
    }
    // box-average downsample to INK_SIZE x INK_SIZE
    let mut small = vec![0f32; INK_SIZE * INK_SIZE];
    for ty in 0..INK_SIZE {
        let y0 = ty * h / INK_SIZE;
        let y1 = ((ty + 1) * h / INK_SIZE).max(y0 + 1);
        for tx in 0..INK_SIZE {
            let x0 = tx * w / INK_SIZE;
            let x1 = ((tx + 1) * w / INK_SIZE).max(x0 + 1);
            let n = ((y1 - y0) * (x1 - x0)) as f32;
            let mut s = 0f32;
            for y in y0..y1 {
                for x in x0..x1 {
                    s += luma[y * w + x];
                }
            }
            small[ty * INK_SIZE + tx] = s / n;
        }
    }
    // paper tone = median luminance
    let mut sorted = small.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median = sorted[sorted.len() / 2];
    small.iter()
        .map(|v| (v - median).abs())
        .collect()
}

/// Largest all-`filled` rectangle area on the GRID x GRID boolean grid.
fn largest_rect(filled: &[[bool; GRID]; GRID]) -> usize {
    let mut best = 0usize;
    let mut heights = [0usize; GRID];
    for r in 0..GRID {
        for c in 0..GRID {
            heights[c] = if filled[r][c] { heights[c] + 1 } else { 0 };
        }
        // largest rectangle in histogram
        let mut stack: Vec<(usize, usize)> = Vec::new(); // (start, height)
        for c in 0..=GRID {
            let cur = if c == GRID { 0 } else { heights[c] };
            let mut start = c;
            while let Some(&(s, hgt)) = stack.last() {
                if hgt < cur {
                    break;
                }
                stack.pop();
                best = best.max(hgt * (c - s));
                start = s;
            }
            stack.push((start, cur));
        }
    }
    best
}

/// The seven numbers that summarise a composition.
pub fn metrics(ink: &[f32]) -> Metrics {
    let n = (INK_SIZE * INK_SIZE) as f32;
    let coverage = ink.iter().sum::<f32>() / n;

    // 8x8 cell sums
    let step = INK_SIZE / GRID;
    let mut cells = [[0f32; GRID]; GRID];
    let mut total = 0f32;
    for gy in 0..GRID {
        for gx in 0..GRID {
            let mut s = 0f32;
            for y in gy * step..(gy + 1) * step {
                for x in gx * step..(gx + 1) * step {
                    s += ink[y * INK_SIZE + x];
                }
            }
            cells[gy][gx] = s;
            total += s;
        }
    }

    // spread — normalised entropy over the grid
    let mut spread = 0f32;
    if total > 1e-9 {
        let mut ent = 0f32;
        for row in &cells {
            for &c in row {
                if c > 0.0 {
                    let p = c / total;
                    ent -= p * p.ln();
                }
            }
        }
        spread = ent / (N_CELLS as f32).ln();
    }

    // balance — centroid distance from the plate centre
    let mut sx = 0f32;
    let mut sy = 0f32;
    let mut wsum = 0f32;
    for y in 0..INK_SIZE {
        for x in 0..INK_SIZE {
            let v = ink[y * INK_SIZE + x];
            sx += v * x as f32;
            sy += v * y as f32;
            wsum += v;
        }
    }
    let (cx, cy) = if wsum > 1e-9 {
        (sx / wsum, sy / wsum)
    } else {
        ((INK_SIZE - 1) as f32 / 2.0, (INK_SIZE - 1) as f32 / 2.0)
    };
    let half = (INK_SIZE - 1) as f32 / 2.0;
    let d = ((cx - half).powi(2) + (cy - half).powi(2)).sqrt();
    let balance = 1.0 - d / ((2f32).sqrt() * INK_SIZE as f32 / 2.0);

    // void + occupancy on the 8x8 grid
    let max_cell = cells.iter().flatten().cloned().fold(0f32, f32::max);
    let mut empty = [[false; GRID]; GRID];
    let mut occupied = 0usize;
    for gy in 0..GRID {
        for gx in 0..GRID {
            empty[gy][gx] = total > 1e-9 && cells[gy][gx] < 0.004 * total;
            if total > 1e-9 && cells[gy][gx] > 0.02 * max_cell {
                occupied += 1;
            }
        }
    }
    let void_ = largest_rect(&empty) as f32 / N_CELLS as f32;
    let occupancy = occupied as f32 / N_CELLS as f32;

    // texture — population std of ink
    let mean = coverage;
    let var = ink.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n;
    let texture = var.sqrt();

    // structure — mean gradient
    let mut gx = 0f32;
    let mut gy = 0f32;
    for y in 0..INK_SIZE {
        for x in 0..INK_SIZE - 1 {
            gx += (ink[y * INK_SIZE + x + 1] - ink[y * INK_SIZE + x]).abs();
        }
    }
    for y in 0..INK_SIZE - 1 {
        for x in 0..INK_SIZE {
            gy += (ink[(y + 1) * INK_SIZE + x] - ink[y * INK_SIZE + x]).abs();
        }
    }
    gx /= n;
    gy /= n;
    let structure = (gx + gy) / 2.0;

    Metrics { coverage, occupancy, spread, balance, void_, texture, structure }
}

/// Hard vetoes, each with a printable curator note.
///
/// Rubric v9 (round 6): the gate kills only the truly broken — a
/// scalar gate must never veto a whole composition class.  The v8
/// gate rejected delicate line compositions and full-plate tonal
/// fields that the user explicitly loved (the DLA crystals cover, the
/// mandelbrot field cover); v9 admits any composition with real
/// structure and lets the score rank it.
pub fn gate(m: &Metrics) -> (bool, Option<&'static str>) {
    if m.coverage < 0.012 {
        return (false, Some("blank — no ink worth the name"));
    }
    if m.coverage > 0.75 {
        return (false, Some("mud — ink swallows the page"));
    }
    if m.occupancy < 0.10 {
        return (false, Some("adrift — one mark on a big plate"));
    }
    if m.occupancy < 0.16 && m.structure < 0.006 {
        return (false, Some("thin scatter — a few blobs adrift"));
    }
    if m.occupancy > 0.90 && m.structure < 0.010 {
        return (false, Some("smudge — flat wash, no figure at all"));
    }
    if m.spread < 0.45 {
        return (false, Some("clumped — everything in one corner"));
    }
    if m.balance < 0.30 {
        return (false, Some("off-balance — centroid on an edge"));
    }
    if m.void_ > 0.62 {
        return (false, Some("dead zone — a large empty block"));
    }
    if m.texture < 0.008 {
        return (false, Some("flat wash — no figure/ground"));
    }
    if m.structure < 0.0015 {
        return (false, Some("too few strokes"));
    }
    if m.structure > 0.34 {
        return (false, Some("noise — no figure at all"));
    }
    (true, None)
}

fn gau(x: f32, mu: f32, sigma: f32) -> f32 {
    (-(((x - mu) / sigma) * ((x - mu) / sigma))).exp()
}

fn cl(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/// 0..100 ranking; computed for every candidate (even gate failures,
/// so a book whose whole pool fails still ranks sensibly).
pub fn score(m: &Metrics) -> f32 {
    let s_cov = 100.0 * gau(m.coverage, 0.15, 0.14);
    let s_spr = 100.0 * cl((m.spread - 0.55) / 0.30);
    let s_bal = 100.0 * cl((m.balance - 0.35) / 0.50);
    let s_tex = 100.0 * gau(m.texture, 0.11, 0.10);
    let s_str = 100.0 * gau(m.structure, 0.045, 0.042);
    let s_voi = 100.0 * (1.0 - cl((m.void_ - 0.12) / 0.38));
    let s_occ = 100.0 * cl(m.occupancy / 0.80);
    0.22 * s_cov + 0.12 * s_spr + 0.10 * s_bal + 0.08 * s_tex
        + 0.24 * s_str + 0.11 * s_voi + 0.07 * s_occ
}

/// Full verdict for a rendered art square.
pub fn judge(art: &Pixmap, pal: &Palette) -> Verdict {
    let m = metrics(&ink_map(art, pal));
    let (ok, reason) = gate(&m);
    Verdict { ok, reason, score: score(&m), metrics: m }
}

/// Human vetoes — the 5-keep-1 loop as data. The round-4 user veto
/// ("The Complete Engraver looks very odd") applies to the `engrave`
/// species, which is not ported into the app engine set; the list is
/// here so future vetoes have a place to live.
pub static VETO_ENGINES: [&str; 0] = [];

#[cfg(test)]
mod tests {
    use super::*;

    fn m(cov: f32, occ: f32, spr: f32, bal: f32, voi: f32, tex: f32, str_: f32)
        -> Metrics {
        Metrics { coverage: cov, occupancy: occ, spread: spr, balance: bal,
                  void_: voi, texture: tex, structure: str_ }
    }

    #[test]
    fn gate_rejects_the_broken_classes() {
        let cases = [
            (m(0.005, 0.9, 0.9, 0.9, 0.1, 0.1, 0.05), "blank"),       // no ink
            (m(0.80, 1.0, 0.9, 0.9, 0.0, 0.1, 0.05), "mud"),         // solid ink
            (m(0.20, 0.08, 0.9, 0.9, 0.1, 0.1, 0.05), "adrift"),     // lone mark
            (m(0.12, 0.12, 0.9, 0.9, 0.1, 0.1, 0.004), "thin scatter"),
            (m(0.30, 1.0, 0.9, 0.9, 0.0, 0.1, 0.006), "smudge"),     // flat wash
            (m(0.20, 0.9, 0.30, 0.9, 0.1, 0.1, 0.05), "clumped"),
            (m(0.20, 0.9, 0.9, 0.20, 0.1, 0.1, 0.05), "off-balance"),
            (m(0.20, 0.9, 0.9, 0.9, 0.70, 0.1, 0.05), "dead zone"),
        ];
        for (mt, want) in cases {
            let (ok, reason) = gate(&mt);
            assert!(!ok, "expected rejection");
            let r = reason.expect("reason");
            assert!(r.contains(want), "expected {want}, got {r}");
        }
    }

    #[test]
    fn gate_passes_the_ideal_band() {
        let good = m(0.15, 0.85, 0.90, 0.95, 0.05, 0.11, 0.045);
        let (ok, reason) = gate(&good);
        assert!(ok, "should pass: {reason:?}");
        assert!(score(&good) > 70.0, "ideal band should score high");
    }

    /// Round-6 lesson, locked as a test: the delicate line composition
    /// class (the DLA crystals cover the user called one of the best)
    /// is legal — low ink coverage, full-plate occupancy, fine strokes.
    #[test]
    fn gate_passes_delicate_line_compositions() {
        let crystals_like = m(0.020, 0.97, 0.93, 0.96, 0.06, 0.040, 0.0138);
        let (ok, reason) = gate(&crystals_like);
        assert!(ok, "delicate line art must pass the v9 gate: {reason:?}");
        // and the r4 astrolabe/aura class too (coverage 0.053, occ 1.0)
        let dial_like = m(0.053, 1.00, 0.96, 0.97, 0.03, 0.128, 0.0440);
        let (ok2, reason2) = gate(&dial_like);
        assert!(ok2, "instrument-line art must pass: {reason2:?}");
    }

    /// Round-6 lesson: the full-plate tonal field class (the Road to
    /// Reality mandelbrot cover) is legal — occupancy 1.0 with soft
    /// gradient structure.  Only a truly flat wash is vetoed.
    #[test]
    fn gate_passes_full_plate_fields() {
        let field_like = m(0.173, 1.00, 0.82, 0.86, 0.16, 0.250, 0.0190);
        let (ok, reason) = gate(&field_like);
        assert!(ok, "full-plate field must pass the v9 gate: {reason:?}");
    }

    #[test]
    fn blank_ink_fails() {
        // all-paper ink map: zero deviation everywhere
        let ink = vec![0f32; INK_SIZE * INK_SIZE];
        let mt = metrics(&ink);
        let (ok, _) = gate(&mt);
        assert!(!ok);
    }

    #[test]
    fn structured_field_passes() {
        // checkerboard-ish field with moderate coverage
        let mut ink = vec![0f32; INK_SIZE * INK_SIZE];
        for y in 0..INK_SIZE {
            for x in 0..INK_SIZE {
                ink[y * INK_SIZE + x] =
                    if (x / 8 + y / 8) % 2 == 0 { 0.30 } else { 0.02 };
            }
        }
        let mt = metrics(&ink);
        let (ok, reason) = gate(&mt);
        assert!(ok, "structured field should pass: {reason:?}");
    }
}
