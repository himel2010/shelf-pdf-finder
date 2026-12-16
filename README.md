# Shelf

A local PDF library for Windows (and Linux/macOS) with:

- **Whole-computer indexing at launch** — on first start Shelf indexes every
  fixed drive (Windows) or your home directory; every launch after that
  renders the cached library **instantly** and rescans quietly in the
  background. See [PERF.md](PERF.md) for the scorecard.
- **Fast search** — instant title/author/filename filtering plus full-text
  search across the extracted content of every document, backed by a local
  SQLite cache.
- **Auto-categorisation, no AI** — every book is word-matched onto a shelf
  (Mathematics, Biology, Philosophy, Poetry…) by a hand-auditable keyword
  table. Every decision is explainable: the UI shows you the words that
  drove it.
- **A unique procedural cover for every book, no AI** — 17 seeded generative
  engines (reaction-diffusion, strange attractors, slime-mould networks,
  Hilbert curves, L-system phylogenies…) in the *Kat the Poet Engineer*
  visual language. Same text in, same pixels out, forever.
- **Dark "library at night" theme** — deep warm charcoal, ivory text, covers
  that glow against the dark.

Code only, no models, no cloud, no AI anywhere.

## Quick start (Windows)

Prerequisites (one time):

1. **Rust** — install from <https://rustup.rs> (keep the defaults).
2. **Microsoft C++ Build Tools** — install "Desktop development with C++"
   from <https://visualstudio.microsoft.com/visual-cpp-build-tools/>
   (Tauri needs the MSVC toolchain; the Rust installer detects it).
