//! Persistence and discovery semantics: upsert/reconcile bookkeeping,
//! LIKE-pattern escaping, snippet unicode safety, and the directory walk
//! (skip-list, case-insensitive extensions, progress, cancellation).

use shelf_core::db;
use shelf_core::library::Library;
use shelf_core::scan;
use std::path::PathBuf;

fn tmp_db(tag: &str) -> (PathBuf, rusqlite::Connection) {
    let p = std::env::temp_dir().join(format!("shelf_db_{tag}_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&p);
    let conn = db::connect(&p).expect("connect");
    (p, conn)
}

// ------------------------------------------------------------------ upsert --

#[test]
fn upsert_added_changed_unchanged_semantics() {
    let (_p, conn) = tmp_db("upsert");

    // batch 1: two new files -> Added
    let files = vec![
        ("a.pdf".to_string(), 100u64, 1000i64),
        ("b.pdf".to_string(), 200, 2000),
    ];
    let (added, changed) = db::upsert_pdfs(&conn, &files).unwrap();
    assert_eq!((added, changed), (2, 0));

    // batch 2: identical metadata -> Unchanged (the warm-reconcile case)
    let (added, changed) = db::upsert_pdfs(&conn, &files).unwrap();
    assert_eq!((added, changed), (0, 0), "warm reconcile must be a no-op");

    // default title comes from the file stem
    let rows = db::all_books(&conn);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().any(|r| r.path == "a.pdf" && r.title == "a"));

    // batch 3: changed size -> Changed, and stale index state is cleared
    db::store_index(&conn, "a.pdf", "Title", "Auth", Some(1999), Some(9),
        "stored text").unwrap();
    let before = db::get_book(&conn, "a.pdf").unwrap();
    assert!(before.indexed);
    assert_eq!(db::get_text(&conn, "a.pdf").unwrap(), "stored text");

    let changed_files = vec![
        ("a.pdf".to_string(), 999u64, 1000i64), // size differs
        ("b.pdf".to_string(), 200, 4444),      // mtime differs
    ];
    let (added, changed) = db::upsert_pdfs(&conn, &changed_files).unwrap();
    assert_eq!((added, changed), (0, 2));

    let after = db::get_book(&conn, "a.pdf").unwrap();
    assert!(!after.indexed, "changed file must return to the index queue");
    assert_eq!(db::get_text(&conn, "a.pdf").unwrap_or_default(), "",
        "changed file's stale text must be cleared");
    let after_b = db::get_book(&conn, "b.pdf").unwrap();
    assert!(!after_b.indexed);
}

#[test]
fn remove_missing_only_deletes_dead_rows() {
    let (_p, conn) = tmp_db("rm");
    db::upsert_pdfs(&conn, &[
        ("a.pdf".to_string(), 1, 1),
        ("b.pdf".to_string(), 2, 2),
        ("c.pdf".to_string(), 3, 3),
    ])
    .unwrap();

    // only b survives on disk
    let removed = db::remove_missing(&conn, &["b.pdf".to_string()]).unwrap();
    assert_eq!(removed, 2);
    let rows = db::all_books(&conn);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].path, "b.pdf");

    // an empty alive-set on a COMPLETE walk wipes everything (fresh start)
    let removed = db::remove_missing(&conn, &[]).unwrap();
    assert_eq!(removed, 1);
    assert!(db::all_books(&conn).is_empty());
}

// ------------------------------------------------------------------ search --

