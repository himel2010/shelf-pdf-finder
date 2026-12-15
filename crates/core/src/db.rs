//! SQLite persistence — the library cache. One row per PDF; extracted text
//! is stored for content search; covers live as PNGs next to the database.
//!
//! Write patterns matter at whole-computer scale: every bulk write goes
//! through ONE transaction (see [`upsert_pdfs`], [`remove_missing`]) —
//! per-row autocommits are the difference between seconds and minutes when
//! reconciling tens of thousands of files.
use rusqlite::{params, Connection};

pub fn connect(db_path: &std::path::Path) -> rusqlite::Result<Connection> {
    if let Some(dir) = db_path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let conn = Connection::open(db_path)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         CREATE TABLE IF NOT EXISTS pdfs (
            path          TEXT PRIMARY KEY,
            title         TEXT,
            author        TEXT,
            year          INTEGER,
            pages         INTEGER,
            size          INTEGER,
            mtime         INTEGER,
            engine        TEXT,
            palette       TEXT,
            seed          TEXT,
            cover_variant INTEGER DEFAULT 0,
            cover_path    TEXT,
            indexed       INTEGER DEFAULT 0,
            last_opened   INTEGER,
            text          TEXT DEFAULT ''
         );
         CREATE TABLE IF NOT EXISTS roots (
            root TEXT PRIMARY KEY
         );
         CREATE TABLE IF NOT EXISTS shelves (
            id      INTEGER PRIMARY KEY AUTOINCREMENT,
            name    TEXT NOT NULL COLLATE NOCASE,
            created INTEGER NOT NULL DEFAULT 0
         );
         CREATE UNIQUE INDEX IF NOT EXISTS shelves_name ON shelves(name);
         CREATE TABLE IF NOT EXISTS shelf_books (
            shelf_id INTEGER NOT NULL,
            path     TEXT NOT NULL,
            added    INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (shelf_id, path)
         );",
    )?;
    // legacy migration — fresh databases already have the column; the
    // ALTER then fails with "duplicate column name", which is expected.
    let _ = conn.execute("ALTER TABLE pdfs ADD COLUMN last_opened INTEGER", []);
    Ok(conn)
}

pub fn roots(conn: &Connection) -> Vec<String> {
    let mut stmt = match conn.prepare("SELECT root FROM roots") {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    stmt.query_map([], |r| r.get::<_, String>(0))
        .map(|rows| rows.filter_map(|r| r.ok()).collect())
        .unwrap_or_default()
}

pub fn add_root(conn: &Connection, root: &str) -> rusqlite::Result<()> {
    conn.execute("INSERT OR IGNORE INTO roots (root) VALUES (?1)", params![root])?;
    Ok(())
}

pub fn remove_root(conn: &Connection, root: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM roots WHERE root = ?1", params![root])?;
    Ok(())
}

pub struct BookRow {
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
    pub cover_variant: i32,
    pub cover_path: Option<String>,
    pub indexed: bool,
    pub last_opened: Option<i64>,
}

const BOOK_COLS: &str = "path, title, author, year, pages, size, mtime,
                        engine, palette, seed, cover_variant, cover_path, indexed, last_opened";

/// Same columns, table-qualified — required in JOIN queries where both
/// tables carry a `path` column (an ambiguous bare `path` fails prepare).
const BOOK_COLS_P: &str = "p.path, p.title, p.author, p.year, p.pages, p.size, p.mtime,
                        p.engine, p.palette, p.seed, p.cover_variant, p.cover_path, p.indexed, p.last_opened";

fn book_row(r: &rusqlite::Row) -> rusqlite::Result<BookRow> {
    Ok(BookRow {
        path: r.get(0)?,
        title: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
        author: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
        year: r.get(3)?,
        pages: r.get(4)?,
        size: r.get::<_, i64>(5)?.max(0) as u64,
        mtime: r.get(6)?,
        engine: r.get(7)?,
        palette: r.get(8)?,
        seed: r.get(9)?,
        cover_variant: r.get(10)?,
        cover_path: r.get(11)?,
        indexed: r.get::<_, i64>(12)? != 0,
        last_opened: r.get(13)?,
    })
}

pub fn all_books(conn: &Connection) -> Vec<BookRow> {
    let sql = format!(
        "SELECT {BOOK_COLS} FROM pdfs ORDER BY title COLLATE NOCASE, path"
    );
    let mut stmt = match conn.prepare(&sql) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map([], book_row);
    match rows {
        Ok(it) => it.filter_map(|r| r.ok()).collect(),
        Err(_) => vec![],
    }
}

/// Fetch a single book row by path.
pub fn get_book(conn: &Connection, path: &str) -> Option<BookRow> {
    let sql = format!("SELECT {BOOK_COLS} FROM pdfs WHERE path = ?1");
    let mut stmt = conn.prepare(&sql).ok()?;
    stmt.query_row(params![path], book_row).ok()
}

/// Most recently opened books ("Recently opened" tab). `last_opened` is
/// NULL until the user opens a book, so this is empty on a fresh install.
pub fn recent_books(conn: &Connection, limit: usize) -> Vec<BookRow> {
    let sql = format!(
        "SELECT {BOOK_COLS} FROM pdfs
         WHERE last_opened IS NOT NULL
         ORDER BY last_opened DESC LIMIT ?1"
    );
    let mut stmt = match conn.prepare(&sql) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map(params![limit as i64], book_row);
    match rows {
        Ok(it) => it.filter_map(|r| r.ok()).collect(),
        Err(_) => vec![],
    }
}

/// Outcome of reconciling one discovered file.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Upsert {
    /// New row inserted — needs extraction.
    Added,
    /// Size/mtime differ — text, category and cover seed are stale.
    Changed,
    /// Same file — nothing to do.
    Unchanged,
}

