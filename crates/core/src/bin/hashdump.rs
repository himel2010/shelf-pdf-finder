//! Maintenance: re-capture the full-pipeline golden hashes in
//! tests/regress.rs after a DELIBERATE output change (document the reason
//! in the commit that bumps them).
//!
//!     cargo run -p shelf-core --release --bin hashdump

use sha2::{Digest, Sha256};
use shelf_core::corpus::{book_text, BOOKS};

fn main() {
    let jobs: &[(&str, u32)] = &[("turing1952", 0), ("turing1952", 1), ("chaos_gleick1987", 0)];
    for (slug, variant) in jobs {
        let b = BOOKS.iter().find(|b| b.slug == *slug).expect("book");
        let text = book_text(b.slug);
        let (img, info) = shelf_core::cover::make_cover(&shelf_core::cover::CoverJob {
            title: b.title,
            author: b.author,
            year: Some(b.year),
            text: &text,
            variant: *variant,
        });
        let mut h = Sha256::new();
        h.update(img.as_raw());
        println!(
            "    (\"{slug}\", {variant}, \"{:x}\"), // {} / {}",
            h.finalize(),
            info.engine,
            info.routed_by
        );
    }
}
