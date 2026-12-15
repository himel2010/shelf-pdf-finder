//! The engine registry — one table of record for every design species.
//!
//! A species is a named algorithm with a documented visual language (see
//! docs/DESIGN_LANGUAGES.md). Selection is seed-based: the book's SHA-256
//! digest indexes the registry, so any two books almost always meet two
//! different design directions. There is no word matching anywhere —
//! the only text-driven choices left are the human PINS in crate::pins
//! (the golden set: covers the user explicitly approved).
//!
//! Registry order is append-only: ids are stable forever, locked by the
//! golden-hash tests. Files contribute a `DEFS` slice each; `registry()`
//! stitches them in source order.

pub mod legacy;
pub mod modern;

pub mod s01a_ports2;
pub mod s01b_ports3;
pub mod s01c_ports4a;
pub mod s01d_ports4b;
pub mod s02_field_a;
pub mod s02_field_b;
pub mod s02_field_c;
pub mod s03_growth_a;
pub mod s03_growth_b;
pub mod s04_grid_b;
pub mod s04_lattice_a2;
pub mod s05_flow;
pub mod s15_textile;
pub mod s17_cosmos;
pub mod s18_attractor;
pub mod s19_op;
pub mod s20_wave;
pub mod s21_diagram;
pub mod s22_carto;
pub mod s23_type;
pub mod s24_organic;
pub mod s25_music;
pub mod s26_mono;
pub mod s27_curve;
pub mod s08_geometry_a;
pub mod s08_geometry_b;

use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::Pixmap;

/// Art square: logical 600 px, rendered at 2x supersampling.
pub const ART: f32 = 600.0;
pub const SS: u32 = 2;
pub const ARTSS: u32 = (ART as u32) * SS; // 1200

pub fn art_pixmap() -> Pixmap {
    Pixmap::new(ARTSS, ARTSS).expect("art pixmap")
}

#[inline]
pub fn s2(v: f32) -> f32 {
    v * SS as f32
}

/// One design species: the draw fn plus its editorial identity.
#[derive(Clone, Copy)]
pub struct EngineDef {
    /// Stable, unique, snake_case — also the provenance key on disk.
    pub name: &'static str,
    /// Credit line printed under the art square (specimen-plate style).
    pub label: &'static str,
    /// Palette families allowed for this species (seed picks among them).
    pub families: &'static [&'static str],
    /// The algorithm. Same rng stream + palette in, same pixels out.
    pub draw: fn(&mut Pcg64, &Palette) -> Pixmap,
}

/// The twelve round-3 engines plus the five round-1/2 engines, byte-identical
/// to the covers already shipped on users' disks (golden-hash locked).
pub static CLASSIC: &[EngineDef] = &[
    EngineDef { name: "reaction_diffusion",
        label: "GRAY-SCOTT REACTION-DIFFUSION - TURING 1952",
        families: &["bone", "ivory", "noir", "sakura"],
        draw: modern::reaction_diffusion },
    EngineDef { name: "strange_attractor",
        label: "CLIFFORD STRANGE ATTRACTOR - OCCUPANCY MAP",
        families: &["oxblood", "abyss"],
        draw: modern::strange_attractor },
    EngineDef { name: "dag_network",
        label: "DIRECTED ACYCLIC GRAPH - CAUSAL DIAGRAM",
        families: &["indigo", "ultramarine"],
        draw: modern::dag_network },
    EngineDef { name: "fbm_contour",
        label: "FRACTIONAL BROWNIAN CONTOURS - DOMAIN-WARPED",
        families: &["forest", "moss"],
        draw: modern::fbm_contour },
    EngineDef { name: "flow_field",
        label: "CURL-NOISE FLOW FIELD - 900 STREAMLINES",
        families: &["coldblue", "glacier"],
        draw: modern::flow_field },
    EngineDef { name: "hilbert",
        label: "HILBERT SPACE-FILLING CURVE - ORDER 6",
        families: &["ivory", "bone", "plum"],
        draw: modern::hilbert },
    EngineDef { name: "dla",
        label: "DIFFUSION-LIMITED AGGREGATION - WITTEN-SANDER 1981",
        families: &["ice", "salt"],
        draw: modern::dla },
    EngineDef { name: "physarum",
        label: "PHYSARUM TRANSPORT NETWORK - AGENT MODEL",
        families: &["charcoal", "carnelian"],
        draw: modern::physarum },
    EngineDef { name: "harmonograph",
        label: "DAMPED HARMONOGRAPH - TWO PENDULUMS",
        families: &["warmgray", "ivory", "sepia"],
        draw: modern::harmonograph },
    EngineDef { name: "circle_packing",
        label: "APOLLONIAN CIRCLE PACKING - RANDOM TANGENT",
        families: &["night", "rye"],
        draw: modern::circle_packing },
    EngineDef { name: "type_river",
        label: "TYPE RIVER COMPOSITION - FREE VERSE",
        families: &["meadow", "sakura"],
        draw: modern::type_river },
    EngineDef { name: "recursive_subdivision",
        label: "RECURSIVE SUBDIVISION - AFTER DE STIJL",
        families: &["destijl", "verdigris"],
        draw: modern::recursive_subdivision },
    // ---- legacy round-1/2 species, kept in the library ----
    EngineDef { name: "lattice",
        label: "ELEMENTARY CELLULAR AUTOMATON - SPACETIME DIAGRAM",
        families: &["bone", "ivory", "noir"],
        draw: legacy::lattice },
    EngineDef { name: "lineage",
        label: "STOCHASTIC L-SYSTEM - LINDENMAYER 1968",
        families: &["ivory", "bone", "rye"],
        draw: legacy::lineage },
    EngineDef { name: "swarm",
        label: "BOIDS - REYNOLDS 1987",
        families: &["ice", "coldblue", "ultramarine"],
        draw: legacy::swarm },
    EngineDef { name: "dapple",
        label: "GRAY-SCOTT HALFTONE - TURING 1952",
        families: &["bone", "ivory", "sepia"],
        draw: legacy::dapple },
    EngineDef { name: "genome",
        label: "NEAT-STYLE NETWORK - STANLEY 2002",
        families: &["forest", "meadow", "verdigris"],
        draw: legacy::genome },
];