/// Insert or refresh a discovered PDF.
pub fn upsert_pdf(conn: &Connection, path: &str, size: u64, mtime: i64) -> rusqlite::Result<Upsert> {
    let existing: Option<(i64, i64)> = conn
        .query_row(
            "SELECT size, mtime FROM pdfs WHERE path = ?1",
            params![path],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok();
    match existing {
        None => {
            conn.execute(
                "INSERT INTO pdfs (path, title, size, mtime) VALUES (?1, ?2, ?3, ?4)",
                params![path, default_title(path), size as i64, mtime],
            )?;
            Ok(Upsert::Added)
        }
        Some((s, m)) if s != size as i64 || m != mtime => {
            // file changed: text, category and cover are stale
            conn.execute(
                "UPDATE pdfs SET size=?2, mtime=?3, indexed=0, text='',
                        engine=NULL, palette=NULL, seed=NULL,
                        cover_path=NULL, cover_variant=0
                 WHERE path=?1",
                params![path, size as i64, mtime],
            )?;
            Ok(Upsert::Changed)
        }
        _ => Ok(Upsert::Unchanged),
    }
}

/// Reconcile a batch of discovered files inside ONE transaction. Committing
/// every row separately is what made the old whole-disk scan crawl; with a
/// transaction SQLite batches the WAL writes and this runs orders of
/// magnitude faster. Returns (added, changed).
pub fn upsert_pdfs(
    conn: &Connection,
    files: &[(String, u64, i64)],
) -> rusqlite::Result<(usize, usize)> {
    let tx = conn.unchecked_transaction()?;
    let mut added = 0;
    let mut changed = 0;
    for (path, size, mtime) in files {
        match upsert_pdf(&tx, path, *size, *mtime)? {
            Upsert::Added => added += 1,
            Upsert::Changed => changed += 1,
            Upsert::Unchanged => {}
        }
    }
    tx.commit()?;
    Ok((added, changed))
}

fn default_title(path: &str) -> String {
    std::path::Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

/// Remove rows whose file no longer exists on disk. Diffed in memory — the
/// previous chunked `NOT IN` variant was wrong once a library passed 400
/// books (each chunk deleted the rows belonging to later chunks).
pub fn remove_missing(conn: &Connection, alive: &[String]) -> rusqlite::Result<usize> {
    let alive_set: std::collections::HashSet<&str> =
        alive.iter().map(|s| s.as_str()).collect();
    let mut stmt = conn.prepare("SELECT path FROM pdfs")?;
    let all: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .filter_map(|r| r.ok())
        .collect();
    drop(stmt);
    let mut removed = 0;
    let tx = conn.unchecked_transaction()?;
    for p in all {
        if !alive_set.contains(p.as_str()) {
            removed += tx.execute("DELETE FROM pdfs WHERE path = ?1", params![p])?;
            // a deleted book cannot stay on any shelf
            tx.execute("DELETE FROM shelf_books WHERE path = ?1", params![p])?;
        }
    }
    tx.commit()?;
    Ok(removed)
}

pub fn store_index(
    conn: &Connection,
    path: &str,
    title: &str,
    author: &str,
    year: Option<i32>,
    pages: Option<i32>,
    text: &str,
) -> rusqlite::Result<()> {
    let was_unindexed: bool = conn
        .query_row(
            "SELECT indexed FROM pdfs WHERE path = ?1",
            params![path],
            |r| r.get::<_, i64>(0),
        )
        .map(|v| v == 0)
        .unwrap_or(true);
    conn.execute(
        "UPDATE pdfs SET title=?2, author=?3, year=?4, pages=?5,
                text=?6, indexed=1 WHERE path=?1",
        params![path, title, author, year, pages, text],
    )?;
    if was_unindexed {
        // A cover may have been lazily rendered from the filename before this
        // book was ever indexed; its seed is stale now that we have the real
        // text. Drop the provenance so the next lazy request re-renders.
        // (`cover_path IS NOT NULL` keeps this a no-op for the common case.)
        conn.execute(
            "UPDATE pdfs SET engine=NULL, palette=NULL, seed=NULL, cover_path=NULL,
                    cover_variant=0
             WHERE path=?1 AND cover_path IS NOT NULL",
            params![path],
        )?;
    }
    Ok(())
}

pub fn set_cover(
    conn: &Connection,
    path: &str,
    engine: &str,
    palette: &str,
    seed: &str,
    variant: i32,
    cover_path: &str,
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE pdfs SET engine=?2, palette=?3, seed=?4, cover_variant=?5,
                cover_path=?6 WHERE path=?1",
        params![path, engine, palette, seed, variant, cover_path],
    )?;
    Ok(())
}

/// Record "last opened" (UNIX seconds) for a book.
pub fn set_last_opened(conn: &Connection, path: &str) -> rusqlite::Result<()> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    conn.execute(
        "UPDATE pdfs SET last_opened = ?2 WHERE path = ?1",
        params![path, now],
    )?;
    Ok(())
}

