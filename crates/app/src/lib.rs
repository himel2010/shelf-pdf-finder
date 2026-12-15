//! Shelf — a local PDF library with Everything-fast search, seed-based
//! procedural covers (511 design languages), and user shelves. Tauri v2
//! shell.
//!
//! Performance model (see ../PERF.md):
//!   * launch → render from the SQLite cache instantly (no scan on the
//!     critical path);
//!   * background reconcile on every launch — a parallel walk with a noisy
//!     directory skip-list, batched single-transaction upserts, streaming
//!     progress. The walk itself touches no database, so it runs WITHOUT the
//!     library lock: Open / search / cover requests stay responsive even
//!     while a whole-computer walk is in flight;
//!   * parallel text extraction (worker pool) that streams finished books
//!     back to the UI in batches;
//!   * covers are lazy: the grid requests them only for visible tiles and
//!     a single cover worker renders them without ever holding the library
//!     mutex during a render.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    phase: String,
    done: usize,
    total: usize,
    current: String,
    /// Live counter during the walk: "12,381 files seen · 892 PDFs found".
    files_seen: usize,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanDone {
    found: usize,
    added: usize,
    changed: usize,
    removed: usize,
    indexed: usize,
    failed: usize,
}

pub struct AppState {
    pub lib: Arc<Mutex<shelf_core::library::Library>>,
    pub cancel: Arc<AtomicBool>,
    pub busy: Arc<Mutex<Busy>>,
    /// Submit end of the single cover worker (see [`cover_worker`]).
    /// `mpsc::Sender` is `!Sync`, so it must be wrapped for the managed
    /// state to satisfy Tauri's `Send + Sync` bound.
    pub cover_tx: Mutex<mpsc::Sender<CoverRequest>>,
}

#[derive(PartialEq)]
pub enum Busy {
    Idle,
    Working,
}

fn fail(msg: impl Into<String>) -> String {
    msg.into()
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn short_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// ---------------------------------------------------------------- commands --

#[tauri::command(async)]
fn get_roots(state: State<'_, AppState>) -> Vec<String> {
    state.lib.lock().unwrap().roots()
}
#[tauri::command]
fn add_root(path: String, state: State<'_, AppState>) -> Result<(), String> {
    if !Path::new(&path).is_dir() {
        return Err(fail("not a directory"));
    }
    state
        .lib
        .lock()
        .unwrap()
        .add_root(&path)
        .map_err(|e| fail(e.to_string()))
}

/// "Choose folders instead": drop the auto-configured whole-computer roots
/// and index exactly this folder.
#[tauri::command]
fn replace_roots(path: String, state: State<'_, AppState>) -> Result<(), String> {
    if !Path::new(&path).is_dir() {
        return Err(fail("not a directory"));
    }
    let lib = state.lib.lock().unwrap();
    for r in lib.roots() {
        let _ = lib.remove_root(&r);
    }
    lib.add_root(&path).map_err(|e| fail(e.to_string()))
}

#[tauri::command]
fn remove_root(path: String, state: State<'_, AppState>) -> Result<(), String> {
    state
        .lib
        .lock()
        .unwrap()
        .remove_root(&path)
        .map_err(|e| fail(e.to_string()))
}

#[tauri::command(async)]
fn list_books(state: State<'_, AppState>) -> Vec<shelf_core::library::Book> {
    state.lib.lock().unwrap().books()
}

/// The "Recently opened" tab: the N most recently opened books. Covers at
/// cold start are generated for exactly this list — nothing else renders at
/// launch; searching or opening the grid generates the rest on demand.
#[tauri::command(async)]
fn recent_books(
    limit: Option<usize>,
    state: State<'_, AppState>,
) -> Vec<shelf_core::library::Book> {
    state.lib.lock().unwrap().recent_books(limit.unwrap_or(10).clamp(1, 50))
}

// ------------------------------------------------------- user shelves ------

#[tauri::command(async)]
fn list_shelves(state: State<'_, AppState>) -> Vec<shelf_core::db::Shelf> {
    state.lib.lock().unwrap().shelves()
}

#[tauri::command]
fn create_shelf(
    name: String,
    state: State<'_, AppState>,
) -> Result<shelf_core::db::Shelf, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(fail("shelf name cannot be empty"));
    }
    let lib = state.lib.lock().unwrap();
    let id = lib
        .create_shelf(name)
        .map_err(|_| fail(format!("a shelf named \"{name}\" already exists")))?;
    Ok(lib.shelves().into_iter().find(|s| s.id == id).expect("just created"))
}

