//! Species-selection + registry QA tests. Run with
//! `cargo test -p shelf-core --release` (release: several species are heavy
//! in debug builds).
//!
//! There is no word matching any more: selection is digest-indexed over the
//! registry, with the golden-set pins as the only human override. These
//! tests pin down exactly that contract.

use shelf_core::cover::{make_cover, to_png, CoverJob};
use shelf_core::corpus::{book_text, BOOKS};
use shelf_core::engines;
use shelf_core::palette::palette;
use shelf_core::pcg::Pcg64;

#[test]
fn registry_is_well_formed() {
    let reg = engines::registry();
    assert!(reg.len() >= 17, "the 17 classic species must always be present");
    // names unique
    let mut seen = std::collections::HashSet::new();
    for d in reg {
        assert!(
            seen.insert(d.name),
            "duplicate species name: {}",
            d.name
        );
        assert!(!d.label.is_empty(), "{} has no credit line", d.name);
        assert!(
            !d.families.is_empty(),
            "{} lists no palette families",
            d.name
        );
        for f in d.families {
            assert!(palette(f).is_some(), "{} names unknown palette {}", d.name, f);
        }
    }
    // ids are stable positions: by_id(i).name == registry()[i].name
    for (i, d) in reg.iter().enumerate() {
        assert_eq!(engines::by_id(i).unwrap().name, d.name);
    }
    assert!(engines::by_name("reaction_diffusion").is_some());
    assert!(engines::by_name("no_such_species").is_none());
}

#[test]
fn classic_species_keep_their_ids() {
    // append-only registry: the first 17 ids are the classic species in
    // their historical order. A reshuffle would change every existing
    // book's cover silently.
    let classic = [
        "reaction_diffusion", "strange_attractor", "dag_network", "fbm_contour",
        "flow_field", "hilbert", "dla", "physarum", "harmonograph",
        "circle_packing", "type_river", "recursive_subdivision", "lattice",
        "lineage", "swarm", "dapple", "genome",
    ];
    for (i, name) in classic.iter().enumerate() {
        assert_eq!(
            engines::by_id(i).unwrap().name,
            *name,
            "registry id {i} must stay {name} (append-only rule)"
        );
    }
}

#[test]
fn every_palette_has_at_least_one_species() {
    // an orphaned palette can never appear on any cover — dead configuration
    for p in shelf_core::palette::PALETTES.iter() {
        let used = engines::registry()
            .iter()
            .any(|d| d.families.contains(&p.name));
        assert!(used, "palette {} is orphaned (no species uses it)", p.name);
    }
}

#[test]
fn seed_selection_spreads_across_species() {
    // The whole point of the registry: many books -> many different design
    // directions. Simulate books (each with its own text, like real books)
    // and demand the digest-indexed selection covers the registry broadly
    // and evenly. Draw count scales with the registry size so the coupon-
    // collector expectation E[unhit] = N*e^(-n/N) stays well under the 2%
    // slack: at 8 draws/species E[unhit] ~= N*e^-8 ~ 0.17, so any unhit
    // mass beyond slack is real selection bias, not statistics.
    let reg = engines::registry();
    let n = std::cmp::max(2000usize, 8 * reg.len());
    let mut hits = vec![0usize; reg.len()];
    for i in 0..n {
        let job = CoverJob {
            title: "Some Book",
            author: "An Author",
            year: Some(1900 + (i % 120) as i32),
            text: &format!("this book is about subject number {i}; every book differs"),
            variant: 0,
        };
        let plan = shelf_core::cover::plan(&job);
        let id = reg
            .iter()
            .position(|d| d.name == plan.engine)
            .expect("plan names a registry species");
        hits[id] += 1;
    }
    // with n draws over len species, every species should be hit at least
    // once with overwhelming probability (coupon-collector); allow a slack
    // of 2% uncovered at most — a broken modulo (always 0) fails hard.
    let unhit = hits.iter().filter(|&&h| h == 0).count();
    assert!(
        unhit * 100 <= reg.len() * 2,
        "{unhit}/{} species never chosen — selection is not spreading",
        reg.len()
    );
    // and no single species may dominate: chi-square style sanity,
    // expected share = n/len; allow 4x
    let expected = n as f64 / reg.len() as f64;
    let max = *hits.iter().max().unwrap() as f64;
    assert!(
        max <= expected * 4.0,
        "one species took {max} of {n} draws (expected ~{expected}) — selection is biased"
    );
}

#[test]
fn golden_set_pins_win_over_the_seed() {
    // the user-approved covers keep their species, whatever the digest says
    for b in BOOKS {
        let pinned = shelf_core::pins::pin_for(b.title, b.author);
        let job = CoverJob {
            title: b.title,
            author: b.author,
            year: Some(b.year),
            text: "irrelevant to species choice",
            variant: 0,
        };
        let info = shelf_core::cover::cover_info(&job);
        if let Some(engine) = pinned {
            assert_eq!(
                info.engine, engine,
                "{}: golden-set pin must win (want {engine}, got {})",
                b.slug, info.engine
            );
            assert_eq!(info.routed_by, "pinned");
        } else {
            assert_eq!(info.routed_by, "seed");
        }
    }
}

