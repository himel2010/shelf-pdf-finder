# Verification — what was actually run, and what it proved

This file is the empirical record for the v4 tree. Every claim below was
executed, not asserted. Reproduce any of it with the commands given.

## 1. It compiles

| check | result |
|---|---|
| `cargo check -p shelf-core --all-targets` | 0 errors, 0 warnings |
| `cargo check -p shelf-app` | 0 errors, 0 warnings |
| `cargo clippy -p shelf-core --all-targets -- -D clippy::correctness` | 0 findings |
| `cargo clippy -p shelf-app -- -D clippy::correctness` | 0 findings |
| `node --check ui/app.js` | syntax OK |

The E0382 (`borrow of moved value: path`, `reindex_one`) was reproduced in
a Linux sandbox from the exact v3 source, then fixed by cloning `path`
before it moves into the `spawn_blocking` closure. The app-side fix also
surfaced (and fixed) a *second* latent build error Windows would have hit
next: the Tauri context macro requires RGBA icons; `icons/*.png` were RGB
and were converted to RGBA.

Style-level clippy lints (too-many-arguments on engine functions, etc.)
are intentionally left: the engine code is a byte-stable port and cosmetic
churn risks the determinism guarantee. One deliberate exception is
documented inline: `harmonograph` uses `6.28`, not `TAU`, because it is a
verbatim reference parameter — replacing it would change every
harmonograph cover.

## 2. The tests are not vacuously true — mutation testing

The suite was attacked with 15 deliberate bugs; a mutation that survives
means some assertion cannot fail, i.e. a vacuous test. **15/15 killed.**

| # | mutation (bug injected) | caught by |
|---|---|---|
| M01 | reaction_diffusion keyword profile emptied | router routes all 12 books wrongly |
| M02 | `store_index` never sets `indexed=1` | index loop never terminates (guard) |
| M03 | scanner accepts every file, not just PDFs | skip-list/extension test finds `notes.txt` |
| M04 | `node_modules` removed from skip-list | same test finds `hidden.pdf` |
| M05 | cover seed ignores the variant | variant-shift test: identical bytes |
| M06 | `remove_missing` deletes every row | deletion-diff test loses kept row |
| M07 | LIKE wildcards no longer escaped | literal `%`/`_` test matches bait rows |
| M08 | changed files keep stale index state | e2e: changed file still "indexed" |
| M09 | taste gate never rejects (threshold 0) | gate test: broken classes pass |
| M10 | snippet returns empty on no-match | snippet test: empty head rejected |
| M11 | Mathematics category renamed | e2e: Hardy lands on wrong shelf |
| M12 | cancelled walk still deletes | cancel test: rows vanish |
| M13 | cover cache ignores the variant | e2e: take-2 wrongly served from cache |
| M14 | cover PNG never written to disk | e2e: cover file missing |
| M15 | lineage engine mode hardcoded (rng stream shifted) | golden hash lock |

Two earlier mutations initially *survived* — each exposed a real gap that
was then closed:

- The LIKE test had no bait rows, so removing the escaping passed it.
  Rows like `snakeXcase` / `100 percent` were added: they match the
  wildcard reading but must not match the literal one.
- The golden hash lock originally used one seed per engine and missed a
  mutation that only changed one of three branch choices. The lock now
  renders every engine at **8 seeds** (and asserts the seeds disagree,
  i.e. the lock itself covers real variety).

That same "the lock must have teeth" assertion found a real product bug:
the **hilbert engine consumed no seed at all** — every book routed to it
would have rendered pixel-identical art, dead against the
"no two alike" premise. Fixed: the accent band along the curve is now
seeded; only hilbert's golden hashes changed (verified engine-by-engine).

## 3. Test suite (29 tests, `cargo test -p shelf-core --release`)