pub fn get_text(conn: &Connection, path: &str) -> Option<String> {
    conn.query_row(
        "SELECT text FROM pdfs WHERE path = ?1",
        params![path],
        |r| r.get::<_, Option<String>>(0),
    )
    .ok()
    .flatten()
}

/// Case-insensitive substring search across extracted text.
pub fn search_content(
    conn: &Connection,
    query: &str,
    limit: usize,
) -> Vec<(String, String, Option<i32>, Option<i32>)> {
    let pattern = format!("%{}%", escape_like(query));
    let sql = "SELECT path, title, pages, length(text) FROM pdfs
               WHERE text LIKE ?1 ESCAPE '\\'
               ORDER BY title COLLATE NOCASE LIMIT ?2";
    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map(params![pattern, limit as i64], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, Option<String>>(1)?.unwrap_or_default(),
            r.get::<_, Option<i32>>(2)?,
            r.get::<_, Option<i32>>(3)?,
        ))
    });
    match rows {
        Ok(it) => it.filter_map(|r| r.ok()).collect(),
        Err(_) => vec![],
    }
}

// ------------------------------------------------------------- shelves ----

/// A user shelf (in-app collection). Shelves reference books by path; they
/// are saved in the app's database and are not folders on disk.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shelf {
    pub id: i64,
    pub name: String,
    pub created: i64,
    pub count: usize,
}

pub fn shelves(conn: &Connection) -> Vec<Shelf> {
    let sql = "SELECT s.id, s.name, s.created,
                      (SELECT COUNT(*) FROM shelf_books b WHERE b.shelf_id = s.id)
               FROM shelves s ORDER BY s.name COLLATE NOCASE";
    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map([], |r| {
        Ok(Shelf {
            id: r.get(0)?,
            name: r.get(1)?,
            created: r.get(2)?,
            count: r.get::<_, i64>(3)?.max(0) as usize,
        })
    });
    match rows {
        Ok(it) => it.filter_map(|r| r.ok()).collect(),
        Err(_) => vec![],
    }
}

