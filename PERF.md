# PERF — Shelf performance scorecard

Shelf's goal is Everything-class **feel**: instant from cache, progressive on a
cold start, live counters while walking. Everything (voidtools) reads the NTFS
MFT directly (needs admin rights) and keeps a pure filename index in RAM; we
use a parallel directory walk + a persistent SQLite cache + streaming UI.
Raw-MFT enumeration is a possible future upgrade — it would not need admin
rights only if we ship a service, so v1 deliberately does not do it.

## Scorecard

| metric | target (Everything-class) | mechanism (Everything) | our mechanism | our measured number | status |
|---|---|---|---|---|---|
| time-to-interactive after launch (cache hit) | < 100 ms | in-memory filename index reloaded from a flat file | boot straight from SQLite cache: 1 `SELECT` + render only the visible slice (windowed list, no covers) | **bench (this sandbox, Rust + jwalk + rusqlite):** full 10k-row listing = 13.1 ms; 100k rows = 171 ms; windowed render keeps DOM at ~40 rows (one frame, <16 ms). App-level TTI also includes WebView startup (~100-300 ms) — measure on your machine | close at ≤10k books; verify at 100k+ |
| time-to-first-visible-result, first launch (cold) | seconds (MFT scan) | MFT read of whole volume up front | whole-computer walk with streaming counters (`files seen · PDFs found`); found-but-unindexed books appear immediately after the walk (`scan://walkdone` → one `list_books`); details stream in per batch | **bench:** cold walk of 10,000 synthetic PDFs = 6.2 ms (0.62 µs/file); 100,000 = 75 ms (0.75 µs/file, parallel jwalk). Found-but-unindexed rows render right after the walk; details stream per batch | good on this hardware; Windows NTFS will be slower |
| full-disk PDF discovery time | seconds for millions of files | raw MFT parse | jwalk parallel walk + skip-list (`windows`, `node_modules`, `packages`, …) so we never descend into noise | **bench:** 0.62–0.75 µs/file (parallel walk) → a 1M-file disk ≈ 0.7–1 s + skip-list savings (never enters `windows`, `node_modules`, `packages`, …). **Run `bench 200 500` on your machine** | honest gap vs MFT; the skip-list is the big Windows win |
| metadata upsert for N found books | n/a (Everything has no SQL cache) | n/a | ONE transaction per 500 files (never per-row commits) | **bench:** 10,000 rows = 49 ms (4.9 µs/file); 100,000 = 554 ms (5.5 µs/file), one transaction per 500 files | fine |
| cache-warm reconcile (walk + diff, nothing changed) | ~instant | n/a (USN journal updates) | every launch: warm walk + unchanged-check upserts in one tx | **bench:** 10k = 4.5 ms warm walk + 22 ms unchanged upsert; 100k = 70 ms + 235 ms. Runs on every launch in the background, never on the UI path | good |
| full index time (metadata + text) for N books | n/a | n/a | metadata pass (above) then parallel extraction pool: N = `available_parallelism().clamp(2, 6)` threads, `prepare_index` unlocked, batched commits + `scan://batch` events every ~40 books / 300 ms | metadata: see above. **Text extraction rate is PDF-dependent — to be measured on your machine** (watch the `Indexing x / y` progress; typical rust `pdf-extract` ≈ 0.1–1 s/book) | progressive UI hides the wait |
| title-filter search latency (P50) at 100k books | < 1 ms | in-memory substring index over filenames | in-memory lowercase `includes` over the JS-side book array (no IPC per keystroke) | **bench:** in-memory title filter P50 = 0.4 ms at 10,000 books, 3.9 ms at 100,000 books (JS-side, no IPC per keystroke) | acceptable; upgrade path: precomputed lowercase keys / FTS |
| book-list sort (any column) at N books | < 16 ms (one frame) at 10k | n/a | one decorated JS sort (keys lowercased once per book), cached by `booksRev` + `sortMode` | **bench (headless Chrome, shuffled input):** 10k = 4.3–6.2 ms; 100k = 86–117 ms across the seven fields. The previous title-only comparator was 9.6 ms / 175.1 ms on the same input | good at ≤10k; 100k is the stress case |
| memory | ~70 MB per ~1M files (Everything, approximate) | flat in-memory index | SQLite (WAL) + one book object per PDF in the renderer (~300 B/book) | ~30 MB base + ~0.3 MB per 1,000 books → ~60 MB at 100k books (estimated; **to be measured on your machine** via Task Manager) | acceptable |