#[test]
fn like_wildcards_are_escaped_literally() {
    let base = std::env::temp_dir().join(format!("shelf_like_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let lib = Library::open(&base.join("l.db"), &base.join("covers")).unwrap();
    let texts = [
        ("percent.pdf", "profit was 100% of revenue that quarter"),
        ("underscore.pdf", "a snake_case variable name"),
        // bait rows: they would match the WILDCARD reading of the queries
        // below ("_" = any char, "%" = any run) — with proper escaping they
        // must not match
        ("wildbait.pdf", "snakeXcase and 100 percent of bait here"),
        ("plain.pdf", "backslash and percent and underscore words"),
    ];
    for (name, text) in texts {
        db::upsert_pdfs(&lib.conn, &[(name.to_string(), 1, 1)]).unwrap();
        lib.commit_index(name, &shelf_core::library::PreparedIndex {
            title: name.into(),
            author: String::new(),
            year: None,
            pages: None,
            text: text.into(),
        });
    }

    // a literal % query must match the literal '%' in text, not act as wildcard
    let hits = lib.search_content("100%", 10);
    assert_eq!(hits.len(), 1, "% must be literal: matched {:?}", hits.iter().map(|h| h.path.clone()).collect::<Vec<_>>());
    assert_eq!(hits[0].path, "percent.pdf");
    // a literal _ query must NOT act as single-char wildcard
    let hits = lib.search_content("snake_case", 10);
    assert_eq!(
        hits.len(),
        1,
        "_ must be literal: matched {:?}",
        hits.iter().map(|h| h.path.clone()).collect::<Vec<_>>()
    );
    assert_eq!(hits[0].path, "underscore.pdf");
}

#[test]
fn snippet_is_safe_and_focused() {
    // unicode whose lowercase form changes byte length: 'İ' -> 2 bytes.
    // Slicing with offsets from the lowercased text used to panic here.
    let text = "İİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİİ morphogenesis appears here and more text follows the match for the snippet test";
    let s = db::snippet_for(text, "MORPHOGENESIS");
    assert!(s.to_lowercase().contains("morphogenesis"), "query must appear: {s}");

    // no match -> leading 140 chars, no leading ellipsis
    let long = "word ".repeat(80);
    let s = db::snippet_for(&long, "absent-query");
    assert!(!s.starts_with("..."));
    assert!(!s.is_empty(), "no-match snippet must still show the text head");
    assert!(
        (100..=141).contains(&s.len()),
        "no-match snippet should be ~140 chars, got {}",
        s.len()
    );

    // early match -> no leading ellipsis; late match -> leading ellipsis
    let late = format!("{} morphogenesis tail", "x".repeat(400));
    let s = db::snippet_for(&late, "morphogenesis");
    assert!(s.starts_with("..."), "late match needs a leading ellipsis");
    assert!(s.to_lowercase().contains("morphogenesis"));
    let early = "morphogenesis then a lot of text follows this match here".to_string();
    let s = db::snippet_for(&early, "morphogenesis");
    assert!(!s.starts_with("..."), "early match: no leading ellipsis");
}

// ------------------------------------------------------------------- scan --

fn make_tree(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("shelf_scan_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for d in ["sub", "node_modules", ".git", "Windows Internals"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    std::fs::write(root.join("a.pdf"), b"x").unwrap();
    std::fs::write(root.join("sub").join("B.PDF"), b"x").unwrap(); // uppercase ext
    std::fs::write(root.join("sub").join("notes.txt"), b"x").unwrap(); // not a pdf
    std::fs::write(root.join("node_modules").join("hidden.pdf"), b"x").unwrap(); // skipped dir
    std::fs::write(root.join(".git").join("v.pdf"), b"x").unwrap(); // skipped dir
    std::fs::write(root.join("Windows Internals").join("ok.pdf"), b"x").unwrap(); // NOT skipped
    root
}

#[test]
fn scan_finds_pdfs_and_honours_skip_list() {
    let root = make_tree("walk");
    let found = scan::scan_pdfs(root.to_str().unwrap());
    let names: Vec<String> = found
        .iter()
        .map(|p| PathBuf::from(p).file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert!(names.contains(&"a.pdf".to_string()), "plain pdf found");
    assert!(names.contains(&"B.PDF".to_string()), "uppercase extension found");
    assert!(names.contains(&"ok.pdf".to_string()),
        "whole-name matching: 'Windows Internals' must not be skipped by 'windows'");
    assert!(!names.contains(&"hidden.pdf".to_string()), "node_modules skipped");
    assert!(!names.contains(&"v.pdf".to_string()), ".git skipped");
    assert!(!names.contains(&"notes.txt".to_string()), "non-pdf ignored");
    assert_eq!(found.len(), 3);
}

#[test]
fn scan_progress_streams_and_cancel_stops_early() {
    let base = std::env::temp_dir().join(format!("shelf_scan_prog_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let many = base.join("many");
    std::fs::create_dir_all(&many).unwrap();
    for i in 0..300 {
        std::fs::write(many.join(format!("f{i:03}.pdf")), b"x").unwrap();
    }

    // progress must be called (every ~128 entries)
    let calls = std::cell::Cell::new(0usize);
    let (found, complete) = scan::scan_pdfs_progress(base.to_str().unwrap(), &|_, _| {
        calls.set(calls.get() + 1);
        true
    });
    assert!(complete);
    assert_eq!(found.len(), 300);
    assert!(calls.get() >= 2, "progress fired {} times", calls.get());

    // cancel on first callback: partial result, complete = false
    let (partial, complete) = scan::scan_pdfs_progress(base.to_str().unwrap(), &|_, _| false);
    assert!(!complete, "cancelled walk must report incomplete");
    assert!(partial.len() < 300, "cancelled walk must be partial (got {})", partial.len());
}
