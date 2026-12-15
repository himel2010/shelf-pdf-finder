# SPECIES WAVE BRIEF — the shared contract

You are one wave of the Shelf cover atelier. You will add design species
(procedural cover algorithms) to a Rust engine registry. Read this file
COMPLETELY before writing code, then follow the species specs given in
your task prompt.

## What a species is

A species is a named algorithm with a documented visual language. The same
species always draws in the same visual language; the seed (rng) varies the
parameters inside that language. Two different species must be
**macro-distinct**: a person glancing at two covers should say "these came
from different design directions" — different mark geometry, different
space organization, different density rhythm. NOT the same idea with a
parameter tweak.

Aesthetic: *Kat the Poet Engineer* — scientific-poetic plate illustrations,
ink on paper, quiet and editorial. Mostly monochrome ink with ONE restrained
accent. Think: museum specimen plates, instrument drawings, generative
poetry. NOT clipart, NOT loud colors, NOT busy decoration.

## The art square

- Every species renders a 1200×1200 transparent Pixmap via
  `super::art_pixmap()` — the bookbinder chrome pastes it onto the cover.
- Work in LOGICAL 600×600 coordinates and scale every draw call with
  `super::s2(x)`. (s2 multiplies by 2.)
- Leave the outer 5% margin breathing: content lives in ~30..570.
- The paper shows through: you draw INK ONLY (transparent background).
  Never fill the whole square opaquely. (Filling with pal.paper color to
  occlude layers is legal and neutral to the gate.)

## Hard API contract (copy these signatures exactly)

```rust
use super::{art_pixmap, s2, EngineDef};
use crate::canvas;          // drawing primitives
use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::Pixmap;

pub fn species_name(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // ... draw with rng and pal ...
    pm
}

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "species_name",
        label: "CREDIT LINE - REFERENCE YEAR",
        families: &["bone", "ivory"],
        draw: species_name,
    },
    // ... one entry per species, in manifest order
];
```

`EngineDef { pub name: &'static str, pub label: &'static str,
pub families: &'static [&'static str], pub draw: fn(&mut Pcg64, &Palette) -> Pixmap }`

## Canvas primitives (all in `crate::canvas`)

```rust
pub fn solid(c: Rgb) -> Paint<'static>            // opaque paint from a color
pub fn solid_a(c: Rgb, alpha: f32) -> Paint<'static>  // translucent (alpha 0..1)
pub fn line(pm, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, paint: &Paint)
pub fn polyline(pm, pts: &[(f32, f32)], w: f32, paint: &Paint)
pub fn fill_circle(pm, x: f32, y: f32, r: f32, paint: &Paint)
pub fn stroke_circle(pm, x: f32, y: f32, r: f32, w: f32, paint: &Paint)
pub fn fill_rect(pm, x: f32, y: f32, w: f32, h: f32, paint: &Paint)
pub fn stroke_rect(pm, x: f32, y: f32, w: f32, h: f32, lw: f32, paint: &Paint)
pub fn fill_rounded_rect(pm, x: f32, y: f32, w: f32, h: f32, r: f32, paint: &Paint)
pub fn quad_edge_points(x0, y0, x1, y1, rad: f32, n: usize) -> Vec<(f32, f32)>
pub fn stroke_quad_curve(pm, x0, y0, x1, y1, rad: f32, w: f32, paint: &Paint)
pub fn fbm(rng: &mut Pcg64, size: usize, octaves: usize, base: usize) -> Vec<f32>  // size×size fBm field 0..1
pub fn sample_bilinear(f: &[f32], w: usize, h: usize, x: f32, y: f32) -> f32
pub fn contour_segments(field: &[f32], w: usize, h: usize, level: f32) -> Vec<(f32,f32,f32,f32)>
pub fn contour_levels(field: &[f32], qs: &[f64]) -> Vec<f32>   // quantile levels
pub fn quantile(field: &[f32], q: f64) -> f32
pub fn box_blur3(src: &[f32], w: usize, h: usize) -> Vec<f32>
```
All x/y/w/r are in canvas pixels — wrap logical values with `s2()`.
Colors: `pal.ink` (the mark color), `pal.accent` (rare highlight),
`pal.muted` (supporting tone). Use `canvas::solid(pal.ink)` etc.
Palette fields are of type Rgb (copy). Paints are built via solid/solid_a.

