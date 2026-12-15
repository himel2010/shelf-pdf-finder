//! Integration test of the exact library flow the app runs: scan → index →
//! shelves → cover → cache → search → reconcile. Real PDFs are generated
//! on the fly (the same fixture shape the e2e harness used) so nothing here
//! depends on files outside the test.

use shelf_core::cover::{make_cover, to_png, CoverJob};
use shelf_core::library::Library;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------- fixture --

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)")
}

/// Minimal single-page PDF with a Helvetica text layer and an Info
/// dictionary (Title + Author "E2E Test") — extractable by pdf-extract.
fn make_pdf(path: &Path, title: &str, lines: &[&str]) {
    let mut content = format!("BT /F1 18 Tf 72 720 Td\n({}) Tj", esc(title));
    let mut y = 690;
    for ln in lines {
        content.push_str(&format!("\n72 {y} Td ({}) Tj", esc(ln)));
        y -= 16;
    }
    content.push_str("\nET");
    let stream = content.as_bytes();

    let info_obj = format!("<< /Title ({}) /Author (E2E Test) >>", esc(title)).into_bytes();
    let content_obj = {
        let mut v = format!("<< /Length {} >>\nstream\n", stream.len()).into_bytes();
        v.extend_from_slice(stream);
        v.extend_from_slice(b"\nendstream");
        v
    };
    let objs: [&[u8]; 6] = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>",
        &content_obj,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
        &info_obj,
    ];
    let mut out: Vec<u8> = b"%PDF-1.4\n".to_vec();
    let mut offsets = [0usize; 6];
    for n in 0..6 {
        offsets[n] = out.len();
        out.extend_from_slice(format!("{} 0 obj\n", n + 1).as_bytes());
        out.extend_from_slice(objs[n]);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(b"xref\n0 7\n0000000000 65535 f \n");
    for n in 0..6 {
        out.extend_from_slice(format!("{:010} 00000 n \n", offsets[n]).as_bytes());
    }
    out.extend_from_slice(b"trailer\n<< /Size 7 /Root 1 0 R /Info 6 0 R >>\n");
    out.extend_from_slice(format!("startxref\n{xref}\n%%EOF").as_bytes());
    std::fs::write(path, &out).expect("write fixture pdf");
}

struct Fixture {
    root: PathBuf,
    data: PathBuf,
}