#[tauri::command]
fn rename_shelf(id: i64, name: String, state: State<'_, AppState>) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(fail("shelf name cannot be empty"));
    }
    state
        .lib
        .lock()
        .unwrap()
        .rename_shelf(id, name)
        .map_err(|_| fail("rename failed (duplicate name?)"))
}

#[tauri::command]
fn delete_shelf(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    state
        .lib
        .lock()
        .unwrap()
        .delete_shelf(id)
        .map_err(|e| fail(e.to_string()))
}

#[tauri::command(async)]
fn shelf_books(
    id: i64,
    state: State<'_, AppState>,
) -> Vec<shelf_core::library::Book> {
    state.lib.lock().unwrap().shelf_books(id)
}

/// Add books to a shelf (the "+" modal, and drag-and-drop of files from
/// Explorer). Files get a database row first, so drops from outside the
/// indexed roots still work; their text is extracted by the next scan.
#[tauri::command]
fn add_to_shelf(
    id: i64,
    paths: Vec<String>,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    state
        .lib
        .lock()
        .unwrap()
        .add_to_shelf(id, &paths)
        .map_err(|e| fail(e.to_string()))
}

#[tauri::command]
fn remove_from_shelf(id: i64, path: String, state: State<'_, AppState>) -> Result<(), String> {
    state
        .lib
        .lock()
        .unwrap()
        .remove_from_shelf(id, &path)
        .map_err(|e| fail(e.to_string()))
}

/// Shelf names for one book (the side panel).
#[tauri::command(async)]
fn book_shelves(path: String, state: State<'_, AppState>) -> Vec<String> {
    state.lib.lock().unwrap().book_shelves(&path)
}

/// Give dropped files a database row (metadata only) so the next scan
/// extracts them. Used when PDFs are dropped outside any shelf context.
#[tauri::command]
fn ingest_paths(paths: Vec<String>, state: State<'_, AppState>) -> Result<usize, String> {
    let lib = state.lib.lock().unwrap();
    let mut n = 0;
    for p in &paths {
        if lib.add_file(p).unwrap_or(false) {
            n += 1;
        }
    }
    Ok(n)
}

/// Import an on-disk folder as a new shelf: every PDF under it is given a
/// row (if missing) and added. Returns (shelf, PDFs found).
#[tauri::command]
fn import_folder_as_shelf(
    folder: String,
    name: Option<String>,
    state: State<'_, AppState>,
) -> Result<(shelf_core::db::Shelf, usize), String> {
    if !Path::new(&folder).is_dir() {
        return Err(fail("not a directory"));
    }
    // default shelf name = folder's own name
    let name = name.unwrap_or_else(|| short_name_folder(&folder));
    let name = name.trim();
    if name.is_empty() {
        return Err(fail("shelf name cannot be empty"));
    }
    let (id, found) = {
        let lib = state.lib.lock().unwrap();
        lib.import_folder_as_shelf(name, &folder)
            .map_err(|_| fail(format!("a shelf named \"{name}\" already exists")))?
    };
    let shelf = state
        .lib
        .lock()
        .unwrap()
        .shelves()
        .into_iter()
        .find(|s| s.id == id)
        .expect("just created");
    Ok((shelf, found))
}

fn short_name_folder(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

#[tauri::command(async)]
fn search_content(
    query: String,
    state: State<'_, AppState>,
) -> Vec<shelf_core::library::ContentHit> {
    state.lib.lock().unwrap().search_content(&query, 200)
}

/// Open a file with the OS default handler (no in-app viewer — the goal is
/// finding PDFs, not hosting them) and record "last opened".
#[tauri::command]
fn open_path(path: String, state: State<'_, AppState>) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        // `start "" <file>` — the empty title keeps quoted paths intact
        std::process::Command::new("cmd")
            .args(["/C", "start", "", path.as_str()])
            .spawn()
            .map_err(|e| fail(e.to_string()))?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        #[cfg(target_os = "macos")]
        let program = "open";
        #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
        let program = "xdg-open";
        std::process::Command::new(program)
            .arg(&path)
            .spawn()
            .map_err(|e| fail(e.to_string()))?;
    }
    // remember when this book was last opened (side panel: "Last opened")
    state.lib.lock().unwrap().touch_opened(&path);
    Ok(())
}