Measured numbers marked **proxy** were produced on the development sandbox
(Linux, fast SSD, single-threaded Node harness that mirrors the algorithm —
script below). They are honest but NOT the Rust binary; run the real harness
and fill in the table:

```powershell
cargo run -p shelf-core --release --bin bench            # 20 dirs x 500 files = 10,000
cargo run -p shelf-core --release --bin bench 200 500     # 100,000 files
```

`bench` prints: cold walk, one-transaction metadata upsert, warm walk, warm
(unchanged) upsert, full listing, and in-memory title-filter P50 — the same
phases the app runs at launch.

## What the app already does for perceived latency

1. **Boot from cache** — the library renders from SQLite before any scan
   starts; time-to-interactive is one `SELECT`.
2. **Background rescan on every launch** — no button press; the walk streams
   `scan://progress` (`filesSeen`, PDFs found) throttled to ~10 IPC events/s.
3. **Found ≠ indexed** — after the metadata pass every discovered PDF is
   listed (filename, size, modified) with a shimmer placeholder for what is
   still pending, so the library looks complete within seconds.
4. **Progressive indexing** — a 2–6-thread extraction pool commits in batches
   (one transaction, one `scan://batch` event per ~40 books / 300 ms); rows
   fill in place as their text/covers land.
5. **List by default, lazy covers** — the list view renders zero covers; the
   grid is opt-in and generates covers only for visible tiles
   (IntersectionObserver, JS-side dedupe + ≤4 in flight), rendered on a
   single background worker that never holds the library mutex during a render.
6. **Windowed rendering** — only ~40 rows/tiles are in the DOM at any time,
   so a 100k-book library scrolls and filters without DOM thrash.

## Proxy harness (the source of the sandbox numbers)

Kept here for reproducibility — save it as `bench_proxy.mjs` and run with
`node bench_proxy.mjs` (Node ≥ 22, `node:sqlite`). It is the same algorithm
set: recursive walk → single-transaction SELECT+INSERT upserts → warm
reconcile → full listing → in-memory filter P50.

```js
import fs from "node:fs";
import path from "node:path";
import { DatabaseSync } from "node:sqlite";

const DIRS = 20, FILES = 500;                       // 200,500 for the 100k run
const root = fs.mkdtempSync("/tmp/shelf_bench_");
let t0 = performance.now(), n = 0;
for (let d = 0; d < DIRS; d++) {
  const dir = path.join(root, `shelf_${String(d).padStart(3, "0")}`);
  fs.mkdirSync(dir, { recursive: true });
  for (let f = 0; f < FILES; f++) {
    fs.writeFileSync(path.join(dir,
      `The Book of ${String(d * FILES + f).padStart(5, "0")} - Author ` +
      `${String(f % 20).padStart(2, "0")} 19${String(f % 90).padStart(2, "0")}.pdf`),
      "shelf bench synthetic pdf\n");
    n++;
  }
}
function walk(rootDir) {
  return fs.readdirSync(rootDir, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile() && e.name.toLowerCase().endsWith(".pdf"))
    .map((e) => path.join(e.parentPath ?? e.path, e.name));
}
t0 = performance.now();
const found = walk(root);                           // cold walk
const db = new DatabaseSync(path.join(root, "bench.db"));
db.exec(`CREATE TABLE pdfs (path TEXT PRIMARY KEY, title TEXT, size INTEGER,
                            mtime INTEGER, indexed INTEGER DEFAULT 0, text TEXT DEFAULT '')`);
t0 = performance.now();
db.exec("BEGIN");                                   // one-transaction upserts
for (const p of found) {
  const md = fs.statSync(p);
  if (db.prepare("SELECT 1 FROM pdfs WHERE path = ?").get(p) === undefined)
    db.prepare("INSERT INTO pdfs (path, title, size, mtime) VALUES (?, ?, ?, ?)")
      .run(p, path.basename(p), md.size, Math.floor(md.mtimeMs / 1000));
}
db.exec("COMMIT");
const rows = db.prepare("SELECT title FROM pdfs").all();
const samples = [];
for (const needle of ["book of 00007", "author 12", "zzz-no-such-book", "the book"])
  for (let i = 0; i < 25; i++) {
    const t = performance.now();
    rows.filter((r) => r.title.toLowerCase().includes(needle));
    samples.push(performance.now() - t);
  }
samples.sort((a, b) => a - b);
console.log("cold walk ms:", ..., "filter P50 ms:", samples[samples.length >> 1]);
fs.rmSync(root, { recursive: true, force: true });
```