## PCG64 rng (the ONLY randomness)

```rust
rng.f64() -> f64                    // uniform [0,1)
rng.uniform(a, b) -> f64           // uniform [a,b)
rng.uniform_f32(a, b) -> f32
rng.int(lo, hi) -> i64             // [lo, hi) — exclusive upper bound
rng.below(n: usize) -> usize       // index 0..n
rng.choose(&[T]) -> &T              // pick element
rng.bernoulli(p: f64) -> bool
rng.sample_indices(n: usize, k: usize) -> Vec<usize>  // k distinct of 0..n
rng.next_u64() -> u64
```
Every parameter choice must come from `rng`. NO other randomness source, no
system time, no HashMap iteration order (use Vec / sort where order matters).
NEVER call `f(rng, ..., rng.anything())` in one call — a double mutable
borrow is a compile error. Hoist the rng draw into a local first.

## Palette families (choose 2–4 per species, fit its character)

bone ivory oxblood indigo forest coldblue ice charcoal warmgray night
meadow destijl sakura verdigris ultramarine sepia abyss moss carnelian
glacier plum salt rye noir
(bone/ivory/warmgray/sepia/noir are near-monochrome; indigo/charcoal/night/
abyss are dark-paper; the rest are muted color stories.)

Across your whole file use at least 12 DIFFERENT palette families.

## Quality gate (taste) — design within these bounds

The curator composites the art on palette paper and measures ink. A species
that renders beautifully but always fails the gate never ships. Design for:

- ink coverage 2%–50% of the plate (never under 1.2% — "blank" veto)
- composition spread over at least half the 8×8 spatial grid
- balance: ink centroid near the plate centre (not one corner)
- no huge dead zones (largest empty 8×8 block < 60% of plate)
- structure: real stroke variation (not a flat wash, not pure noise)

Practical rules: compose FULL-PLATE (let marks reach into all quadrants),
vary mark density, avoid a single tiny figure in the middle, avoid covering
>70% with opaque ink. Primary marks: stroke width >= 1.2 logical px
(i.e. s2(1.2)) at alpha >= 0.5. Washes via solid_a(pal.ink, 0.05..0.25).

## Determinism rules

- Same (rng, palette) in → same pixels out. No wall clock, no global state.
- The rng stream must actually influence output: at least 3 seed-derived
  parameters per species (positions, counts, angles...).
- Render budget: stay under ~150 ms typical (a few thousand strokes, or
  grid fields up to ~220×220). No unbounded loops.

## Non-vacuous unit tests (REQUIRED in your file)

```rust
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
                if v.ok { pass += 1; }
            }
            assert!(pass >= 2,
                "{} failed the taste gate on {} of 3 seeds", def.name, 3 - pass);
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
        assert_eq!(DEFS.len(), NNN, "must contribute exactly NNN species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
```

## What NOT to do

- No text, no letters, no digits, no glyphs anywhere in the art square.
- No species that is a parameter tweak of another species in ANY school.
- Do not add `mod` declarations anywhere — you write ONE file only.
- Do not modify any other file. Do NOT run cargo or any git command (the
  integrator compiles and commits).
- Do not use `std::time`, `rand`, or any crate other than what is imported.
- Keep every species function `pub fn` with the exact signature above.

## File hygiene

- Your file: `crates/core/src/engines/SLOT.rs` (given in your prompt).
- Header comment: school name + one-paragraph design-language statement.
- Order: helper fns (private) first, then species fns in manifest order,
  then `pub const DEFS`, then `#[cfg(test)] mod tests`.
- No `unsafe`. No panics in normal operation (use clamp / max(1)).
- f32 for coordinates, f64 for math where natural; cast deliberately.
- If the file is too long for one Write: end part 1 with the marker comment
  `// __CHUNK2__`, then use Edit to replace that marker with the next chunk
  (ending in `// __CHUNK3__` if needed). The file must be complete and
  syntactically valid Rust at the end.