/// Phase 1 of a scan: walk every root with live counters, then reconcile the
/// database — all inside [`shelf_core::library::Library::reconcile_shared`]
/// (brief locks only: the walk itself holds none, upserts take one brief
/// lock per 500-file batch, deletions one more brief lock).
///
/// The throttled closure below is the only app-side concern: IPC progress
/// at ~10 events/second plus the cancel check.
fn walk_and_reconcile(
    lib: &Arc<Mutex<shelf_core::library::Library>>,
    app: &AppHandle,
    cancel: &AtomicBool,
) -> Result<shelf_core::library::ScanStats, String> {
    let last_emit = AtomicU64::new(0);
    let progress = |files_seen: usize, pdfs: usize| -> bool {
        let now = now_ms();
        if now - last_emit.swap(now, Ordering::Relaxed) >= 100 {
            let _ = app.emit(
                "scan://progress",
                Progress {
                    phase: "walk".into(),
                    done: pdfs,
                    total: 0,
                    current: String::new(),
                    files_seen,
                },
            );
        }
        !cancel.load(Ordering::SeqCst)
    };
    shelf_core::library::Library::reconcile_shared(lib, &progress)
        .map_err(|e| e.to_string())
}

/// Background rescan: walk + reconcile (metadata only), then a parallel
/// extraction pool that streams finished books back as `scan://batch`.
/// The UI boots from cache and calls this on every launch; the button stays
/// for manual refresh.
#[tauri::command]
async fn scan_library(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    {
        let mut busy = state.busy.lock().unwrap();
        if *busy == Busy::Working {
            return Err(fail("another operation is running"));
        }
        *busy = Busy::Working;
    }
    state.cancel.store(false, Ordering::SeqCst);

    let lib = state.lib.clone();
    let busy = state.busy.clone();
    let cancel = state.cancel.clone();

    std::thread::spawn(move || {
        let done = |busy: &Arc<Mutex<Busy>>| {
            *busy.lock().unwrap() = Busy::Idle;
        };

        // ---- phase 1: whole-library walk + reconcile, live counters ----
        let stats = match walk_and_reconcile(&lib, &app, &cancel) {
            Ok(s) => s,
            Err(e) => {
                let _ = app.emit("scan://error", e);
                let _ = app.emit(
                    "scan://done",
                    ScanDone { found: 0, added: 0, changed: 0, removed: 0, indexed: 0, failed: 1 },
                );
                done(&busy);
                return;
            }
        };
        let _ = app.emit(
            "scan://walkdone",
            serde_json::json!({
                "found": stats.found,
                "added": stats.added,
                "changed": stats.changed,
                "removed": stats.removed,
                "cancelled": stats.cancelled,
            }),
        );
        if stats.cancelled {
            let _ = app.emit(
                "scan://done",
                ScanDone {
                    found: stats.found,
                    added: stats.added,
                    changed: stats.changed,
                    removed: stats.removed,
                    indexed: 0,
                    failed: 0,
                },
            );
            done(&busy);
            return;
        }

        // ---- phase 2: parallel text extraction (worker pool) ----
        let queue: Vec<String> = {
            let guard = lib.lock().unwrap();
            guard
                .unindexed(1_000_000_000)
                .into_iter()
                .map(|(p, _, _)| p)
                .collect()
        };
        let total = queue.len();
        let queue = Arc::new(Mutex::new(queue));
        let (tx, rx) = mpsc::channel::<(String, shelf_core::library::PreparedIndex)>();

        let n_workers = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(2, 6);
        let mut handles = Vec::new();
        for _ in 0..n_workers {
            let queue = queue.clone();
            let tx = tx.clone();
            let cancel = cancel.clone();
            handles.push(std::thread::spawn(move || loop {
                if cancel.load(Ordering::SeqCst) {
                    return;
                }
                let path = { queue.lock().unwrap().pop() };
                let Some(path) = path else { return };
                // the slow half (pdf parsing) runs WITHOUT holding the lock
                let prepared = shelf_core::library::Library::prepare_index(&path);
                if tx.send((path, prepared)).is_err() {
                    return;
                }
            }));
        }
        drop(tx); // once every worker exits, the channel disconnects

        // collect results and commit them in batches — one transaction per
        // batch, one event per batch, so the list visibly fills in
        let mut indexed = 0usize;
        let mut failed = 0usize;
        let mut buffer: Vec<(String, shelf_core::library::PreparedIndex)> = Vec::new();
        let mut last_flush = Instant::now();
        loop {
            if cancel.load(Ordering::SeqCst) {
                break;
            }
            match rx.recv_timeout(Duration::from_millis(250)) {
                Ok(item) => buffer.push(item),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            if !buffer.is_empty()
                && (buffer.len() >= 40 || last_flush.elapsed() >= Duration::from_millis(300))
            {
                last_flush = Instant::now();
                flush_index_buffer(&lib, &app, &mut buffer, &mut indexed, &mut failed, total);
            }
        }
        flush_index_buffer(&lib, &app, &mut buffer, &mut indexed, &mut failed, total);
        for h in handles {
            let _ = h.join();
        }

        let _ = app.emit(
            "scan://done",
            ScanDone {
                found: stats.found,
                added: stats.added,
                changed: stats.changed,
                removed: stats.removed,
                indexed,
                failed,
            },
        );
        done(&busy);
    });
    Ok(())
}

/// Commit a batch of extraction results (one transaction) and stream the
/// updated books to the UI as `scan://batch`.
fn flush_index_buffer(
    lib: &Arc<Mutex<shelf_core::library::Library>>,
    app: &AppHandle,
    buffer: &mut Vec<(String, shelf_core::library::PreparedIndex)>,
    indexed: &mut usize,
    failed: &mut usize,
    total: usize,
) {
    if buffer.is_empty() {
        return;
    }
    for (_, p) in buffer.iter() {
        if p.text.is_empty() {
            *failed += 1;
        } else {
            *indexed += 1;
        }
    }
    let books = lib.lock().unwrap().commit_index_batch(buffer.as_slice());
    let current = buffer
        .last()
        .map(|(p, _)| short_name(p))
        .unwrap_or_default();
    let _ = app.emit("scan://batch", serde_json::json!({ "books": books }));
    let _ = app.emit(
        "scan://progress",
        Progress {
            phase: "index".into(),
            done: *indexed + *failed,
            total,
            current,
            files_seen: 0,
        },
    );
    buffer.clear();
}

// ------------------------------------------------------- covers (lazy) ----

/// A single-cover request: `reply` is the per-request oneshot back to the
/// invoking command.
pub struct CoverRequest {
    pub path: String,
    pub variant: i32,
    pub force: bool,
    pub reply: mpsc::Sender<Result<shelf_core::library::Book, String>>,
}

/// Generate (or shift to another take of) one cover, on demand. The command
/// submits to the single cover worker and waits on the blocking pool (the
/// grid fires up to ~4 of these at once — waiting on an async-runtime
/// thread would starve other commands). The worker holds the library lock
/// only to gather work and to commit, never during the render, so the UI
/// never waits on a mutex held over a slow render.
#[tauri::command]
async fn generate_cover(
    path: String,
    variant: i32,
    force: bool,
    state: State<'_, AppState>,
) -> Result<shelf_core::library::Book, String> {
    let (reply_tx, reply_rx) = mpsc::channel();
    state
        .cover_tx
        .lock()
        .unwrap()
        .send(CoverRequest {
            path,
            variant,
            force,
            reply: reply_tx,
        })
        .map_err(|_| fail("cover worker is not running"))?;
    match tauri::async_runtime::spawn_blocking(move || reply_rx.recv()).await {
        Ok(Ok(result)) => result,
        _ => Err(fail("cover worker dropped the request")),
    }
}

/// Re-extract this one book (side panel: "Re-index"). Extraction is slow,
/// so it runs on the blocking pool; the commit takes the lock briefly.
#[tauri::command]
async fn reindex_one(
    path: String,
    state: State<'_, AppState>,
) -> Result<shelf_core::library::Book, String> {
    let prepared = {
        let path = path.clone(); // the closure moves it; `path` is needed below
        tauri::async_runtime::spawn_blocking(move || {
            shelf_core::library::Library::prepare_index(&path)
        })
        .await
        .map_err(|_| fail("re-index failed"))?
    };
    let lib = state.lib.lock().unwrap();
    lib.commit_index(&path, &prepared);
    lib.book(&path).ok_or_else(|| fail("book not found"))
}

/// The single cover worker: gathers work under a brief lock, renders
/// outside it, commits under a brief lock, replies to the caller, and
/// announces the result so lazy grid tiles can update themselves.
fn cover_worker(
    lib: Arc<Mutex<shelf_core::library::Library>>,
    rx: mpsc::Receiver<CoverRequest>,
    app: AppHandle,
) {
    while let Ok(req) = rx.recv() {
        let result = generate_one_cover(&lib, &req);
        if let Ok(book) = &result {
            let _ = app.emit(
                "covers://one",
                serde_json::json!({ "path": &req.path, "book": book }),
            );
        }
        let _ = req.reply.send(result);
    }
}

fn generate_one_cover(
    lib: &Arc<Mutex<shelf_core::library::Library>>,
    req: &CoverRequest,
) -> Result<shelf_core::library::Book, String> {
    // brief lock: gather book + text
    let work = {
        let guard = lib.lock().unwrap();
        guard.cover_work(&req.path, req.variant, req.force)
    };
    let Some(work) = work else {
        return Err(fail("book not found"));
    };
    // still-valid PNG on disk: no render, no lock
    if let Some(cached) = &work.cached {
        return Ok(shelf_core::library::Book {
            coverPath: Some(cached.clone()),
            ..work.book
        });
    }
    // heavy render WITHOUT holding the library lock
    let job = shelf_core::cover::CoverJob {
        title: &work.book.title,
        author: &work.book.author,
        year: work.book.year,
        text: &work.text,
        variant: work.variant as u32,
    };
    let (img, info) = shelf_core::cover::make_cover(&job);
    let png = shelf_core::cover::to_png(&img);
    // brief lock: write the PNG + provenance
    lib.lock()
        .unwrap()
        .commit_cover(&req.path, &work, &png, &info)
        .ok_or_else(|| fail("cover write failed"))
}

// ---------------------------------------------------------------- misc ----

#[tauri::command]
fn cancel_ops(state: State<'_, AppState>) {
    state.cancel.store(true, Ordering::SeqCst);
}

#[tauri::command]
fn app_info(app: AppHandle) -> Result<serde_json::Value, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| fail(e.to_string()))?;
    Ok(serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "dataDir": dir.to_string_lossy(),
        "engines": shelf_core::engines::count(),
    }))
}

