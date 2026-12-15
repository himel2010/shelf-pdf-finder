//! The bookbinder's type case — Gentium Book Plus (SIL OFL 1.1), embedded so
//! covers render identically on every machine. Palatino-class humanist serif.

use crate::canvas::blit_coverage;
use crate::palette::Rgb;
use fontdue::{Font, FontSettings};
use std::collections::HashMap;
use std::sync::LazyLock;
use tiny_skia::Pixmap;

static ROMAN: LazyLock<Font> = LazyLock::new(|| {
    Font::from_bytes(
        include_bytes!("../assets/fonts/GentiumBookPlus-Regular.ttf") as &[u8],
        FontSettings::default(),
    )
    .expect("embedded Gentium Roman")
});
static BOLD: LazyLock<Font> = LazyLock::new(|| {
    Font::from_bytes(
        include_bytes!("../assets/fonts/GentiumBookPlus-Bold.ttf") as &[u8],
        FontSettings::default(),
    )
    .expect("embedded Gentium Bold")
});
static ITALIC: LazyLock<Font> = LazyLock::new(|| {
    Font::from_bytes(
        include_bytes!("../assets/fonts/GentiumBookPlus-Italic.ttf") as &[u8],
        FontSettings::default(),
    )
    .expect("embedded Gentium Italic")
});

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    Roman,
    Bold,
    Italic,
}

pub fn font(face: Face) -> &'static Font {
    match face {
        Face::Roman => &ROMAN,
        Face::Bold => &BOLD,
        Face::Italic => &ITALIC,
    }
}

/// Advance width of one character at `px` size.
pub fn char_width(face: Face, ch: char, px: f32) -> f32 {
    font(face).metrics(ch, px).advance_width
}

/// Total width of a string, optionally letterspaced by `tracking` px per gap.
pub fn text_width(face: Face, text: &str, px: f32, tracking: f32) -> f32 {
    let mut w = 0.0;
    let mut first = true;
    for ch in text.chars() {
        w += char_width(face, ch, px);
        if !first {
            w += tracking;
        }
        first = false;
    }
    w
}

static CACHE: LazyLock<std::sync::Mutex<HashMap<(Face, char, u32), (fontdue::Metrics, Vec<u8>)>>> =
    LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

fn raster(face: Face, ch: char, px: f32) -> (fontdue::Metrics, Vec<u8>) {
    let key_px = (px * 4.0).round() as u32; // quarter-px granularity
    let mut cache = CACHE.lock().unwrap();
    if let Some(v) = cache.get(&(face, ch, key_px)) {
        return v.clone();
    }
    let f = font(face);
    let (metrics, bitmap) = f.rasterize(ch, px);
    cache.insert((face, ch, key_px), (metrics, bitmap));
    cache
        .get(&(face, ch, key_px))
        .cloned()
        .expect("just inserted")
}

/// Draw one line of text with the baseline at `y`. Returns the pen x after
/// the run. `tracking` adds letterspacing between characters.
pub fn draw_text(
    pm: &mut Pixmap,
    face: Face,
    x: f32,
    y_baseline: f32,
    px: f32,
    text: &str,
    tracking: f32,
    c: Rgb,
) -> f32 {
    let mut pen = x;
    for ch in text.chars() {
        let (m, bitmap) = raster(face, ch, px);
        if !ch.is_whitespace() && m.width > 0 && m.height > 0 {
            // fontdue bitmap: row 0 is the top of the glyph; the bottom edge
            // sits `m.ymin` px above the baseline.
            let top = y_baseline - m.height as f32 - m.ymin as f32;
            blit_coverage(
                pm,
                &bitmap,
                m.width,
                m.height,
                (pen + m.xmin as f32).round() as i32,
                top.round() as i32,
                c,
            );
        }
        pen += m.advance_width + tracking;
    }
    pen
}
