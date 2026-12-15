//! shelf-core — deterministic procedural PDF-cover generation, seed-based
//! species selection, extraction and library indexing. Code only, no AI
//! anywhere.
//!
//! Top-level flow:
//!
//!   PDF text ──► SHA-256 digest ──► species index (registry) + palette
//!           ──► PCG64 ──► every species parameter
//!           ──► bookbinder chrome ──► 720x1080 cover PNG
//!
//! No word matching: the digest chooses the design direction (the only
//! exceptions are the human golden-set pins). Same text in, same pixels
//! out — forever.

pub mod canvas;
pub mod chrome;
pub mod corpus;
pub mod cover;
pub mod db;
pub mod engines;
pub mod extract;
pub mod fonts;
pub mod library;
pub mod palette;
pub mod pcg;
pub mod pins;
pub mod scan;
pub mod taste;
