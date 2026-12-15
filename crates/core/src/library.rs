//! The library service — orchestrates scanning, extraction, user shelves
//! and cover generation over the SQLite cache.

use crate::cover::{guess_from_filename, CoverInfo};
use crate::db::{self, BookRow};
use crate::extract;
use crate::scan;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const MAX_PAGES: usize = 60;
pub const MAX_CHARS: usize = 64_000;

#[derive(Clone, Debug, serde::Serialize)]
#[allow(non_snake_case)]
pub struct Book {
    pub path: String,
    pub title: String,
    pub author: String,
    pub year: Option<i32>,
    pub pages: Option<i32>,
    pub size: u64,
    pub mtime: i64,
    pub engine: Option<String>,
    pub palette: Option<String>,
    pub seed: Option<String>,
    pub coverVariant: i32,
    pub coverPath: Option<String>,
    pub indexed: bool,
    pub lastOpened: Option<i64>,
}

impl Book {
    fn from_row(r: &BookRow) -> Self {
        Book {
            path: r.path.clone(),
            title: r.title.clone(),
            author: r.author.clone(),
            year: r.year,
            pages: r.pages,
            size: r.size,
            mtime: r.mtime,
            engine: r.engine.clone(),
            palette: r.palette.clone(),
            seed: r.seed.clone(),
            coverVariant: r.cover_variant,
            coverPath: r.cover_path.clone(),
            indexed: r.indexed,
            lastOpened: r.last_opened,
        }
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ContentHit {
    pub path: String,
    pub title: String,
    pub snippet: String,
    pub pages: Option<i32>,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ScanStats {
    pub found: usize,
    pub added: usize,
    pub changed: usize,
    pub removed: usize,
    /// True when the user cancelled mid-walk — `found` is then a PARTIAL
    /// list and deletions were skipped (safe to retry later).
    pub cancelled: bool,
}

pub struct Library {
    pub conn: Connection,
    pub covers_dir: PathBuf,
}

impl Library {
    pub fn open(db_path: &Path, covers_dir: &Path) -> rusqlite::Result<Library> {
        std::fs::create_dir_all(covers_dir).ok();
        Ok(Library {
            conn: db::connect(db_path)?,
            covers_dir: covers_dir.to_path_buf(),
        })
    }

    // ---- roots ----

    pub fn roots(&self) -> Vec<String> {
        db::roots(&self.conn)
    }

    pub fn add_root(&self, root: &str) -> rusqlite::Result<()> {
        db::add_root(&self.conn, root)
    }

    pub fn remove_root(&self, root: &str) -> rusqlite::Result<()> {
        db::remove_root(&self.conn, root)
    }

    // ---- listing / search ----

    pub fn books(&self) -> Vec<Book> {
        db::all_books(&self.conn).iter().map(Book::from_row).collect()
    }

    /// Fetch one book by path (used by the side panel after actions).
    pub fn book(&self, path: &str) -> Option<Book> {
        db::get_book(&self.conn, path).map(|r| Book::from_row(&r))
    }

    /// The "Recently opened" tab: the `limit` books most recently opened,
    /// newest first. Empty until the user opens a book (cold-start covers are
    /// generated for exactly this list — nothing else renders at launch).
    pub fn recent_books(&self, limit: usize) -> Vec<Book> {
        db::recent_books(&self.conn, limit)
            .iter()
            .map(Book::from_row)
            .collect()
    }

    // ---- user shelves (in-app collections) ----

    pub fn shelves(&self) -> Vec<db::Shelf> {
        db::shelves(&self.conn)
    }

    pub fn create_shelf(&self, name: &str) -> rusqlite::Result<i64> {
        db::create_shelf(&self.conn, name)
    }

    pub fn rename_shelf(&self, id: i64, name: &str) -> rusqlite::Result<()> {
        db::rename_shelf(&self.conn, id, name)
    }

    pub fn delete_shelf(&self, id: i64) -> rusqlite::Result<()> {
        db::delete_shelf(&self.conn, id)
    }

    pub fn shelf_books(&self, id: i64) -> Vec<Book> {
        db::shelf_books(&self.conn, id)
            .iter()
            .map(Book::from_row)
            .collect()
    }

    /// Add books to a shelf. Files that exist on disk get a database row
    /// first (so a drag-and-drop from outside the indexed roots still
    /// works); their text is extracted by the next scan pass.
    pub fn add_to_shelf(&self, id: i64, paths: &[String]) -> rusqlite::Result<usize> {
        for p in paths {
            let _ = self.add_file(p);
        }
        db::add_to_shelf(&self.conn, id, paths)
    }

    pub fn remove_from_shelf(&self, id: i64, path: &str) -> rusqlite::Result<()> {
        db::remove_from_shelf(&self.conn, id, path)
    }

    /// Shelf names a book belongs to (side panel).
    pub fn book_shelves(&self, path: &str) -> Vec<String> {
        db::book_shelves(&self.conn, path)
    }

    /// Give one on-disk file a database row (metadata only) if it is a PDF.
    /// Returns true when the row was added or changed (the caller kicks a
    /// scan to extract it).
    pub fn add_file(&self, path: &str) -> Option<bool> {
        let p = Path::new(path);
        let is_pdf = p
            .extension()
            .map(|e| e.to_string_lossy().eq_ignore_ascii_case("pdf"))
            .unwrap_or(false);
        if !is_pdf || !p.is_file() {
            return None;
        }
        let md = std::fs::metadata(p).ok()?;
        let mtime = md
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        match db::upsert_pdf(&self.conn, path, md.len(), mtime) {
            Ok(db::Upsert::Added) => Some(true),
            Ok(db::Upsert::Changed) => Some(true),
            Ok(db::Upsert::Unchanged) => Some(false),
            Err(_) => None,
        }
    }

    /// Create a shelf from an on-disk folder: every PDF under `folder` is
    /// given a row (if missing) and added to the new shelf. Returns
    /// (shelf id, PDFs found).
    pub fn import_folder_as_shelf(&self, name: &str, folder: &str) -> rusqlite::Result<(i64, usize)> {
        let found = scan::scan_pdfs(folder);
        let id = self.create_shelf(name)?;
        let added = self.add_to_shelf(id, &found)?;
        debug_assert!(added <= found.len());
        Ok((id, found.len()))
    }

    /// Instant content search over extracted text (the client filters
    /// titles/paths itself — it already has the full list in memory).
    pub fn search_content(&self, query: &str, limit: usize) -> Vec<ContentHit> {
        db::search_content(&self.conn, query, limit)
            .into_iter()
            .filter_map(|(path, title, pages, _len)| {
                let text = db::get_text(&self.conn, &path)?;
                let snippet = db::snippet_for(&text, query);
                Some(ContentHit {
                    path,
                    title,
                    snippet,
                    pages,
                })
            })
            .collect()
    }

    // ---- scan ----

    /// Walk all roots and reconcile the database (metadata pass only — no
    /// extraction here; that happens in parallel afterwards).
    ///
    /// `progress(files_seen, pdfs_found)` streams live counters during the
    /// walk; returning `false` cancels. Lock discipline: the walk itself
    /// holds NO library lock (Open / search / cover requests stay
    /// responsive even during a whole-computer walk); upserts take brief
    /// locks in 500-file single-transaction batches, deletions one more
    /// brief lock. Never deletes from a cancelled/partial walk — a partial
    /// `found` is not the whole library.
    pub fn reconcile_shared(
        lib: &Arc<Mutex<Library>>,
        progress: &dyn Fn(usize, usize) -> bool,
    ) -> rusqlite::Result<ScanStats> {
        // brief lock: read the configured roots
        let roots = lib.lock().unwrap().roots();
        if roots.is_empty() {
            // No roots configured: nothing to reconcile, and definitely no
            // deletions (a walk over zero roots finds zero files, which
            // would otherwise wipe the cache).
            return Ok(ScanStats {
                found: 0,
                added: 0,
                changed: 0,
                removed: 0,
                cancelled: false,
            });
        }
        let mut found = Vec::new();
        let mut cancelled = false;
        for r in &roots {
            let (paths, complete) = scan::scan_pdfs_progress(r, progress);
            found.extend(paths);
            if !complete {
                cancelled = true;
                break;
            }
        }
        found.sort();
        found.dedup();
        let (mut added, mut changed) = (0, 0);
        for chunk in found.chunks(500) {
            let mut files = Vec::with_capacity(chunk.len());
            for p in chunk {
                let Ok(md) = std::fs::metadata(p) else {
                    continue;
                };
                let size = md.len();
                let mtime = md
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                files.push((p.clone(), size, mtime));
            }
            let (a, c) = {
                let guard = lib.lock().unwrap();
                db::upsert_pdfs(&guard.conn, &files)?
            };
            added += a;
            changed += c;
        }
        let removed = if cancelled {
            0
        } else {
            let guard = lib.lock().unwrap();
            db::remove_missing(&guard.conn, &found)?
        };
        Ok(ScanStats {
            found: found.len(),
            added,
            changed,
            removed,
            cancelled,
        })
    }

    /// Books that still need text extraction, in batches.
    pub fn unindexed(&self, limit: usize) -> Vec<(String, u64, i64)> {
        let mut stmt = match self
            .conn
            .prepare("SELECT path, size, mtime FROM pdfs WHERE indexed = 0 LIMIT ?1")
        {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        let rows = stmt.query_map([limit as i64], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?.max(0) as u64,
                r.get::<_, i64>(2)?,
            ))
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => vec![],
        }
    }

    /// The slow half of indexing — extraction and filename heuristics. Pure:
    /// no database access, so callers can run it WITHOUT holding the library
    /// lock (in parallel).
    pub fn prepare_index(path: &str) -> PreparedIndex {
        let stem = Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (title, author, year) = guess_from_filename(&stem);
        match extract::extract(path, MAX_PAGES, MAX_CHARS) {
            Some(extracted) => {
                let mut title = title;
                let mut author = author;
                if let Some(t) = &extracted.meta_title {
                    if !t.trim().is_empty() {
                        title = t.trim().to_string();
                    }
                }
                if let Some(a) = &extracted.meta_author {
                    if !a.trim().is_empty() {
                        author = a.trim().to_string();
                    }
                }
                PreparedIndex {
                    title,
                    author,
                    year,
                    pages: extracted.pages,
                    text: extracted.text,
                }
            }
            None => PreparedIndex {
                // unextractable (scanned, encrypted, malformed): still mark
                // it done so the scan can move on; covers fall back to the
                // seed-only path
                title,
                author,
                year,
                pages: None,
                text: String::new(),
            },
        }
    }

    /// The fast half of indexing — commit the prepared work to the database.
    /// Brief lock is expected; keep it that way.
    pub fn commit_index(&self, path: &str, p: &PreparedIndex) {
        db::store_index(&self.conn, path, &p.title, &p.author, p.year, p.pages, &p.text).ok();
    }

    /// Commit a whole batch of prepared indexes inside ONE transaction and
    /// return the resulting books (so the UI can stream rows in as the
    /// parallel extraction pool finishes them). Brief lock per batch.
    pub fn commit_index_batch(&self, items: &[(String, PreparedIndex)]) -> Vec<Book> {
        let mut out = Vec::with_capacity(items.len());
        let tx = match self.conn.unchecked_transaction() {
            Ok(t) => t,
            Err(_) => return out,
        };
        for (path, p) in items {
            let _ = db::store_index(&tx, path, &p.title, &p.author, p.year, p.pages, &p.text);
        }
        let _ = tx.commit();
        for (path, _) in items {
            if let Some(row) = db::get_book(&self.conn, path) {
                out.push(Book::from_row(&row));
            }
        }
        out
    }

    /// Record "last opened at" for a book (the Open button in the panel).
    pub fn touch_opened(&self, path: &str) {
        let _ = db::set_last_opened(&self.conn, path);
    }

    // ---- covers ----

    fn cover_file(&self, path: &str, variant: i32) -> PathBuf {
        let mut h = Sha256::new();
        h.update(path.as_bytes());
        let hex = format!("{:x}", h.finalize());
        self.covers_dir
            .join(format!("{}_{}.png", &hex[..24.min(hex.len())], variant))
    }

    /// Everything the slow half of cover generation needs, gathered under a
    /// BRIEF lock: book metadata, text, whether a valid cached PNG exists.
    pub fn cover_work(&self, path: &str, variant: i32, force: bool) -> Option<CoverWork> {
        let row = db::get_book(&self.conn, path)?;
        let book = Book::from_row(&row);
        let text = db::get_text(&self.conn, path).unwrap_or_default();
        let cover_path = self.cover_file(path, variant);
        let cached = if !force
            && cover_path.exists()
            && row.seed.is_some()
            && row.cover_variant == variant
        {
            Some(cover_path.to_string_lossy().into_owned())
        } else {
            None
        };
        Some(CoverWork {
            book,
            text,
            variant: variant.max(0),
            cached,
            out_path: cover_path.to_string_lossy().into_owned(),
        })
    }

    /// The fast half: write the rendered PNG + record provenance. Brief lock.
    pub fn commit_cover(
        &self,
        path: &str,
        work: &CoverWork,
        png: &[u8],
        info: &CoverInfo,
    ) -> Option<Book> {
        std::fs::write(&work.out_path, png).ok()?;
        db::set_cover(
            &self.conn,
            path,
            &info.engine,
            &info.palette,
            &info.seed,
            work.variant,
            &work.out_path,
        )
        .ok();
        Some(Book {
            coverPath: Some(work.out_path.clone()),
            engine: Some(info.engine.clone()),
            palette: Some(info.palette.clone()),
            seed: Some(info.seed.clone()),
            coverVariant: work.variant,
            ..work.book.clone()
        })
    }
}

/// Slow-half output of indexing (see [`Library::prepare_index`]).
pub struct PreparedIndex {
    pub title: String,
    pub author: String,
    pub year: Option<i32>,
    pub pages: Option<i32>,
    pub text: String,
}

/// Slow-half input for cover generation (see [`Library::cover_work`]).
pub struct CoverWork {
    pub book: Book,
    pub text: String,
    pub variant: i32,
    /// Set when a still-valid PNG already exists and `force` was not given.
    pub cached: Option<String>,
    pub out_path: String,
}
