//! The golden set — covers the user explicitly approved, as data.
//!
//! Word matching is gone: a book's species is chosen by its seed over the
//! registry, so every book meets a different design direction. The single
//! exception is this table. Each entry is a human decision, verbatim from
//! the atlas verdict rounds ("PIN-R4", "PIN-R5", "the rejected one is
//! really good", "Chimera is also pretty good", "A Self-Made Tapestry is
//! very good"). Pinning the species keeps the praised cover reproducible
//! while its parameters still vary with the seed and the take.
//!
//! Matching: case-insensitive substring of the TITLE or AUTHOR. The table
//! is small and hand-auditable, exactly like a curator's index card box.

/// (needle, engine name). First hit wins.
///
pub static PINS: &[(&str, &str)] = &[
    // -- PIN-R4 / PIN-REJECT: the round-4 covers the user fished back --
    ("crystals and crystal growing", "dla"),
    ("ways of seeing", "recursive_subdivision"),
    ("a mathematician's apology", "circle_packing"),
    ("the road to reality", "mandelbrot"),
    ("astrolabe", "dial"),
    ("zen mind", "aura"),
    ("american quilt", "quilt"),
    // -- PIN-R5: confirmed good --
    ("girih", "chimera"), // "Chimera is also pretty good"
    ("curves of life", "spirograph"),
    ("a self-made tapestry", "strata"), // "very good"
    // -- KEEP-R4/R5: round-6 shelf, user-approved overall --
    ("the chemical basis of morphogenesis", "reaction_diffusion"),
    ("on the sensations of tone", "harmonograph"),
    ("string figures", "string_art"),
    ("a new kind of science", "ca_rule"),
    ("symmetry", "harmonics"),
    ("reading the rocks", "strata"),
    ("mazes", "labyrinth"),
    ("the story of my life", "braille"),
    ("flocks", "langton"),
];

/// Resolve a book to its pinned species, if any.
pub fn pin_for(title: &str, author: &str) -> Option<&'static str> {
    let t = title.to_lowercase();
    let a = author.to_lowercase();
    PINS.iter().find_map(|(needle, engine)| {
        if t.contains(needle) || a.contains(needle) {
            Some(*engine)
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_resolve_to_real_species() {
        // every pin must name a species that exists in the registry —
        // a pin pointing at a missing engine would silently fall back
        // to seed selection, breaking the golden-set promise
        for (needle, engine) in PINS {
            assert!(
                crate::engines::by_name(engine).is_some(),
                "pin '{needle}' -> unknown engine '{engine}'"
            );
        }
    }

    #[test]
    fn titles_match_their_pins() {
        assert_eq!(pin_for("Ways of Seeing", "John Berger"), Some("recursive_subdivision"));
        assert_eq!(
            pin_for("A Mathematician's Apology", "G. H. Hardy"),
            Some("circle_packing")
        );
        // not in the golden set -> seed selection
        assert_eq!(pin_for("Some Unknown Book", "Nobody"), None);
    }
}
