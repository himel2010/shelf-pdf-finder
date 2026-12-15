//! The bookbinder chrome — the shared editorial frame around every engine's
//! art square. Ported from the approved round-3 reference, minus the rejected
//! statistics ledger.
//!
//!   720x1080 cover @2x = 1440x2160 canvas
//!   art square 600x600 at (60,60), hairline figure-plate frame
//!   algorithm credit line under the plate
//!   title: first word roman caps + remainder italic, flush left
//!   author/year footer in letterspaced caps; seed on the top right
//!   subtle paper grain over everything

use crate::canvas::{fill_rect, line, solid, stroke_rect};
use crate::fonts::{char_width, draw_text, text_width, Face};
use crate::palette::Palette;
use tiny_skia::Pixmap;

pub const W: u32 = 720;
pub const H: u32 = 1080;
pub const SS: u32 = 2;
pub const WSS: u32 = W * SS;
pub const HSS: u32 = H * SS;
const ART_X: f32 = 60.0;
const ART_Y: f32 = 60.0;

/// Lay out the cover: paste art + frame + credit + title + footer + grain.
pub fn bind_cover(
    art: &tiny_skia::Pixmap, // 1200x1200
    pal: &Palette,
    title: &str,
    author: &str,
    year: &str,
    seed_hex: &str,
    credit_line: &str,
    grain_rng: &mut crate::pcg::Pcg64,
) -> image::RgbaImage {
    let mut pm = Pixmap::new(WSS, HSS).expect("cover pixmap");
    // paper ground
    let paper = solid(pal.paper);
    fill_rect(&mut pm, 0.0, 0.0, WSS as f32, HSS as f32, &paper);

    // art square pasted with alpha
    crate::canvas::paste(&mut pm, art, (ART_X * SS as f32) as i32, (ART_Y * SS as f32) as i32);

    // hairline plate frame
    let ink = solid(pal.ink);
    let x0 = ART_X * SS as f32;
    let x1 = (ART_X + 600.0) * SS as f32;
    let y0 = ART_Y * SS as f32;
    let y1 = (ART_Y + 600.0) * SS as f32;
    stroke_rect(&mut pm, x0, y0, x1 - x0, y1 - y0, SS as f32, &ink);

    // credit line
    let f_label_px = 13.0 * SS as f32;
    let label_paint = solid(pal.label);
    draw_text(
        &mut pm,
        Face::Roman,
        x0,
        y1 + 40.0 * SS as f32 + f_label_px * 0.8, // baseline
        f_label_px,
        credit_line,
        6.0 * SS as f32,
        pal.label,
    );
    let _ = &label_paint;

    // ---- title: first word roman caps + remainder italic ----
    let words: Vec<&str> = title.split_whitespace().collect();
    let mut ty = y1 + 40.0 * SS as f32 + 56.0 * SS as f32;
    if !words.is_empty() {
        let max_w = 600.0 * SS as f32;

        // greedy wrap using italic metrics for the whole run (reference
        // behaviour), with the first word measured in bold
        fn wrap_lines(words: &[&str], size: f32) -> Vec<Vec<(bool, String)>> {
            let space_w = char_width(Face::Italic, ' ', size);
            let mut lines: Vec<Vec<(bool, String)>> = vec![];
            let mut cur: Vec<(bool, String)> = vec![];
            let mut curw = 0.0f32;
            for (i, w) in words.iter().enumerate() {
                let face = if lines.is_empty() && cur.is_empty() && i == 0 {
                    Face::Bold
                } else {
                    Face::Italic
                };
                let ww = text_width(face, w, size, 0.0);
                let add = ww + if cur.is_empty() { 0.0 } else { space_w };
                if !cur.is_empty() && curw + add > 600.0 * 2.0 {
                    lines.push(cur);
                    cur = vec![];
                    curw = 0.0;
                    // after the first line everything is italic
                    let ww2 = text_width(Face::Italic, w, size, 0.0);
                    cur.push((false, w.to_string()));
                    curw += ww2;
                } else {
                    let first = lines.is_empty() && cur.is_empty();
                    cur.push((first, w.to_string()));
                    curw += add;
                }
            }
            if !cur.is_empty() {
                lines.push(cur);
            }
            lines
        }

        let mut size = 50.0f32;
        let mut lines = wrap_lines(&words, size * SS as f32);
        while size > 30.0 {
            let too_wide = lines.iter().any(|l| {
                l.iter()
                    .map(|(b, w)| text_width(if *b { Face::Bold } else { Face::Italic }, w, size * SS as f32, 0.0))
                    .sum::<f32>()
                    + (l.len().saturating_sub(1) as f32)
                        * char_width(Face::Italic, ' ', size * SS as f32)
                    > max_w
            });
            if !too_wide && lines.len() <= 4 {
                break;
            }
            size -= 2.0;
            lines = wrap_lines(&words, size * SS as f32);
        }

        let line_h = size * 1.32 * SS as f32;
        for l in &lines {
            let mut cx = x0;
            for (bold, word) in l {
                let face = if *bold { Face::Bold } else { Face::Italic };
                let upper: String = if *bold {
                    word.to_uppercase()
                } else {
                    word.clone()
                };
                let baseline = ty + size * SS as f32 * 0.78;
                draw_text(
                    &mut pm,
                    face,
                    cx,
                    baseline,
                    size * SS as f32,
                    &upper,
                    0.0,
                    pal.ink,
                );
                cx += text_width(face, &upper, size * SS as f32, 0.0)
                    + char_width(face, ' ', size * SS as f32);
            }
            ty += line_h;
        }
    }

    // rule under the title
    let ry = (ty + 6.0 * SS as f32).min(HSS as f32 - 130.0 * SS as f32);
    line(
        &mut pm,
        x0,
        ry,
        x0 + 160.0 * SS as f32,
        ry,
        SS as f32,
        &ink,
    );

    // footer: AUTHOR · YEAR
    let mut footer = String::new();
    if !author.is_empty() {
        footer.push_str(&author.to_uppercase());
    }
    if !year.is_empty() {
        if !footer.is_empty() {
            footer.push_str("  \u{00B7}  ");
        }
        footer.push_str(year);
    }
    let f_line_px = 17.0 * SS as f32;
    if !footer.is_empty() {
        // shrink to fit the margin width
        let mut fs = f_line_px;
        while fs > 10.0
            && text_width(Face::Roman, &footer, fs, 5.0 * SS as f32)
                > (WSS as f32 - 2.0 * 96.0 * SS as f32)
        {
            fs -= 1.0;
        }
        draw_text(
            &mut pm,
            Face::Roman,
            x0,
            HSS as f32 - 76.0 * SS as f32,
            fs,
            &footer,
            5.0 * SS as f32,
            pal.muted,
        );
    }

    // seed line, top right of the plate
    let right = format!("SEED {}", &seed_hex[..6.min(seed_hex.len())].to_uppercase());
    let rw = text_width(Face::Roman, &right, f_line_px, 5.0 * SS as f32);
    draw_text(
        &mut pm,
        Face::Roman,
        x1 - rw,
        ART_Y * SS as f32 - 36.0 * SS as f32 + f_line_px * 0.78,
        f_line_px,
        &right,
        5.0 * SS as f32,
        pal.muted,
    );

    // downscale 2x -> final, then grain
    let img = crate::canvas::pixmap_to_image(&pm);
    let small = image::imageops::resize(&img, W, H, image::imageops::FilterType::Lanczos3);
    let grain_seed = grain_rng.next_u64();
    crate::canvas::grain(small, grain_seed)
}