#[test]
fn probes_and_variants_change_the_species() {
    // the taste curator searches alternatives; a different probe or take
    // must be a different digest, and therefore (usually) a different
    // species — otherwise "another take" would be pointless. One book can
    // land on the same species twice by chance (1/registry.len per pair),
    // so the test is statistical over the whole corpus: a broken reseed
    // keeps EVERY book's species; a working reseed changes most.
    let mut changed = 0usize;
    let mut species_seen = std::collections::HashSet::new();
    for b in BOOKS {
        let text = book_text(b.slug);
        let job = |variant: u32| CoverJob {
            title: b.title,
            author: b.author,
            year: Some(b.year),
            text: &text,
            variant,
        };
        let p0 = shelf_core::cover::plan(&job(0));
        let p1 = shelf_core::cover::plan_probe(&job(0), 1);
        let p2 = shelf_core::cover::plan(&job(2));
        assert_ne!(p0.seed_hex, p1.seed_hex, "probe must reseed");
        assert_ne!(p0.seed_hex, p2.seed_hex, "variant must reseed");
        species_seen.insert(p0.engine.clone());
        species_seen.insert(p1.engine.clone());
        species_seen.insert(p2.engine.clone());
        if p0.engine != p1.engine || p0.engine != p2.engine {
            changed += 1;
        }
    }
    assert!(
        changed >= BOOKS.len() / 2,
        "only {changed}/{} books ever change species across probes/variants — reseed is suspect",
        BOOKS.len()
    );
    assert!(
        species_seen.len() >= 6,
        "the corpus exercised only {} species — selection is not spreading",
        species_seen.len()
    );
}

#[test]
fn covers_are_deterministic() {
    let b = &BOOKS[0];
    let text = book_text(b.slug);
    let job = || CoverJob {
        title: b.title,
        author: b.author,
        year: Some(b.year),
        text: &text,
        variant: 0,
    };
    let (a, ia) = make_cover(&job());
    let (b2, ib) = make_cover(&job());
    assert_eq!(ia.seed, ib.seed);
    assert_eq!(to_png(&a), to_png(&b2));
}

#[test]
fn variant_shift_changes_the_cover() {
    let b = &BOOKS[0];
    let text = book_text(b.slug);
    let j0 = CoverJob { title: b.title, author: b.author, year: Some(b.year), text: &text, variant: 0 };
    let j1 = CoverJob { title: b.title, author: b.author, year: Some(b.year), text: &text, variant: 3 };
    let (img0, i0) = make_cover(&j0);
    let (img1, i1) = make_cover(&j1);
    assert_ne!(i0.seed, i1.seed);
    assert_ne!(to_png(&img0), to_png(&img1));
}

#[test]
fn every_engine_renders_ink() {
    // QA: every species must render a 1200x1200 art square with visible ink
    for (i, def) in engines::registry().iter().enumerate() {
        let pal = palette(def.families[0]).expect("palette");
        let mut rng = Pcg64::new(0xC0FFEE + i as u64, 0xBEEF);
        let art = engines::render(def.name, &mut rng, pal)
            .unwrap_or_else(|| panic!("species {} failed to render", def.name));
        assert_eq!((art.width(), art.height()), (1200, 1200));
        let img = shelf_core::canvas::pixmap_to_image(&art);
        let mut inked = 0usize;
        for y in (30..1170).step_by(3) {
            for x in (30..1170).step_by(3) {
                if img.get_pixel(x, y).0[3] > 0 {
                    inked += 1;
                }
            }
        }
        assert!(
            inked > 60,
            "species {} rendered too little ink ({} visible samples)",
            def.name,
            inked
        );
    }
}

#[test]
fn full_cover_pipeline_is_valid() {
    let b = &BOOKS[0];
    let text = book_text(b.slug);
    let job = CoverJob {
        title: "The Chemical Basis of Morphogenesis",
        author: "A. M. Turing",
        year: Some(1952),
        text: &text,
        variant: 0,
    };
    let (img, info) = make_cover(&job);
    assert_eq!((img.width(), img.height()), (720, 1080));
    // pinned: the Turing book keeps its approved reaction-diffusion species
    assert_eq!(info.engine, "reaction_diffusion");
    assert_eq!(info.routed_by, "pinned");
    assert!(img.get_pixel(3, 3).0[3] == 255);
    let paper = *img.get_pixel(3, 3);
    let mut inked = 0usize;
    for y in (150..800).step_by(7) {
        for x in (90..600).step_by(7) {
            let p = img.get_pixel(x, y);
            let d = (p.0[0] as i32 - paper.0[0] as i32).abs()
                + (p.0[1] as i32 - paper.0[1] as i32).abs()
                + (p.0[2] as i32 - paper.0[2] as i32).abs();
            if d > 40 {
                inked += 1;
            }
        }
    }
    assert!(inked > 40, "cover rendered too little ink ({inked} samples)");
}

#[test]
fn filename_parsing() {
    let (t, a, y) = shelf_core::cover::guess_from_filename(
        "The Chemical Basis of Morphogenesis - Turing 1952",
    );
    assert_eq!(t, "The Chemical Basis of Morphogenesis");
    assert_eq!(a, "Turing");
    assert_eq!(y, Some(1952));
    let (t, _, y) = shelf_core::cover::guess_from_filename("just_a_book");
    assert_eq!(t, "just_a_book");
    assert_eq!(y, None);
}