impl Fixture {
    fn new(tag: &str) -> Fixture {
        let base = std::env::temp_dir().join(format!("shelf_test_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("pdfs");
        let data = base.join("data");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        make_pdf(
            &root.join("The Chemical Basis of Morphogenesis - Turing 1952.pdf"),
            "The Chemical Basis of Morphogenesis",
            &[
                "A model of morphogenesis, embryo, chemical reaction and diffusion.",
                "Reaction diffusion systems and pattern formation in tissue.",
                "Turing patterns: spots, stripes, waves and instability.",
            ],
        );
        make_pdf(
            &root.join("A Mathematician's Apology - Hardy 1940.pdf"),
            "A Mathematician's Apology",
            &[
                "Pure mathematics, the theory of numbers, prime numbers.",
                "The beauty of elegant proof, rigor and generality.",
                "Euclid, integers, theorems and useless creative art.",
            ],
        );
        make_pdf(
            &root.join("Leaves of Grass - Whitman 1855.pdf"),
            "Leaves of Grass",
            &[
                "Song of myself: I celebrate myself and sing myself.",
                "Free verse poetry, poems, lyric song of America.",
                "The open road, grass blades and every atom belonging to me.",
            ],
        );
        Fixture { root, data }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    fn lib(&self) -> Arc<Mutex<Library>> {
        let lib = Library::open(&self.data.join("library.db"), &self.data.join("covers")).unwrap();
        Arc::new(Mutex::new(lib))
    }
}

// ------------------------------------------------------------------ tests --

#[test]
fn scan_index_shelves_cover_search_end_to_end() {
    let fx = Fixture::new("e2e");
    let lib = fx.lib();
    lib.lock().unwrap().add_root(fx.root.to_str().unwrap()).unwrap();

    // ---- phase 1: walk + reconcile ----
    // (progress streaming itself is covered by tests/db_scan.rs and by
    // walk_does_not_hold_the_library_lock: the callback fires every 128
    // entries, which this 3-file fixture never reaches.)
    let stats = Library::reconcile_shared(&lib, &|seen, pdfs| {
        assert!(seen >= pdfs, "files seen must dominate pdfs found");
        true
    })
    .expect("reconcile");
    assert_eq!(stats.found, 3, "3 fixture PDFs");
    assert_eq!(stats.added, 3);
    assert_eq!(stats.removed, 0);
    assert!(!stats.cancelled);

    // ---- phase 2: the app's worker loop (slow half unlocked, brief locks) ----
    let mut rounds = 0;
    loop {
        let batch = lib.lock().unwrap().unindexed(24);
        if batch.is_empty() {
            break;
        }
        rounds += 1;
        assert!(rounds < 10, "index loop did not terminate");
        for (path, _, _) in batch {
            let prepared = Library::prepare_index(&path);
            lib.lock().unwrap().commit_index(&path, &prepared);
        }
    }
    assert_eq!(rounds, 1, "one batch for 3 books");

    let books = lib.lock().unwrap().books();
    assert_eq!(books.len(), 3);
    assert!(books.iter().all(|b| b.indexed), "all indexed");
    assert!(books.iter().all(|b| b.pages == Some(1)));

    // metadata title/author must win over filename guesses
    let turing = books
        .iter()
        .find(|b| b.title.contains("Chemical Basis"))
        .expect("turing present");
    assert_eq!(turing.author, "E2E Test", "Info-dictionary author wins");
    assert_eq!(turing.year, Some(1952), "year from the file name");
    assert!(books.iter().any(|b| b.title.contains("Apology")));

    // ---- recently opened: empty until something is opened ----
    {
        let recent = lib.lock().unwrap().recent_books(10);
        assert!(recent.is_empty(), "fresh library must have no recent books");
    }

    // ---- covers: the worker flow (gather → render unlocked → commit) ----
    let turing_path = turing.path.clone();
    for b in &books {
        let (work, book_row) = {
            let guard = lib.lock().unwrap();
            let w = guard.cover_work(&b.path, 0, false).expect("cover work");
            (w, guard.book(&b.path).unwrap())
        };
        assert!(work.cached.is_none(), "fresh render expected");
        assert_eq!(book_row.coverPath, None);
        let job = CoverJob {
            title: &work.book.title,
            author: &work.book.author,
            year: work.book.year,
            text: &work.text,
            variant: work.variant as u32,
        };
        let (img, info) = make_cover(&job);
        assert_eq!((img.width(), img.height()), (720, 1080));
        let png = to_png(&img);
        assert!(png.len() > 10_000, "cover PNG suspiciously small");
        assert!(!info.seed.is_empty());
        let updated = {
            let guard = lib.lock().unwrap();
            guard.commit_cover(&b.path, &work, &png, &info)
        }
        .expect("commit cover");
        let cover = updated.coverPath.as_deref().expect("coverPath set");
        assert!(Path::new(cover).exists());
        assert!(std::fs::metadata(cover).unwrap().len() > 10_000);
    }

    // deterministic engine choice: re-plan the same book → same engine + seed
    {
        let (work, _) = {
            let guard = lib.lock().unwrap();
            let w = guard.cover_work(&turing_path, 0, true).expect("work");
            (w, guard.book(&turing_path).unwrap())
        };
        let job = CoverJob {
            title: &work.book.title,
            author: &work.book.author,
            year: work.book.year,
            text: &work.text,
            variant: 0,
        };
        let (_img2, info2) = make_cover(&job);
        let turing = lib.lock().unwrap().book(&turing_path).unwrap();
        assert_eq!(turing.engine.as_deref(), Some(info2.engine.as_str()));
        assert_eq!(
            turing.seed.as_deref(),
            Some(info2.seed.as_str()),
            "same text must plan the same engine + seed forever"
        );
    }

    // ---- cache semantics ----
    {
        let cached = lib.lock().unwrap().cover_work(&turing_path, 0, false).unwrap();
        assert!(cached.cached.is_some(), "variant 0 is now cached");
        let take2 = lib.lock().unwrap().cover_work(&turing_path, 1, false).unwrap();
        assert!(take2.cached.is_none(), "variant 1 must render fresh");
        // forced re-render of variant 0 bypasses the cache
        let forced = lib.lock().unwrap().cover_work(&turing_path, 0, true).unwrap();
        assert!(forced.cached.is_none(), "force bypasses the cache");
    }

    // ---- content search ----
    let hits = lib.lock().unwrap().search_content("morphogenesis", 10);
    assert_eq!(hits.len(), 1, "only the Turing PDF contains it");
    assert!(hits[0].path.contains("Morphogenesis"));
    assert!(
        hits[0].snippet.to_lowercase().contains("morphogenesis"),
        "snippet must contain the query, got: {}",
        hits[0].snippet
    );
    assert!(
        lib.lock().unwrap().search_content("zzz-not-there-zzz", 10).is_empty(),
        "no hits for absent word"
    );
    // case-insensitive
    assert_eq!(lib.lock().unwrap().search_content("MORPHOGENESIS", 10).len(), 1);

    // ---- last-opened bookkeeping + the Recently-opened tab ----
    lib.lock().unwrap().touch_opened(&turing_path);
    let b = lib.lock().unwrap().book(&turing_path).unwrap();
    let opened = b.lastOpened.expect("lastOpened set");
    assert!(opened > 0);
    let recent = lib.lock().unwrap().recent_books(10);
    assert_eq!(recent.len(), 1, "one opened book shows up as recent");
    assert_eq!(recent[0].path, turing_path);

    // ---- user shelves: create, add, list, panel names, remove ----
    let hardy_path = books
        .iter()
        .find(|b| b.title.contains("Apology"))
        .map(|b| b.path.clone())
        .unwrap();
    {
        let lib = lib.lock().unwrap();
        let id = lib.create_shelf("Math").expect("create shelf");
        let added = lib
            .add_to_shelf(id, &[turing_path.clone(), hardy_path.clone()])
            .unwrap();
        assert_eq!(added, 2, "both books were new on the shelf");
        // re-adding is idempotent
        assert_eq!(lib.add_to_shelf(id, std::slice::from_ref(&turing_path)).unwrap(), 0);
        let shelf_books = lib.shelf_books(id);
        assert_eq!(shelf_books.len(), 2);
        assert!(shelf_books.iter().any(|b| b.path == turing_path));
        assert!(shelf_books.iter().any(|b| b.path == hardy_path));
        assert_eq!(lib.book_shelves(&turing_path), vec!["Math".to_string()]);
        // duplicate names are rejected (case-insensitive)
        assert!(lib.create_shelf("math").is_err());
        // removing one book
        lib.remove_from_shelf(id, &hardy_path).unwrap();
        assert_eq!(lib.shelf_books(id).len(), 1);
        assert!(lib.book_shelves(&hardy_path).is_empty());
        // counts show up in the listing
        let shelves = lib.shelves();
        assert_eq!(shelves.len(), 1);
        assert_eq!(shelves[0].name, "Math");
        assert_eq!(shelves[0].count, 1);
        // rename + delete
        lib.rename_shelf(id, "Numbers").unwrap();
        assert_eq!(lib.shelves()[0].name, "Numbers");
        lib.delete_shelf(id).unwrap();
        assert!(lib.shelves().is_empty());
        assert!(lib.shelf_books(id).is_empty(), "memberships die with the shelf");
    }

    // ---- import folder as a shelf: every PDF under the fixture root ----
    {
        let lib = lib.lock().unwrap();
        let (id, found) = lib
            .import_folder_as_shelf("Fixture", fx.root.to_str().unwrap())
            .expect("import");
        assert_eq!(found, 3, "all three fixture PDFs");
        assert_eq!(lib.shelf_books(id).len(), 3);
        // a second import with the same name is rejected
        assert!(lib
            .import_folder_as_shelf("Fixture", fx.root.to_str().unwrap())
            .is_err());
    }

    // ---- reconcile: a changed file is re-indexed, a deleted file is
    // removed from the library AND from every shelf ----
    {
        let lib = lib.lock().unwrap();
        let id = lib.create_shelf("Poetry").unwrap();
        let whitman_path = lib
            .books()
            .iter()
            .find(|b| b.title.contains("Leaves"))
            .map(|b| b.path.clone())
            .unwrap();
        lib.add_to_shelf(id, &[whitman_path]).unwrap();
        assert_eq!(lib.shelf_books(id).len(), 1, "Whitman starts on the Poetry shelf");
    }
    std::fs::remove_file(fx.path("Leaves of Grass - Whitman 1855.pdf")).unwrap();
    // touch Turing: same content, but different mtime + size marker file
    let changed_pdf = fx.path("The Chemical Basis of Morphogenesis - Turing 1952.pdf");
    std::fs::write(
        &changed_pdf,
        std::fs::read(&changed_pdf).unwrap(),
    )
    .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100)); // ensure mtime moves
    let mut bytes = std::fs::read(&changed_pdf).unwrap();
    bytes.extend_from_slice(b"\n% touched"); // change size (and content stays valid)
    std::fs::write(&changed_pdf, &bytes).unwrap();

    let stats2 = Library::reconcile_shared(&lib, &|_, _| true).unwrap();
    assert_eq!(stats2.found, 2);
    assert_eq!(stats2.changed, 1, "size change must mark the file changed");
    assert_eq!(stats2.removed, 1, "deleted Whitman must be removed");
    let books2 = lib.lock().unwrap().books();
    assert_eq!(books2.len(), 2);
    let turing2 = lib.lock().unwrap().book(&turing_path).unwrap();
    assert!(!turing2.indexed, "a changed file goes back to the index queue");
    assert!(turing2.coverPath.is_none(), "stale cover provenance cleared");

    // the deleted Whitman left every shelf (membership dies with the file)
    let shelves = lib.lock().unwrap().shelves();
    let poetry = shelves.iter().find(|s| s.name == "Poetry").expect("Poetry shelf");
    assert_eq!(poetry.count, 0, "deleted books leave their shelves");
    let fixture = shelves.iter().find(|s| s.name == "Fixture").expect("Fixture shelf");
    assert_eq!(fixture.count, 2, "Fixture lost exactly Whitman");
}

#[test]
fn cancelled_walk_deletes_nothing() {
    let fx = Fixture::new("cancel");
    // the walker reports progress every 128 entries; a tree smaller than
    // that cannot be cancelled mid-walk — so grow the tree past the first
    // tick with 300 stub PDFs.
    let many = fx.root.join("many");
    std::fs::create_dir_all(&many).unwrap();
    for i in 0..300 {
        std::fs::write(many.join(format!("stub_{i:03}.pdf")), b"stub").unwrap();
    }
    let lib = fx.lib();
    lib.lock().unwrap().add_root(fx.root.to_str().unwrap()).unwrap();

    // first, a complete reconcile so the whole corpus is in the database
    let stats = Library::reconcile_shared(&lib, &|_, _| true).unwrap();
    assert_eq!(stats.found, 303);
    assert_eq!(lib.lock().unwrap().books().len(), 303);

    // now a walk that cancels on its FIRST progress callback
    let stats = Library::reconcile_shared(&lib, &|_, _| false).unwrap();
    assert!(stats.cancelled, "a 300+-entry walk must be cancellable");
    // a cancelled walk must never delete: everything survives
    assert_eq!(lib.lock().unwrap().books().len(), 303);
}

#[test]
fn walk_does_not_hold_the_library_lock() {
    // The performance model: the walk runs WITHOUT the library lock, so
    // Open / search / cover requests stay responsive during a whole-computer
    // walk. Verify it empirically: from inside every progress callback (mid
    // walk) we must be able to take the lock and use the database.
    let base = std::env::temp_dir().join(format!("shelf_test_lock_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("pdfs");
    let data = base.join("data");
    std::fs::create_dir_all(root.join("many")).unwrap();
    std::fs::create_dir_all(&data).unwrap();
    // enough entries that the walker calls progress at least once
    for i in 0..200 {
        std::fs::write(root.join("many").join(format!("book_{i:03}.pdf")), b"stub").unwrap();
    }
    make_pdf(
        &root.join("The Real Book - Author 2000.pdf"),
        "The Real Book",
        &["Real extractable text here."],
    );

    let lib = {
        let l = Library::open(&data.join("library.db"), &data.join("covers")).unwrap();
        Arc::new(Mutex::new(l))
    };
    lib.lock().unwrap().add_root(root.to_str().unwrap()).unwrap();

    let checks = Arc::new(AtomicUsize::new(0));
    let checks2 = checks.clone();
    let lib2 = lib.clone();
    let stats = Library::reconcile_shared(&lib, &move |_seen, _pdfs| {
        // mid-walk: the lock MUST be free. try_lock fails (would block) if
        // the walk held it; unwrap panics the test in that case.
        let guard = lib2.try_lock().expect("library lock held during the walk!");
        guard.touch_opened(&root.join("The Real Book - Author 2000.pdf").to_string_lossy());
        checks2.fetch_add(1, Ordering::SeqCst);
        true
    })
    .unwrap();
    assert_eq!(stats.found, 201);
    assert!(checks.load(Ordering::SeqCst) >= 1, "progress must fire for 201 files");
}
