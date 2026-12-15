//! The demo corpus — twelve books spanning twelve fields, used by the tests
//! and the `atlas` reference binary to verify the two-stage pipeline.

use crate::cover::demo_blurbs;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Clone)]
pub struct CorpusDoc {
    pub title: String,
    pub author: String,
    pub year: i32,
    pub text: String,
}

#[derive(Clone)]
pub struct DemoBook {
    pub no: usize,
    pub slug: &'static str,
    pub title: &'static str,
    pub author: &'static str,
    pub year: i32,
    pub expect: &'static str,
}

pub fn corpus() -> HashMap<String, CorpusDoc> {
    serde_json::from_str(include_str!("../assets/corpus.json"))
        .expect("embedded corpus.json")
}

pub static BOOKS: &[DemoBook] = &[
    DemoBook { no: 1, slug: "turing1952", title: "The Chemical Basis of Morphogenesis",
        author: "A. M. Turing", year: 1952, expect: "reaction_diffusion" },
    DemoBook { no: 2, slug: "chaos_gleick1987", title: "Chaos: Making a New Science",
        author: "James Gleick", year: 1987, expect: "strange_attractor" },
    DemoBook { no: 3, slug: "why_pearl2018", title: "The Book of Why",
        author: "Judea Pearl", year: 2018, expect: "dag_network" },
    DemoBook { no: 4, slug: "fractal_mandelbrot1982", title: "The Fractal Geometry of Nature",
        author: "Benoit Mandelbrot", year: 1982, expect: "fbm_contour" },
    DemoBook { no: 5, slug: "waves_bascom1964", title: "Waves and Beaches",
        author: "Willard Bascom", year: 1964, expect: "flow_field" },
    DemoBook { no: 6, slug: "geb_hofstadter1979", title: "Godel, Escher, Bach",
        author: "Douglas Hofstadter", year: 1979, expect: "hilbert" },
    DemoBook { no: 7, slug: "crystals_holden1960", title: "Crystals and Crystal Growing",
        author: "Alan Holden & Phylis Singer", year: 1960, expect: "dla" },
    DemoBook { no: 8, slug: "cities_jacobs1961", title: "The Death and Life of Great American Cities",
        author: "Jane Jacobs", year: 1961, expect: "physarum" },
    DemoBook { no: 9, slug: "tone_helmholtz1863", title: "On the Sensations of Tone",
        author: "Hermann von Helmholtz", year: 1863, expect: "harmonograph" },
    DemoBook { no: 10, slug: "apology_hardy1940", title: "A Mathematician's Apology",
        author: "G. H. Hardy", year: 1940, expect: "circle_packing" },
    DemoBook { no: 11, slug: "grass_whitman1855", title: "Leaves of Grass",
        author: "Walt Whitman", year: 1855, expect: "type_river" },
    DemoBook { no: 12, slug: "seeing_berger1972", title: "Ways of Seeing",
        author: "John Berger", year: 1972, expect: "recursive_subdivision" },
];

/// Text used for routing each demo book: the real abstract when we have it
/// (corpus.json), otherwise the representative blurb.
pub fn book_text(slug: &str) -> String {
    if let Some(doc) = corpus().get(slug) {
        return doc.text.clone();
    }
    demo_blurbs()
        .get(slug)
        .map(|s| s.to_string())
        .unwrap_or_default()
}