- `tests/library.rs` (3) — end-to-end on real PDFs the test writes itself
  (Helvetica text layer + Info dictionary): walk → reconcile → parallel
  index loop → metadata-beats-filename → categorisation (Chemistry /
  Mathematics / Literature & Poetry) → covers (720×1080, PNG > 10 KB,
  file on disk, deterministic engine+seed re-plan) → cache semantics
  (same take cached, new take fresh, force bypasses) → content search
  (case-insensitive, snippet contains the query) → last-opened →
  reconcile handles deleted (removed=1) and changed (re-index, stale
  cover cleared) files. Plus: a cancelled walk deletes nothing, and a
  walk that takes the library lock from inside its own progress callback
  (proving the walk holds no lock — the responsiveness model).
- `tests/db_scan.rs` (6) — upsert Added/Changed/Unchanged, warm reconcile
  is a no-op, deletion diffing, literal `%`/`_` search, unicode-safe
  snippets (İ-before-match cannot panic on char boundaries), skip-list +
  `.PDF` case, progress streams, cancel returns partial.
- `tests/regress.rs` (4) — golden byte-hash lock (17 engines × 8 seeds,
  plus 3 full-pipeline covers incl. an alternate take), palette-registry
  consistency, router/engine registry agreement.
- `tests/router.rs` (8) — 12-book routing, seed fallback variety,
  determinism, variant shift, per-engine ink, full-pipeline shape,
  filename parsing, categorisation.
- unit (8) — PCG64 determinism/ranges; the taste gate's broken classes,
  ideal band, delicate-line class, full-plate fields, structured fields.

## 4. Refactor is byte-identical (regression proof)

`dapple` and its fallback shared ~70 duplicated simulation lines; they
were deduplicated into pure helpers with the rng consumption order kept
identical. Proof: all 17 engines + full covers hashed before and after
the refactor — **byte-identical**, and the old code was extracted from
the shipped v3 zip, so the comparison baseline is the exact code that
was running. The pre/post hashes are now the committed golden values in
`tests/regress.rs` (profile-stable: verified identical in debug and
release).

## 5. UI smoke test (real app.js in a headless browser)

`ui/app.js` was loaded unmodified against a stubbed `window.__TAURI__`
(8 books, a background scan cycle, lazy cover arrival). Verified:
boots from "cache" and renders 8 rows with the correct count
("8 / 8 PDFs"); title filter narrows to 1 row; the side panel opens with
all 12 metadata fields (engine "reaction diffusion", last-opened date);
grid view renders 8 tiles and lazy covers arrive for tiles that had none;
"inside books" search returns hits with title + snippet; the panel
closes; zero page errors.

## 6. Performance harness

`cargo run -p shelf-core --release --bin bench` runs (sample numbers from
the verification sandbox, 2,000 synthetic files: cold walk 1.6 ms, batch
upsert 9.8 ms, warm reconcile walk 1.1 ms + upsert 4.2 ms, full listing
2.6 ms, title-filter P50 0.02 µs/book). Run it on your machine for
PERF.md's "our measured number" column.

## 7. Line accounting

| | v3 | v4 |
|---|---|---|
| shipped code (non-test Rust + UI) | 7,379 | 6,955 |
| tests | 169 | 1,076 |
| total | 7,548 | 8,031 |

Deleted: `atlas.rs` (96), `e2e.rs` (118, superseded by the real test
suite), dead API surface (`search_names`, `index_one`,
`books_without_covers`, `set_category`, `route_preview`, `TextStats`,
`LEGACY_BOOKS`, two unused PCG helpers), ~95 duplicated lines of
reconcile logic in the app, ~55 duplicated Gray-Scott lines, legacy
corpus data. Added: the hilbert seed fix, the snippet unicode fix,
`reconcile_shared`, the test suites. Every remaining public function has
a caller; nothing in the tree is dead weight. A literal 50% cut would
mean deleting engines or UI features, which "without breaking anything"
forbids — say the word and I'll cut deeper with an explicit list of what
goes.

---