#[tauri::command]
fn reveal(path: String) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer")
            .arg("/select,")
            .arg(&path)
            .spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(parent) = Path::new(&path).parent() {
            let _ = std::process::Command::new("xdg-open")
                .arg(parent)
                .spawn();
        }
    }
}

// ------------------------------------------------------------------- main --

/// Whole-computer scope for first launch: every fixed drive on Windows, the
/// user's home directory elsewhere. "Choose folders instead" in the UI can
/// replace these via [`replace_roots`].
fn default_roots() -> Vec<String> {
    #[cfg(target_os = "windows")]
    {
        // enumerate fixed drives by probing C:\ .. Z:\
        let mut roots = Vec::new();
        for letter in b'C'..=b'Z' {
            let root = format!("{}:\\", letter as char);
            if Path::new(&root).is_dir() {
                roots.push(root);
            }
        }
        roots
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME")
            .ok()
            .map(|h| vec![h])
            .unwrap_or_default()
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .register_uri_scheme_protocol("shelf", |_ctx, request| {
            // shelf://localhost/<absolute path to a cover PNG>
            use percent_encoding::percent_decode_str;
            let uri = request.uri();
            let raw = uri.path().trim_start_matches('/');
            let path = percent_decode_str(raw).decode_utf8_lossy().into_owned();
            match std::fs::read(&path) {
                Ok(bytes) => tauri::http::Response::builder()
                    .header("Content-Type", "image/png")
                    .header("Cache-Control", "max-age=86400")
                    .body(bytes)
                    .unwrap(),
                Err(_) => tauri::http::Response::builder()
                    .status(404)
                    .body(Vec::new())
                    .unwrap(),
            }
        })
        .setup(|app| {
            let dir: PathBuf = app
                .path()
                .app_data_dir()
                .expect("app data directory should be resolvable");
            std::fs::create_dir_all(&dir)?;
            let db_path = dir.join("library.db");
            let covers_dir = dir.join("covers");
            // whole-computer default roots only on the very first launch —
            // if the user later removes every root we must not re-add them
            let first_launch = !db_path.exists();
            let lib = shelf_core::library::Library::open(&db_path, &covers_dir)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            if first_launch && lib.roots().is_empty() {
                for root in default_roots() {
                    let _ = lib.add_root(&root);
                }
            }
            let lib = Arc::new(Mutex::new(lib));
            // the single cover worker (lazy covers)
            let (cover_tx, cover_rx) = mpsc::channel::<CoverRequest>();
            let worker_lib = lib.clone();
            let worker_app = app.handle().clone();
            std::thread::spawn(move || cover_worker(worker_lib, cover_rx, worker_app));
            app.manage(AppState {
                lib,
                cancel: Arc::new(AtomicBool::new(false)),
                busy: Arc::new(Mutex::new(Busy::Idle)),
                cover_tx: Mutex::new(cover_tx),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_roots,
            add_root,
            replace_roots,
            remove_root,
            list_books,
            recent_books,
            list_shelves,
            create_shelf,
            rename_shelf,
            delete_shelf,
            shelf_books,
            add_to_shelf,
            remove_from_shelf,
            book_shelves,
            import_folder_as_shelf,
            ingest_paths,
            search_content,
            scan_library,
            generate_cover,
            reindex_one,
            cancel_ops,
            app_info,
            reveal,
            open_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running Shelf");
}