3. **WebView2** — already included on Windows 10/11. Nothing to do.
4. **Node.js** — only for the npm path below
   (<https://nodejs.org>). Optional if you prefer plain cargo.

Then, in this folder:

```powershell
npm install          # once; installs the Tauri CLI helper
npm run dev          # compile and launch the app in dev mode
npm run build        # produce the installer in target/release/bundle/
```

Without npm (plain cargo):

```powershell
cargo install tauri-cli --version ^2
cargo tauri dev       # launch in dev mode
cargo tauri build     # produce the installer
```

The finished installer appears at
`crates/app/target/release/bundle/nsis/Shelf_0.1.0_x64-setup.exe`.

**Use release mode for real libraries** — the cover engines are numerical
simulations; debug builds are ~10x slower. (`tauri build` is always release.)

### Using it

1. **Launch** — on first run Shelf adds default roots itself: every fixed
   drive (`C:\` … `Z:\`) on Windows, `$HOME` on Linux/macOS. Don't want the
   whole computer? Click **Index one folder** in the empty state (or
   use **+ Add folder** any time) — nothing is copied, nothing is written
   next to your PDFs; all Shelf data lives in `%APPDATA%\dev.shelf.app\`
   (library.db + covers/).
2. **The first scan** walks your drives with a live counter
   ("12,381 files seen · 892 PDFs found"), lists every PDF it finds
   immediately, then extracts text, categorises and shelves each book in
   parallel — rows fill in as they finish. Subsequent launches render from
   the cache instantly and re-verify quietly in the background;
   **Rescan** forces a pass on demand, **Cancel** stops one.
3. **List by default** — the list view is dense (title, author, year, shelf,
   pages, size, modified) and generates no covers at all. Toggle **Grid**
   for covers: they are generated lazily, only for the tiles you can
   actually see, on a background worker.
4. **Click a row** — the side panel shows the cover, metadata (path, size,
   pages, shelf, modified, last opened, engine/palette/take) and the
   actions: **Open** (your system's default PDF viewer, recorded as
   "last opened"), **Show in folder** (reveal the file in Explorer),
   **Another take** (re-roll the design), **Regenerate** (redraw the same
   take), **Re-index** (re-extract this one book). Double-click a row/tile
   to open it directly.
   There is deliberately no in-app PDF viewer — the goal is finding PDFs
   and showing them beautifully.
5. **Search** — **Titles** filters names instantly (in-memory, no IPC per
   keystroke); **Inside books** runs full-text search over extracted
   content. Clicking a content hit opens the side panel for that book.

## What gets skipped on a whole-computer walk

`crates/core/src/scan.rs` keeps a user-editable skip-list of noisy directory
names (matched case-insensitively on each path component, whole-name
equality): `windows`, `winnt`, `program files`, `program files (x86)`,
`programdata`, `$recycle.bin`, `system volume information`, `packages`,
`windowsapps`, `node_modules`, `.git`, `__pycache__`, `site-packages`.
`packages`/`windowsapps` stand in for the whole Store-app data forest.
Edit the list freely — e.g. delete `packages` if your PDFs live in a
directory with that name that you actually want indexed.

## How covers work (the two-stage pipeline, no AI)

```
extracted text ─► STAGE 1  router: keyword profiles score the text
                           → picks the ENGINE (the design algorithm)
                           → picks the PALETTE FAMILY (12 families)
              ─► STAGE 2  SHA-256(title|author|text) seeds a PCG64 PRNG
                           → several deterministic takes are rendered
              ─► STAGE 3  the TASTE GATE (taste.rs — raster mathematics,
                           no AI): coverage, occupancy, spread, balance,
                           void, texture, structure; broken takes are
                           vetoed with printable curator notes
                           ("adrift — a doodle floating on empty plate")
                           and the best passing take is bound
              ─► bookbinder chrome: 720x1080 plate, hairline frame,
                 algorithm credit, serif title, author/year footer, grain
```

- **17 engines** — round 3: Gray-Scott reaction-diffusion, Clifford strange
  attractor, causal DAG network, domain-warped fBm contours, curl-noise flow
  field, Hilbert curve order 6, diffusion-limited aggregation, Physarum
  transport network, damped harmonograph, Apollonian circle packing, type
  river, De Stijl recursive subdivision; plus the round-1/2 favourites kept
  routable: cellular-automaton lattice, L-system lineage, boids swarm,
  Gray-Scott halftone dapple, NEAT-style genome network.
- **The taste gate (round 6, rubric v9)** — `crates/core/src/taste.rs`
  mirrors the Python curator (`scripts/atlas_r6/taste6.py`): every cover is
  the best of 4 deterministic takes judged by pure raster mathematics —
  ink coverage, plate occupancy, spread entropy, balance, dead zones,
  texture and stroke density. The v9 lesson is locked in the gate's
  doc and tests: a scalar gate may only kill the truly broken (blank,
  one adrift mark, flat wash, clumped, noise); it must never veto a
  composition class. The v8 gate rejected delicate line compositions
  and full-plate tonal fields the user explicitly loved — v9 admits
  them and lets the score rank them. No first-render oddity ships. The
  veto list (`VETO_ENGINES`) is where user feedback from the 5-keep-1
  loop lands as data.
- **Deterministic** — the same book always gets byte-identical covers; the
  "Another take" button shifts the seed instead of touching the text.
  The engine set is locked by golden byte-hash tests (`tests/regress.rs`)
  captured from the approved output, so a refactor cannot silently change
  a cover you already have on disk.
- Covers are generated on demand (visible grid tiles, panel buttons) by a
  single background worker that only holds the database lock to gather work
  and to commit — never during a render.

The router keyword tables live in `crates/core/src/router.rs`; the shelf
categories in `crates/core/src/categorize.rs`; the palettes in
`crates/core/src/palette.rs`. All plain, hand-editable tables.

## Performance

Everything (voidtools) reads the NTFS MFT directly — admin territory. Shelf's
bet instead: parallel skip-listed walk + persistent SQLite cache + streaming
UI, aiming for the same *feel* (instant from cache, progressive on cold
start). [PERF.md](PERF.md) tracks the scorecard against that rubric, with a
bench harness:

```powershell
cargo run -p shelf-core --release --bin bench          # 20 dirs x 500 files
cargo run -p shelf-core --release --bin bench 200 500  # 100,000 files
```

## Project layout

```
shelf/
├── crates/
│   ├── core/              shelf-core: the whole cover system + library
│   │   ├── src/
│   │   │   ├── pcg.rs         PCG64 PRNG (self-contained, stable forever)
│   │   │   ├── taste.rs       the taste gate: raster-math curation (r5)
│   │   │   ├── text.rs        tokenizer + light stemming (reference-compatible)
│   │   │   ├── router.rs      STAGE 1 keyword router (17 engine profiles)
│   │   │   ├── categorize.rs  shelf categories (19 keyword tables)
│   │   │   ├── palette.rs     12 duotone palette families
│   │   │   ├── engines/       the 17 seeded engines (modern.rs, legacy.rs)
│   │   │   ├── chrome.rs      bookbinder: plate frame + typography + grain
│   │   │   ├── cover.rs       pipeline entry (make_cover + taste search)
│   │   │   ├── scan.rs        jwalk parallel PDF discovery (+ skip-list)
│   │   │   ├── extract.rs     pdf-extract text + lopdf metadata (panic-safe)
│   │   │   ├── db.rs          SQLite cache (rusqlite, bundled, batched tx)
│   │   │   ├── library.rs     orchestration: scan/index/covers/search
│   │   │   └── bin/bench.rs   perf scorecard harness
│   │   └── tests/         library.rs (end-to-end: fixtures on the fly),
│   │                       db_scan.rs (persistence + walk semantics),
│   │                       regress.rs (golden byte-hash lock),
│   │                       router.rs (routing + determinism + QA)
│   └── app/               shelf-app: thin Tauri v2 shell (commands, events,
│                          cover protocol, extraction pool, cover worker)
├── ui/                    static frontend (no build step): list/grid,
│                          search, side panel, dark theme
├── PERF.md                performance scorecard + iteration log
├── fonts/                 Gentium Book Plus (SIL OFL 1.1) — also embedded
└── Cargo.toml
```

## Verification (already run on this tree)

- `cargo test -p shelf-core --release` — 29 tests across four suites:
  - **library.rs** — the full app flow on real PDFs generated by the test
    itself: walk → reconcile → index → categorise → cover → cache → content
    search → change/delete reconciliation. Includes a test that takes the
    library lock *from inside the walk's progress callback*, proving the
    walk never blocks Open/search/cover requests.
  - **db_scan.rs** — upsert Added/Changed/Unchanged semantics, deletion
    diffing, LIKE wildcard escaping (literal `%` and `_`), unicode-safe
    snippets, skip-list + case-insensitive discovery, progress + cancel.
  - **regress.rs** — the golden lock: every engine rendered at 8 fixed
    seeds, raw bytes hashed and compared against the approved v3 output;
    two full covers + one alternate take lock the whole pipeline. If a
    change alters cover pixels, this fails on purpose.
  - **router.rs** — all 12 reference books route to their intended engines,
    determinism, variant shift, per-engine ink QA, filename parsing.
- `cargo clippy -p shelf-core --all-targets -- -D clippy::correctness` and
  the same for `-p shelf-app` — zero correctness findings.
- **Mutation testing** — the suite was verified non-vacuous by deliberately
  breaking the code 15 ways (empty router profile, unindexed writes,
  accept-all scanner, disabled skip-list, variant-blind seeds, delete-all
  reconcile, unescaped LIKE, blind taste gate, empty snippets, gutted
  categories, delete-on-cancel, variant-blind cache, unwritten covers,
  unindexed changes, hardcoded engine modes): **15/15 mutants killed**.
- `cargo run -p shelf-core --release --bin bench` — the perf scorecard harness;
  run it on your machine (optionally with bigger numbers, e.g. `bench 200 500`)
  and fill in PERF.md's "our measured number" column.

## Notes & limits (v2)

- **Search speed**: discovery uses a parallel skip-listed walk + SQLite
  cache. First scan of a huge drive takes seconds; afterwards everything is
  instant from the cache. Everything-style raw-MFT enumeration (USN
  journal) is a possible future upgrade — it needs admin rights and
  low-level NTFS access.
- **Scanned PDFs** (no text layer) get indexed as "General"; their cover is
  seeded from title/author/filename and stays unique.
- Text extraction uses the first 60 pages / 64k characters per book —
  plenty for routing and search of typical documents.
- A cover generated before its book was indexed (lazy grid during a cold
  scan) is invalidated on indexing; the next visible request re-renders it.
- Bundled open-source fonts: Gentium Book Plus (SIL OFL 1.1) in `fonts/`
  and embedded in the core crate.