# V5 record — 511 design languages (this release)

## What changed since v4

1. **Word-matched categorisation deleted** (user decision: "unreliable
   and meaningless"). `router.rs`, `text.rs` and `tests/router.rs` are
   gone; species selection is 100% seed-indexed over the registry. The
   only text-driven choices left are the golden-set pins in `pins.rs`
   — and all 13 WAVE1-RESTORE pins were restored verbatim once their
   species landed (verified by `pins_resolve_to_real_species`).
2. **The registry grew from 211 to 511 species** across 18 design-language
   families (attractor, curve, cosmos, diagram, textile, op, wave, carto,
   type, organic, music, mono + the earlier flow/grid families and the
   atlas-ported species). Every new family passed the famdev harness
   contract before porting: 25 engines, unique names, real palettes,
   taste gate >= 1/5 seeds per engine, average score >= 35, >= 4/5 seeds
   render distinctly, no two engines near-identical, family gate rate
   >= 70%. Delivered families scored 99-100% gate with averages 65-81.
3. **COVER_HASHES recaptured at the final 511-species registry size** —
   a deliberate, reviewable change: seed-indexed selection re-maps every
   book's species when the registry grows (except the pinned golden set;
   turing1952 still lands on reaction_diffusion). The recapture ran in
   release mode; the hashes hold for debug too (verified by the suite).

## v5 verification (all executed, not asserted)

| check | command | result |
|---|---|---|
| compile | `cargo check -p shelf-core --all-targets` | 0 errors, 0 warnings |
| compile | `cargo check -p shelf-app` | 0 errors, 0 warnings |
| full suite | `cargo test -p shelf-core --release` | **110/110 pass** (88 lib + 6 db_scan + 3 library + 11 registry + 2 regress) |
| registry uniqueness | strict name extraction over all EngineDefs | 511 unique, **0 duplicates** |
| engine golden lock | `engine_output_bytes_are_locked` | 17 classics x 8 seeds byte-identical (warning cleanup + port surgery changed no pixel) |
| cover pipeline lock | `full_cover_pipeline_bytes_are_locked` | 3 covers (incl. alternate take) byte-identical after recapture |
| seed spread | `seed_selection_spreads_across_species` | n = max(2000, 8*511) = 4088 draws; unhit species 0..slack, no species dominates (recalibrated: at 511 species, 2000 draws had E[unhit] ~= 10 with sd 3.2 — the 2% slack is now far above the coupon-collector floor, so any unhit mass is real bias) |
| atlas render | `cargo run --release --bin atlas` | 511 plates rendered at fixed seeds; gate 499/511 at that seed; score min 44.6 / median 72 / p90 85; **0 plates flat or blank** |
| diversity | `cargo run --release --bin diversity` | 130,305 pairwise 64x64 grayscale MAD: **0 true duplicates** (MAD < 2), 10 pairs MAD < 4 (sparse-attractor classics vs sparse geometries), mean Hamming on 8x8 ahash 28.4/64 |
| per-family teeth | in-file `species_render_pass_gate_or_near` (18 families) | each new species must pass the taste gate at >= 2/3 test seeds — this caught and forced the fix of `attractor_dejong_margins` (redesigned as a 3-panel composition so a degenerate orbit can never blank the plate) |
| determinism | `species_are_deterministic_and_seed_sensitive` (per family) | same seed = same bytes; different seeds = different bytes, for all 494 family species |

## Known accepted marginalia

- 12/511 species miss the taste gate at the atlas seed (single-seed
  near-misses, scores 50-74). The production curator searches 4 probes
  per cover, so a marginal take never ships; the per-family tests demand
  2/3 seeds pass.
- The v4 mutation-testing table's router mutations (M01, M11) went away
  with the router; the mutation discipline continues in the registry
  tests (a broken modulo or biased selection fails
  `seed_selection_spreads_across_species`; a changed engine byte fails
  the golden lock).
