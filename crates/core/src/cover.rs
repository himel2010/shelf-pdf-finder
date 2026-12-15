//! The two-stage pipeline entry point.
//!
//!   STAGE 1  the seed chooses the species: SHA-256 of the book text indexes
//!            the engine registry (500 design languages) and picks the
//!            palette family. No word matching — the only exceptions are
//!            the human golden-set PINS (crate::pins).
//!   STAGE 2  the seed drives every parameter of the chosen species; the
//!            bookbinder chrome wraps the art square into the final cover.
//!
//! Same text in, same pixels out — forever. A `variant` shift lets a human
//! ask for "another take" of the same book without touching the text.

use crate::chrome;
use crate::engines;
use crate::palette::{palette, Palette};
use crate::pcg::Pcg64;
use crate::pins;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

pub struct CoverJob<'a> {
    pub title: &'a str,
    pub author: &'a str,
    pub year: Option<i32>,
    pub text: &'a str,
    /// 0 = canonical take; +1 each time a human asks for another.
    pub variant: u32,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct CoverInfo {
    pub engine: String,
    pub palette: String,
    pub seed: String,
    pub credit: String,
    /// "seed" (the digest indexed the registry), "pinned" (golden-set
    /// species, human-approved) or "variant" (a shifted take).
    pub routed_by: String,
    pub variant: u32,
}

/// How many deterministic candidate takes the taste gate searches per
/// cover. Covers are generated lazily (only for visible tiles), so a
/// short search keeps the first-render oddities from ever shipping.
pub const TASTE_TRIES: u32 = 4;

/// Full pipeline: text -> taste-curated cover (720x1080 RGBA) + provenance.
///
/// The digest indexes the registry (species + palette family); several
/// deterministic takes are rendered and the curator (crate::taste —
/// raster mathematics, no AI) keeps the best one that passes the gate.
/// Same job in, same pixels out, forever.
pub fn make_cover(job: &CoverJob) -> (image::RgbaImage, CoverInfo) {
    let mut best: Option<(CoverPlan, tiny_skia::Pixmap, crate::taste::Verdict)> = None;
    for probe in 0..TASTE_TRIES {
        let plan = plan_probe(job, probe);
        let pal: &'static Palette = palette(&plan.palette_name).expect("palette");
        let mut rng = Pcg64::new(plan.seed_lo, plan.seed_hi);
        let art =
            crate::engines::render(&plan.engine, &mut rng, pal).expect("engine render");
        let v = crate::taste::judge(&art, pal);
        let take = match &best {
            None => true,
            Some((_, _, bv)) => {
                if v.ok != bv.ok {
                    v.ok
                } else {
                    v.score > bv.score + 1e-6
                }
            }
        };
        if take {
            best = Some((plan, art, v));
        }
    }
    let (plan, art, _verdict) = best.expect("at least one probe");
    let info = CoverInfo {
        engine: plan.engine.clone(),
        palette: plan.palette_name.clone(),
        seed: plan.seed_hex[..6].to_string(),
        credit: plan.label.to_string(),
        routed_by: plan.routed_by.clone(),
        variant: job.variant,
    };
    let pal: &'static Palette = palette(&plan.palette_name).expect("palette");
    let year = job.year.map(|y| y.to_string()).unwrap_or_default();
    let mut rng = Pcg64::new(plan.seed_lo, plan.seed_hi);
    let cover = chrome::bind_cover(
        &art,
        pal,
        job.title,
        job.author,
        &year,
        &plan.seed_hex,
        &plan.label,
        &mut rng,
    );
    (cover, info)
}

/// Plan only (no rendering): which engine, which palette, which seed — so the
/// app can decide whether a cached cover is still valid before re-rendering.
pub struct CoverPlan {
    pub engine: String,
    pub palette_name: String,
    pub label: String,
    pub seed_hex: String,
    pub seed_lo: u64,
    pub seed_hi: u64,
    pub routed_by: String,
}

pub fn plan(job: &CoverJob) -> CoverPlan {
    plan_probe(job, 0)
}