pub fn create_shelf(conn: &Connection, name: &str) -> rusqlite::Result<i64> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    conn.execute(
        "INSERT INTO shelves (name, created) VALUES (?1, ?2)",
        params![name.trim(), now],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn rename_shelf(conn: &Connection, id: i64, name: &str) -> rusqlite::Result<()> {
    let n = conn.execute(
        "UPDATE shelves SET name = ?2 WHERE id = ?1",
        params![id, name.trim()],
    )?;
    if n == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}

pub fn delete_shelf(conn: &Connection, id: i64) -> rusqlite::Result<()> {
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM shelf_books WHERE shelf_id = ?1", params![id])?;
    tx.execute("DELETE FROM shelves WHERE id = ?1", params![id])?;
    tx.commit()?;
    Ok(())
}

/// Books on one shelf, title-ordered. Memberships whose file vanished (and
/// was reconciled away) are dropped here as well, defensively.
pub fn shelf_books(conn: &Connection, id: i64) -> Vec<BookRow> {
    let sql = format!(
        "SELECT {BOOK_COLS_P} FROM pdfs p
         JOIN shelf_books b ON b.path = p.path
         WHERE b.shelf_id = ?1
         ORDER BY p.title COLLATE NOCASE, p.path"
    );
    let mut stmt = match conn.prepare(&sql) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map(params![id], book_row);
    match rows {
        Ok(it) => it.filter_map(|r| r.ok()).collect(),
        Err(_) => vec![],
    }
}

/// Add books to a shelf (insert-or-ignore). Returns how many were new.
pub fn add_to_shelf(conn: &Connection, id: i64, paths: &[String]) -> rusqlite::Result<usize> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let tx = conn.unchecked_transaction()?;
    let mut added = 0;
    for p in paths {
        added += tx.execute(
            "INSERT OR IGNORE INTO shelf_books (shelf_id, path, added) VALUES (?1, ?2, ?3)",
            params![id, p, now],
        )?;
    }
    tx.commit()?;
    Ok(added)
}

pub fn remove_from_shelf(conn: &Connection, id: i64, path: &str) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM shelf_books WHERE shelf_id = ?1 AND path = ?2",
        params![id, path],
    )?;
    Ok(())
}

/// Shelf names a book belongs to (shown in the side panel).
pub fn book_shelves(conn: &Connection, path: &str) -> Vec<String> {
    let sql = "SELECT s.name FROM shelves s
               JOIN shelf_books b ON b.shelf_id = s.id
               WHERE b.path = ?1 ORDER BY s.name COLLATE NOCASE";
    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map(params![path], |r| r.get::<_, String>(0));
    match rows {
        Ok(it) => it.filter_map(|r| r.ok()).collect(),
        Err(_) => vec![],
    }
}

fn escape_like(q: &str) -> String {
    q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}

/// Build a snippet around the first match for display.
///
/// Case-insensitive matching runs on `to_lowercase`, whose byte offsets can
/// differ from the original text (e.g. 'İ' lowercases to two bytes), so
/// every slice index is walked to a char boundary before slicing.
pub fn snippet_for(text: &str, query: &str) -> String {
    let ql = query.to_lowercase();
    let tl = text.to_lowercase();
    let pos = match tl.find(&ql) {
        Some(p) => p,
        None => return text.chars().take(140).collect(),
    };
    let floor = |mut i: usize| {
        while i > 0 && !text.is_char_boundary(i) {
            i -= 1;
        }
        i
    };
    let ceil = |mut i: usize| {
        while i < text.len() && !text.is_char_boundary(i) {
            i += 1;
        }
        i
    };
    let start = floor(pos.saturating_sub(60));
    let end = ceil((pos + ql.len() + 90).min(text.len())).max(start);
    let mut s = String::new();
    if start > 0 {
        s.push_str("...");
    }
    s.push_str(&text[start..end]);
    if end < text.len() {
        s.push_str("...");
    }
    s.replace(char::is_control, " ")
}