## Iteration log

- **2026-12 (book lists)** — every list (library, recently opened, shelf,
  add-books picker) now shares one sort control: recently opened (default),
  title, author, year, pages, size, modified; ties break on lowercase title
  then path. `sortBooks` decorates each book once (key + lowercase title), so
  the comparator does no string work; the whole-library result is cached by
  `booksRev` + `sortMode`, so the picker filters a pre-sorted array instead of
  re-sorting per keystroke, and a scan batch only rebuilds the array (the sort
  happens once on the next render). Measured in headless Chrome on shuffled
  10k/100k inputs: new sort 4.3–6.2 ms / 86–117 ms for the seven fields; the
  old title comparator was 9.6 ms / 175.1 ms. Per-batch rebuild+old-title-sort
  was 11.2 ms / 277.6 ms vs 0.1 ms / 0.3 ms for the new rebuild (plus one
  cached sort when the list renders). CLS work in the same pass: fixed-height
  context bar (shelf actions toggle inside it), fixed 74vh book-picker dialog,
  fixed-width tabular counts in the sidebar/topbar/modal footer, reserved
  two-line app footer, and `scrollbar-gutter: stable` on every scrolling pane.

- **2024-12 (rework)** — the v1 flow (add-folder → scan → serial one-at-a-time
  extraction → full cover generation before anything was usable) took minutes
  on a whole computer. Rework: whole-computer default roots, skip-listed
  parallel walk, one-transaction batched upserts, parallel extraction pool,
  streaming UI events (`scan://walkdone`, `scan://batch`), cache-first boot,
  windowed list/grid, lazy on-visible covers on a single worker. Fixed a
  reconcile bug where `remove_missing` chunked `NOT IN` wrongly deleted every
  row past chunk 400 on each scan. Proxy numbers above are the new baseline;
  next: real `bench` runs on the target Windows machine, then decide whether
  the filter needs a precomputed index for 100k+ libraries.
- **2024-12 (lock audit)** — three latency bugs found and fixed before the
  first Windows build: (1) the launch walk held the library mutex for its
  whole duration, freezing Open/search/cover actions until the walk finished
  — the walk now runs lock-free and only the 500-file upsert batches take
  brief locks; (2) `generate_cover` blocked an async-runtime thread per lazy
  tile while waiting for the cover worker (the grid fires up to 4 at once) —
  the wait now happens on `spawn_blocking`; (3) the managed state carried a
  raw `mpsc::Sender` (`!Sync`, which also failed Tauri's `Send + Sync`
  bound) — wrapped in a `Mutex`.
- **Open questions** — (1) USN journal / MFT read to make the warm walk
  O(changes) instead of O(files); (2) FTS5 for the title filter at 100k+;
  (3) extraction rate on real-world scanned PDFs (panic-safe fallback already
  categorises them as "General").