/// `plan` with a taste-probe suffix: probe 0 is the canonical take,
/// probes 1..TASTE_TRIES are the alternative takes the curator
/// searches (a new probe = a new digest = a new species). Deterministic
/// forever.
pub fn plan_probe(job: &CoverJob, probe: u32) -> CoverPlan {
    let mut seed_input = if job.variant == 0 {
        format!("{}|{}|{}", job.title, job.author, job.text)
    } else {
        format!("{}|{}|{}|take-{}", job.title, job.author, job.text, job.variant)
    };
    if probe > 0 {
        seed_input.push_str(&format!("|probe-{}", probe));
    }
    let mut hasher = Sha256::new();
    hasher.update(seed_input.as_bytes());
    let digest = hasher.finalize();
    let seed_hex = format!("{:x}", digest);
    let seed_lo = u64::from_be_bytes(digest[0..8].try_into().unwrap());
    let seed_hi = u64::from_be_bytes(digest[8..16].try_into().unwrap());

    // Species selection, no word matching: a golden-set pin wins first
    // (human decision, see crate::pins); otherwise the digest indexes the
    // registry — every book meets its own design direction.
    let def = match pins::pin_for(job.title, job.author) {
        Some(name) => engines::by_name(name).expect("pins name real species"),
        None => engines::by_id((seed_lo as usize) % engines::count())
            .expect("registry is never empty"),
    };
    let routed_by = match (pins::pin_for(job.title, job.author), job.variant) {
        (Some(_), _) => "pinned",
        (None, 0) => "seed",
        (None, _) => "variant",
    };
    // palette: the seed picks among the species' allowed families
    // (registry tests forbid an empty family list)
    let palette_name = if def.families.is_empty() {
        "bone"
    } else {
        def.families[(seed_hi as usize) % def.families.len()]
    };
    CoverPlan {
        engine: def.name.to_string(),
        palette_name: palette_name.to_string(),
        label: def.label.to_string(),
        seed_hex,
        seed_lo,
        seed_hi,
        routed_by: routed_by.to_string(),
    }
}

/// Lightweight info without rendering.
pub fn cover_info(job: &CoverJob) -> CoverInfo {
    let p = plan(job);
    CoverInfo {
        engine: p.engine,
        palette: p.palette_name,
        seed: p.seed_hex[..6].to_string(),
        credit: p.label.to_string(),
        routed_by: p.routed_by,
        variant: job.variant,
    }
}

/// Encode an RGBA image as PNG bytes.
pub fn to_png(img: &image::RgbaImage) -> Vec<u8> {
    let mut buf = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img.clone())
        .write_to(&mut buf, image::ImageFormat::Png)
        .expect("png encode");
    buf.into_inner()
}

/// Convenience: derive book title/author/year hints from a file name.
/// e.g. "The Chemical Basis of Morphogenesis - Turing 1952.pdf" ->
///      title="The Chemical Basis of Morphogenesis", author="Turing", year=1952
pub fn guess_from_filename(stem: &str) -> (String, String, Option<i32>) {
    let mut title = stem.trim().to_string();
    let mut author = String::new();
    let mut year = None;
    // 1) trailing year (" - 1952", "-1952", "_1952", " 1952", "(1952)")
    if let Some(y) = trailing_year(&title) {
        year = Some(y);
        title = title[..title.len() - year_suffix_len(&title)].trim().to_string();
    }
    // 2) author: last human-style separated segment that is short and digit-free
    for sep in [" - ", " – ", " — ", " by "] {
        if let Some(idx) = title.rfind(sep) {
            let tail = title[idx + sep.len()..].trim();
            if !tail.is_empty()
                && tail.len() <= 64
                && !tail.chars().any(|c| c.is_ascii_digit())
            {
                author = tail.to_string();
                title = title[..idx].trim().to_string();
                break;
            }
        }
    }
    if title.is_empty() {
        title = stem.trim().to_string();
    }
    (title, author, year)
}

