//! Recapture the three full-cover pipeline hashes at the final registry
//! size (511 species). Prints `("slug", variant, "hash"),` lines to splice
//! into COVER_HASHES in crates/core/tests/regress.rs.
//!
//! Run: cargo run --release --example recapture --bin recapture? — no,
//! simplest: cargo run --release --bin recapture from crates/core.

use sha2::{Digest, Sha256};
use shelf_core::corpus::{book_text, BOOKS};
use shelf_core::cover::{make_cover, CoverJob};

fn hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    format!("{:x}", h.finalize())
}

fn main() {
    for (slug, variant) in [("turing1952", 0u32), ("turing1952", 1), ("chaos_gleick1987", 0)] {
        let b = BOOKS.iter().find(|b| b.slug == slug).expect("slug");
        let text = book_text(b.slug);
        let job = CoverJob {
            title: b.title,
            author: b.author,
            year: Some(b.year),
            text: &text,
            variant,
        };
        let (img, info) = make_cover(&job);
        println!(
            "    (\"{}\", {}, \"{}\"),  // engine {} / palette {}",
            slug, variant, hex(img.as_raw()), info.engine, info.palette
        );
    }
}
