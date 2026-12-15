//! `bench` — performance scorecard harness (see shelf/PERF.md).
//!
//! Generates a synthetic corpus of K directories × M tiny `.pdf` files,
//! then times the phases the desktop app actually runs:
//!
//!   1. cold walk        — `scan::scan_pdfs` over the corpus (jwalk, parallel)
//!   2. metadata upsert  — one transaction into a fresh SQLite database
//!   3. warm walk        — second walk (OS page cache is hot; nothing changed)
//!   4. warm upsert      — reconcile the same metadata again (all "unchanged")
//!   5. full listing     — `db::all_books`
//!   6. title filter     — in-memory substring filter (P50 of 100 runs)
//!
//! Usage:
//! ```text
//! cargo run -p shelf-core --release --bin bench [dirs] [files]
//! ```
//! Defaults: 20 dirs × 500 files = 10,000 files.
//! Only measures discovery/metadata — text extraction runs on real PDFs only.

use rusqlite::Connection;
use shelf_core::db;
use shelf_core::scan;
use std::time::{Duration, Instant};

fn fmt_ms(d: Duration) -> String {
    let ms = d.as_secs_f64() * 1000.0;
    if ms >= 1000.0 {
        format!("{:.2} s", ms / 1000.0)
    } else {
        format!("{:.1} ms", ms)
    }
}

fn fmt_per(d: Duration, n: usize) -> String {
    if n == 0 {
        "-".to_string()
    } else {
        format!("{:.2} µs/file", d.as_secs_f64() * 1e6 / n as f64)
    }
}

fn generate_corpus(root: &std::path::Path, dirs: usize, files: usize) -> usize {
    let mut n = 0usize;
    for d in 0..dirs {
        let dir = root.join(format!("shelf_{:03}", d));
        std::fs::create_dir_all(&dir).expect("mkdir");
        for f in 0..files {
            let path = dir.join(format!(
                "The Book of {:05} - Author {:02} 19{:02}.pdf",
                d * files + f,
                f % 20,
                f % 90
            ));
            std::fs::write(
                &path,
                "shelf bench synthetic pdf (discovery only, not a real pdf)\n",
            )
            .expect("write file");
            n += 1;
        }
    }
    n
}

fn metadata_for(paths: &[String]) -> Vec<(String, u64, i64)> {
    let mut out = Vec::with_capacity(paths.len());
    for p in paths {
        let md = std::fs::metadata(p).expect("metadata");
        let mtime = md
            .modified()
            .expect("mtime")
            .duration_since(std::time::UNIX_EPOCH)
            .expect("mtime epoch")
            .as_secs() as i64;
        out.push((p.clone(), md.len(), mtime));
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dirs: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(20);
    let files: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(500);
    let root = std::env::temp_dir().join(format!("shelf_bench_{}", std::process::id()));
    let root_str = root.to_string_lossy().into_owned();

    println!("Shelf bench — synthetic corpus: {dirs} dirs × {files} files (default 20×500 = 10,000)");

    // ---- 1) corpus -----------------------------------------------------
    let t = Instant::now();
    let n = generate_corpus(&root, dirs, files);
    println!("corpus:      {:>7} files in {}", n, fmt_ms(t.elapsed()));

    // ---- 2) cold walk ----------------------------------------------------
    let t = Instant::now();
    let found = scan::scan_pdfs(&root_str);
    let walk_cold = t.elapsed();
    assert_eq!(found.len(), n, "walker must find every synthetic pdf");
    println!("cold walk:   {:>7}      {}  {}", found.len(), fmt_ms(walk_cold), fmt_per(walk_cold, n));

    // ---- 3) metadata upsert (single transaction) --------------------------
    let db_path = root.join("bench.db");
    let conn: Connection = db::connect(&db_path).expect("open sqlite");
    let meta = metadata_for(&found);

    let t = Instant::now();
    let (added, _changed) = db::upsert_pdfs(&conn, &meta).expect("batch upsert");
    let upsert_cold = t.elapsed();
    assert_eq!(added, n, "batch upsert must add every file");

    // ---- 4) warm walk + unchanged upsert (the every-launch reconcile) ----
    let t = Instant::now();
    let found2 = scan::scan_pdfs(&root_str);
    let walk_warm = t.elapsed();
    assert_eq!(found2.len(), n);

    let meta2 = metadata_for(&found2);
    let t = Instant::now();
    let (added2, changed2) = db::upsert_pdfs(&conn, &meta2).expect("warm upsert");
    let upsert_warm = t.elapsed();
    assert_eq!(added2 + changed2, 0, "nothing changed — everything Unchanged");

    // ---- 5) full listing ---------------------------------------------------
    let t = Instant::now();
    let rows = db::all_books(&conn);
    let list_ms = t.elapsed();
    assert_eq!(rows.len(), n);

    // ---- 6) in-memory title filter (like search_names) --------------------
    let needles = ["book of 00007", "author 12", "zzz-no-such-book", "the book"];
    let mut samples: Vec<Duration> = Vec::new();
    let mut hits_total = 0usize;
    for needle in needles {
        for _ in 0..25 {
            let t = Instant::now();
            let hits: Vec<&shelf_core::db::BookRow> = rows
                .iter()
                .filter(|r| r.title.to_lowercase().contains(needle))
                .collect();
            hits_total += hits.len();
            std::hint::black_box(&hits);
            samples.push(t.elapsed());
        }
    }
    samples.sort();
    let p50 = samples[samples.len() / 2];

    // ---- scorecard ---------------------------------------------------------
    println!();
    println!("=== Shelf bench scorecard ===================================================");
    println!("{:<34}{:>14}{:>12}", "metric", "value", "per-file");
    println!("---------------------------------------------------------------------------");
    println!("{:<34}{:>14}{:>12}", "cold walk (parallel jwalk)", fmt_ms(walk_cold), fmt_per(walk_cold, n));
    println!("{:<34}{:>14}{:>12}", "metadata upsert (one transaction)", fmt_ms(upsert_cold), fmt_per(upsert_cold, n));
    println!("{:<34}{:>14}{:>12}", "warm walk (page cache)", fmt_ms(walk_warm), fmt_per(walk_warm, n));
    println!("{:<34}{:>14}{:>12}", "warm upsert (nothing changed)", fmt_ms(upsert_warm), fmt_per(upsert_warm, n));
    println!("{:<34}{:>14}{:>12}", "list all books", fmt_ms(list_ms), fmt_per(list_ms, n));
    println!("{:<34}{:>14}{:>12}", format!("title filter P50 ({} runs, {n} books)", samples.len()), fmt_ms(p50), fmt_per(p50, n));
    println!("---------------------------------------------------------------------------");
    println!("filter hits across needles: {hits_total}");

    println!();
    println!("PERF.md 'our measured number' for this machine:");
    println!("  full-disk PDF discovery (cold):   {} for {n} files", fmt_ms(walk_cold));
    println!("  metadata upsert (single tx):      {} for {n} files", fmt_ms(upsert_cold));
    println!("  cache-warm reconcile walk:        {} for {n} files", fmt_ms(walk_warm));
    println!("  cache-warm reconcile upsert:      {} for {n} files", fmt_ms(upsert_warm));
    println!("  full listing:                     {} for {n} rows", fmt_ms(list_ms));
    println!("  title filter P50:                 {} at {n} books", fmt_ms(p50));

    drop(conn);
    let _ = std::fs::remove_dir_all(&root);
    println!();
    println!("done (corpus removed). Run with bigger numbers for whole-computer scale, e.g.:");
    println!("  cargo run -p shelf-core --release --bin bench 200 500   # 100,000 files");
}