/// Detect a trailing "(1952)" / "1952" year; returns the year.
fn trailing_year(title: &str) -> Option<i32> {
    let t = title.trim_end();
    let (core, y) = if t.ends_with(')') && t.contains('(') {
        let open = t.rfind('(')?;
        let inner = &t[open + 1..t.len() - 1];
        (t[..open].trim(), inner.parse::<i32>().ok()?)
    } else {
        let idx = t.rfind([' ', '-', '_'])?;
        let tail = &t[idx + 1..];
        (t[..idx].trim(), tail.parse::<i32>().ok()?)
    };
    if (1400..2100).contains(&y) && !core.is_empty() {
        Some(y)
    } else {
        None
    }
}

fn year_suffix_len(title: &str) -> usize {
    let t = title.trim_end();
    let start = if t.ends_with(')') && t.contains('(') {
        t.rfind('(').unwrap_or(t.len())
    } else {
        t.rfind([' ', '-', '_']).map(|i| i + 1).unwrap_or(t.len())
    };
    t.len() - start
}

// used by tests / atlas to show the demo corpus routing
pub fn demo_blurbs() -> HashMap<&'static str, &'static str> {
    let mut m = HashMap::new();
    m.insert(
        "chaos_gleick1987",
        "Chaos: making a new science. Strange attractors, the butterfly effect, nonlinear dynamics, turbulence, sensitive dependence on initial conditions, unpredictability in deterministic systems, the fractal dimension of weather and planetary orbits.",
    );
    m.insert(
        "why_pearl2018",
        "The book of why: the new science of cause and effect. Causal inference, causal diagrams, correlation is not causation, seeing, doing and imagining, networks of causes and effects, arrows and nodes, the ladder of causation, confounders, interventions.",
    );
    m.insert(
        "fractal_mandelbrot1982",
        "The fractal geometry of nature. Clouds are not spheres, mountains are not cones, coastlines are not circles. Roughness and self-similar form, scaling laws, Brownian landscapes, the fractal dimension of natural shapes, a geometry of the irregular.",
    );
    m.insert(
        "waves_bascom1964",
        "Waves and beaches: the study of ocean waves in motion. How wind makes waves, surf, breakers and undertow, tides and currents, the fluid dynamics of the sea, sandbars, the transport of sand along the shore, water in motion.",
    );
    m.insert(
        "geb_hofstadter1979",
        "Godel, Escher, Bach: an eternal golden braid, a metaphorical fugue on minds and machines. Formal systems, strange loops, recursion and self-reference, theorems and proofs, mathematical logic, computability, tangled hierarchies, levels of description.",
    );
    m.insert(
        "crystals_holden1960",
        "Crystals and crystal growing. The nature of crystals, their lattice structure, nucleation and growth, mineral dendrites, snowflakes and frost flowers, how saturated solutions solidify, symmetry and order in solid matter.",
    );
    m.insert(
        "cities_jacobs1961",
        "The death and life of great American cities. Streets, sidewalks and neighborhoods, the intricate order of the city, urban density, mixed use, eyes on the street, community networks, the ballet of the sidewalk, districts, traffic and transportation.",
    );
    m.insert(
        "tone_helmholtz1863",
        "On the sensations of tone as a physiological basis for the theory of music. Vibration, resonance and sympathetic strings, the physics of the ear, harmony, overtones, combination tones, the scales of measured intervals, the acoustic space of hearing.",
    );
    m.insert(
        "apology_hardy1940",
        "A mathematician's apology. Pure mathematics and the theory of numbers, prime numbers and their mysteries, the beauty of elegant proof, rigor and generality, the Greek heritage of Euclid, patterns in integers, mathematics as a creative and useless art.",
    );
    m.insert(
        "grass_whitman1855",
        "Leaves of grass. Song of myself: I celebrate myself and sing myself, the long lines of the open road, free verse, poems of the body electric, grass blades and leaves, the lyric song of America, every atom belonging to me as good belongs to you.",
    );
    m.insert(
        "seeing_berger1972",
        "Ways of seeing. How we look at paintings and images, the oil painting tradition, publicity and the visual language of advertising, composition, the relation between seeing and knowing, the art of the past reproduced as commodity, drawings and nudes.",
    );
    m
}