static REGISTRY: std::sync::OnceLock<Vec<EngineDef>> = std::sync::OnceLock::new();

/// Every species in id order. Append-only: see the module docs.
pub fn registry() -> &'static [EngineDef] {
    REGISTRY.get_or_init(build_registry).as_slice()
}

fn build_registry() -> Vec<EngineDef> {
    let mut v: Vec<EngineDef> = Vec::new();
    v.extend_from_slice(CLASSIC);
    v.extend_from_slice(s01a_ports2::DEFS);
    v.extend_from_slice(s01b_ports3::DEFS);
    v.extend_from_slice(s01c_ports4a::DEFS);
    v.extend_from_slice(s01d_ports4b::DEFS);
    v.extend_from_slice(s02_field_a::DEFS);
    v.extend_from_slice(s02_field_b::DEFS);
    v.extend_from_slice(s02_field_c::DEFS);
    v.extend_from_slice(s03_growth_a::DEFS);
    v.extend_from_slice(s03_growth_b::DEFS);
    v.extend_from_slice(s04_grid_b::DEFS);
    v.extend_from_slice(s04_lattice_a2::DEFS);
    v.extend_from_slice(s05_flow::DEFS);
    v.extend_from_slice(s15_textile::DEFS);
    v.extend_from_slice(s17_cosmos::DEFS);
    v.extend_from_slice(s18_attractor::DEFS);
    v.extend_from_slice(s19_op::DEFS);
    v.extend_from_slice(s20_wave::DEFS);
    v.extend_from_slice(s21_diagram::DEFS);
    v.extend_from_slice(s22_carto::DEFS);
    v.extend_from_slice(s23_type::DEFS);
    v.extend_from_slice(s24_organic::DEFS);
    v.extend_from_slice(s25_music::DEFS);
    v.extend_from_slice(s26_mono::DEFS);
    v.extend_from_slice(s27_curve::DEFS);
    v.extend_from_slice(s08_geometry_a::DEFS);
    v.extend_from_slice(s08_geometry_b::DEFS);
    v
}

/// Number of species — the cover seed indexes into this range.
pub fn count() -> usize {
    registry().len()
}

/// Species by stable id (0..count).
pub fn by_id(id: usize) -> Option<&'static EngineDef> {
    registry().get(id % registry().len().max(1))
}

/// Species by name (provenance lookup for cached covers).
pub fn by_name(name: &str) -> Option<&'static EngineDef> {
    registry().iter().find(|e| e.name == name)
}

/// Render the art square (1200x1200, transparent) for one species by name.
pub fn render(engine: &str, rng: &mut Pcg64, pal: &Palette) -> Option<Pixmap> {
    by_name(engine).map(|e| (e.draw)(rng, pal))
}

/// Render by stable id.
pub fn render_id(id: usize, rng: &mut Pcg64, pal: &Palette) -> Option<Pixmap> {
    by_id(id).map(|e| (e.draw)(rng, pal))
}
