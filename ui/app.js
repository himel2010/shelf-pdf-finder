/* Shelf — UI logic. Plain JS, no build step, no framework.
 *
 * The v5 app model (index-first):
 *   1. Launch → index every PDF on the computer (background, live counters);
 *      the app stays a *search engine over the index*.
 *   2. Covers are NOT batch-generated at launch — only the 10 most recently
 *      opened books get covers (the "Recently opened" tab, always a grid).
 *      Everything else renders on demand: search results / shelf tiles that
 *      are actually visible generate slowly in the background.
 *   3. Shelves are the user's own collections: create them in-app, import a
 *      folder, drop PDFs on the app, or use "+" to search the index and add.
 *      No automatic word-matching categorisation — shelves are yours.
 *
 * Both views are windowed (only the visible slice is in the DOM), so a
 * whole-computer library stays smooth.
 */

const { invoke, convertFileSrc } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

// ------------------------------------------------------------------ state --
let books = [];            // every indexed book, unordered (source of truth: bookIdx)
let booksRev = 0;          // bumped when `books` is replaced or a book changes in place
let bookIdx = new Map();   // path -> book
let visibleList = [];      // cached filtered + sorted list (see ensureList)
let listDirty = true;
let dataVersion = 0;       // bumped whenever row content may have changed

// Sort options — one per list column plus last-opened. `desc` picks the
// natural direction for the field; ties always fall back to title, then path,
// so the order is total and deterministic.
const SORTS = {
  recent: { desc: true, key: (b) => b.lastOpened || 0 },
  title: { desc: false, key: (b) => (b.title || shortName(b.path)).toLowerCase() },
  author: { desc: false, key: (b) => (b.author || "").toLowerCase() },
  year: { desc: true, key: (b) => b.year || 0 },
  pages: { desc: true, key: (b) => b.pages || 0 },
  size: { desc: true, key: (b) => b.size || 0 },
  modified: { desc: true, key: (b) => b.mtime || 0 },
};
const SORT_DEFAULT = "recent";
/** Stored sort key, falling back to recently-opened when unknown/absent. */
function readSort(v) {
  return Object.prototype.hasOwnProperty.call(SORTS, v) ? v : SORT_DEFAULT;
}
let sortMode = readSort(localStorage.getItem("shelf.sort5"));

// context: "recent" | "all" | "shelf"
let ctx = "recent";
let currentShelf = null;   // Shelf object when ctx === "shelf"
let shelves = [];

let recentBooks = [];      // the 10 most recently opened (cover grid)
let recentDirty = true;

let query = "";
let mode = "titles";      // titles | inside
let view = localStorage.getItem("shelf.view5") || "grid"; // list | grid
let busy = false;
let contentHits = [];
let panelBook = null;

const sliceEl = new Map(); // path -> rendered row/tile in the current window
let winKey = "";

// lazy covers (grid view only)
const COVER_CAP = 4;      // max simultaneous render requests
const coverQueue = [];
const coverPending = new Set();   // queued + in flight
const coverInflight = new Set();
const coverFailed = new Set();    // don't retry failed tiles this session

const RECENT_LIMIT = 10;

const $ = (id) => document.getElementById(id);

/** The recent tab is always a cover grid; everything else follows the toggle. */
function effView() {
  return ctx === "recent" ? "grid" : view;
}

// ------------------------------------------------------------------ init --
async function init() {
  $("btn-add-folder").onclick = addFolder;
  $("btn-add-folder-2").onclick = addFolder;
  $("btn-choose-folders").onclick = chooseFolders;
  $("btn-scan").onclick = () => runScan(false);
  $("btn-cancel").onclick = () => invoke("cancel_ops");
  $("btn-new-shelf").onclick = newShelf;
  $("btn-import-shelf").onclick = importFolderAsShelf;
  $("nav-recent").onclick = () => setCtx("recent");
  $("nav-all").onclick = () => setCtx("all");
  $("mode-titles").onclick = () => setMode("titles");
  $("mode-inside").onclick = () => setMode("inside");
  $("view-list").onclick = () => applyView("list");
  $("view-grid").onclick = () => applyView("grid");
  $("sort").value = sortMode;
  $("sort").onchange = (e) => {
    sortMode = readSort(e.target.value);
    $("sort").value = sortMode;
    localStorage.setItem("shelf.sort5", sortMode);
    listDirty = true;
    if (mode === "titles") renderViewport();
    if (!$("modal-backdrop").classList.contains("hidden")) {
      renderModalList($("modal-search").value.trim());
    }
  };
  $("p-close").onclick = closePanel;
  $("p-open").onclick = () => panelAction(openCurrent);
  $("p-visit").onclick = () => panelBook && invoke("reveal", { path: panelBook.path });
  $("p-take").onclick = () => panelAction(() => shiftCover(1));
  $("p-regen").onclick = () => panelAction(() => shiftCover(0));
  $("p-reindex").onclick = () => panelAction(reindexCurrent);
  $("p-gen").onclick = () => panelAction(generatePanelCover);
  $("p-shelf-add").onclick = openShelfPicker;
  $("ctx-add").onclick = () => currentShelf && openBookPicker(currentShelf);
  $("ctx-rename").onclick = renameCurrentShelf;
  $("ctx-delete").onclick = deleteCurrentShelf;

  $("search").oninput = (e) => {
    query = e.target.value.trim();
    // search is always whole-library: jump to the All PDFs context
    if (query && ctx !== "all" && mode === "titles") setCtx("all", true);
    if (mode === "titles") {
      listDirty = true;
      dataVersion++;
      renderViewport();
    } else {
      scheduleContentSearch();
    }
  };
  $("viewport").addEventListener("scroll", onScroll, { passive: true });
  window.addEventListener("resize", () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => {
      winKey = "";
      renderViewport();
    }, 120);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      if (!$("modal-backdrop").classList.contains("hidden")) closeModal();
      else closePanel();
    }
  });

  // modal wiring
  $("modal-close").onclick = closeModal;
  $("modal-cancel").onclick = closeModal;
  $("modal-backdrop").onclick = (e) => {
    if (e.target === $("modal-backdrop")) closeModal();
  };
  $("modal-search").oninput = (e) => renderModalList(e.target.value.trim());
  $("modal-add").onclick = commitBookPicker;

  await Promise.all([
    listen("scan://progress", onScanProgress),
    listen("scan://walkdone", onWalkDone),
    listen("scan://batch", onScanBatch),
    listen("scan://done", onScanDone),
    listen("scan://error", onScanError),
    listen("covers://one", onCoverOne),
  ]);

  wireDragDrop();
  applyView(view);

  // 1) instant: render whatever the cache already knows
  await bootFromCache();
  // 2) background rescan on every launch — index every PDF, no button needed
  runScan(true);
}

async function bootFromCache() {
  setBooks(await invoke("list_books"));
  bookIdx = new Map(books.map((b) => [b.path, b]));
  listDirty = true;
  recentDirty = true;
  dataVersion++;
  await refreshRoots();
  await refreshShelves();
  renderNav();
  updateFoot();
  if (ctx === "recent") await loadRecent();
  else if (mode === "titles") renderViewport();
  else renderHits();
}

function setCtx(next, keepQuery) {
  if (!keepQuery) {
    query = "";
    $("search").value = "";
  }
  ctx = next;
  if (next !== "shelf") currentShelf = null;
  winKey = "";
  listDirty = true;
  dataVersion++;
  if (next === "recent") loadRecent();
  if (next === "shelf" && currentShelf) loadShelfBooks(currentShelf.id);
  renderNav();
  if (mode === "titles") renderViewport();
}

function renderNav() {
  const eff = query ? "all" : ctx;
  $("nav-recent").classList.toggle("active", eff === "recent");
  $("nav-all").classList.toggle("active", eff === "all");
  // The context bar is always rendered with the current place's name, so
  // switching places never pushes the list down; shelf actions are the only
  // part that toggles, and they sit on the right.
  const shelf = ctx === "shelf" && currentShelf ? currentShelf : null;
  $("ctx-title").textContent = shelf
    ? shelf.name
    : ctx === "recent"
      ? "Recently opened"
      : "All PDFs";
  $("ctx-actions").classList.toggle("hidden", !shelf);
}

// ---------------------------------------------------------------- recent --
async function loadRecent() {
  recentBooks = await invoke("recent_books", { limit: RECENT_LIMIT });
  recentDirty = false;
  listDirty = true;
  dataVersion++;
  if (ctx === "recent" && mode === "titles") renderViewport();
}

// --------------------------------------------------------------- shelves --
async function refreshShelves() {
  shelves = await invoke("list_shelves");
  const ul = $("shelves");
  ul.innerHTML = "";
  if (!shelves.length) {
    const li = document.createElement("li");
    li.className = "muted";
    li.textContent = "none yet";
    ul.appendChild(li);
  }
  for (const s of shelves) {
    const li = document.createElement("li");
    li.dataset.id = s.id;
    const name = document.createElement("span");
    name.className = "name";
    name.textContent = s.name;
    const n = document.createElement("span");
    n.className = "n";
    n.textContent = s.count.toLocaleString();
    li.appendChild(name);
    li.appendChild(n);
    li.title = `${s.name} — ${s.count} books`;
    if (ctx === "shelf" && currentShelf && currentShelf.id === s.id) {
      li.classList.add("active");
    }
    li.onclick = () => openShelf(s);
    li.ondblclick = () => renameShelfFlow(s);
    ul.appendChild(li);
  }
}

async function openShelf(s) {
  const fresh = shelves.find((x) => x.id === s.id) || s;
  currentShelf = fresh;
  ctx = "shelf";
  query = "";
  $("search").value = "";
  await loadShelfBooks(s.id);
  renderNav();
}

async function loadShelfBooks(id) {
  const bs = await invoke("shelf_books", { id });
  for (const b of bs) bookIdx.set(b.path, b);
  currentShelf._books = bs;
  listDirty = true;
  dataVersion++;
  if (mode === "titles") renderViewport();
}

async function newShelf() {
  const name = await textPrompt("New shelf", "Name your shelf");
  if (!name) return;
  try {
    const shelf = await invoke("create_shelf", { name });
    await refreshShelves();
    await openShelf(shelf);
  } catch (e) {
    showErr(e);
  }
}

async function renameShelfFlow(s) {
  const name = await textPrompt("Rename shelf", "New name", s.name);
  if (!name) return;
  try {
    await invoke("rename_shelf", { id: s.id, name });
    await refreshShelves();
    if (currentShelf && currentShelf.id === s.id) {
      const fresh = shelves.find((x) => x.id === s.id);
      if (fresh) {
        fresh._books = currentShelf._books; // list_shelves rows carry no books
        currentShelf = fresh;
        listDirty = true;
        renderNav();
      }
    }
  } catch (e) {
    showErr(e);
  }
}

async function deleteShelfFlow(s) {
  if (!confirm(`Delete the shelf "${s.name}"? The files themselves are not touched.`)) return;
  try {
    await invoke("delete_shelf", { id: s.id });
    const wasCurrent = currentShelf && currentShelf.id === s.id;
    await refreshShelves();
    if (wasCurrent) {
      currentShelf = null;
      setCtx("all"); // resets the cached list/viewport instead of showing the deleted shelf
    }
    renderNav();
  } catch (e) {
    showErr(e);
  }
}

async function renameCurrentShelf() {
  if (currentShelf) await renameShelfFlow(currentShelf);
}

async function deleteCurrentShelf() {
  if (currentShelf) await deleteShelfFlow(currentShelf);
}

async function importFolderAsShelf() {
  const picked = await window.__TAURI__.dialog.open({
    directory: true,
    multiple: false,
    title: "Import a folder as a shelf",
  });
  if (!picked) return;
  try {
    const [shelf, found] = await invoke("import_folder_as_shelf", { folder: picked });
    await refreshShelves();
    await openShelf(shelf);
    flashStatus(`Imported ${found.toLocaleString()} PDFs into "${shelf.name}"`);
    // newly ingested files may still need extraction
    runScan(false);
  } catch (e) {
    showErr(e);
  }
}

// ------------------------------------------------------------- sidebar -----
async function refreshRoots() {
  const roots = await invoke("get_roots");
  const ul = $("roots");
  ul.innerHTML = "";
  for (const r of roots) {
    const li = document.createElement("li");
    const name = r.replace(/\\/g, "/").split("/").filter(Boolean).pop() || r;
    li.textContent = name;
    li.title = r;
    const x = document.createElement("span");
    x.className = "x";
    x.textContent = "×";
    x.title = "Remove this folder from the library (files are not touched)";
    x.onclick = async (e) => {
      e.stopPropagation();
      await invoke("remove_root", { path: r });
      await refreshRoots();
    };
    li.appendChild(x);
    ul.appendChild(li);
  }
}

let footInfo = null;
async function updateFoot() {
  if (!footInfo) footInfo = await invoke("app_info").catch(() => null);
  if (footInfo) {
    $("app-foot").textContent =
      `v${footInfo.version} · ${footInfo.engines} engines · ${books.length.toLocaleString()} PDFs indexed`;
  }
}

// ---------------------------------------------------------- rendering -----
const LIST_ROW_H = 32;
const TILE_W = 168;
const TILE_GAP = 18;
const TILE_CAP = 42;

/** Replace the library array; the one place `books` is assigned. */
function setBooks(next) {
  books = next;
  booksRev++;
}

/**
 * Sort a copy of `list` by `mode` (see SORTS). Decorated: each book's key and
 * lowercase title are computed once, so the comparator does no string work
 * (the old title comparator lowercased two titles per comparison). Ties break
 * on title then path — a total order, so equal inputs never shuffle.
 */
function sortBooks(list, mode) {
  const def = SORTS[mode] || SORTS[SORT_DEFAULT];
  const n = list.length;
  if (n < 2) return list.slice();
  const deco = new Array(n);
  for (let i = 0; i < n; i++) {
    const b = list[i];
    deco[i] = { b, k: def.key(b), t: (b.title || shortName(b.path)).toLowerCase(), p: b.path };
  }
  const s = def.desc ? -1 : 1;
  deco.sort((x, y) => {
    if (x.k !== y.k) return x.k < y.k ? -s : s;
    if (x.t !== y.t) return x.t < y.t ? -1 : 1;
    return x.p < y.p ? -1 : x.p > y.p ? 1 : 0;
  });
  const out = new Array(n);
  for (let i = 0; i < n; i++) out[i] = deco[i].b;
  return out;
}

// Whole-library list in the active sort, cached across renders and picker
// keystrokes; invalidated only when `books` is replaced or the sort changes.
// Callers treat the result as read-only.
let sortedAll = [];
let sortedRev = -1;
let sortedMode = "";
function sortedLibrary() {
  if (sortedRev !== booksRev || sortedMode !== sortMode) {
    sortedAll = sortBooks(books, sortMode);
    sortedRev = booksRev;
    sortedMode = sortMode;
  }
  return sortedAll;
}

function ensureList() {
  if (!listDirty) return;
  let out;
  if (ctx === "recent") {
    out = sortBooks(recentBooks, sortMode);
  } else if (ctx === "shelf" && currentShelf) {
    out = sortBooks(currentShelf._books || [], sortMode);
  } else {
    // searching always searches the whole library, in the active sort order
    out = sortedLibrary();
    if (query) {
      const q = query.toLowerCase();
      out = out.filter(
        (b) =>
          b.title.toLowerCase().includes(q) ||
          b.author.toLowerCase().includes(q) ||
          b.path.toLowerCase().includes(q),
      );
    }
  }
  visibleList = out;
  listDirty = false;
}

function perRow() {
  if (effView() === "list") return 1;
  const w = ($("viewport").clientWidth || 800) - 48 + TILE_GAP;
  return Math.max(1, Math.floor(w / (TILE_W + TILE_GAP)));
}

function rowHeight() {
  if (effView() === "list") return LIST_ROW_H;
  return Math.round(TILE_W * 1.5) + TILE_CAP + TILE_GAP;
}

let rafPending = false;
function onScroll() {
  if (rafPending) return;
  rafPending = true;
  requestAnimationFrame(() => {
    rafPending = false;
    renderViewport();
  });
}

let resizeTimer = null;

function renderViewport() {
  if (mode !== "titles") return;
  const vp = $("viewport");
  const inner = $("vinner");
  ensureList();

  if (books.length === 0 && ctx === "all") {
    if (busy) renderSkeleton();
    else renderEmpty();
    return;
  }
  if (visibleList.length === 0) {
    renderEmpty();
    return;
  }
  $("empty").classList.add("hidden");
  vp.classList.remove("hidden");

  const total = visibleList.length;
  const per = perRow();
  const rh = rowHeight();
  const rows = Math.ceil(total / per);
  const vh = vp.clientHeight || 600;
  const overscan = effView() === "list" ? 8 : 3;
  const start = Math.max(0, Math.floor(vp.scrollTop / rh) - overscan);
  const end = Math.min(rows, start + Math.ceil(vh / rh) + overscan * 2);

  const key = `${effView()}|${ctx}|${currentShelf ? currentShelf.id : ""}|${start}|${end}|${total}|${dataVersion}|${query}|${sortMode}`;
  if (key === winKey) return;
  winKey = key;

  const frag = document.createDocumentFragment();
  const top = document.createElement("div");
  top.style.height = `${start * rh}px`;
  frag.appendChild(top);
  sliceEl.clear();
  for (let r = start; r < end; r++) {
    if (effView() === "list") {
      const row = buildRow(visibleList[r]);
      sliceEl.set(visibleList[r].path, row);
      frag.appendChild(row);
    } else {
      const gridRow = document.createElement("div");
      gridRow.className = "grid-row";
      for (let c = 0; c < per; c++) {
        const i = r * per + c;
        if (i >= total) break;
        const tile = buildTile(visibleList[i]);
        sliceEl.set(visibleList[i].path, tile);
        gridRow.appendChild(tile);
      }
      frag.appendChild(gridRow);
    }
  }
  const bottom = document.createElement("div");
  bottom.style.height = `${(rows - end) * rh}px`;
  frag.appendChild(bottom);
  inner.innerHTML = "";
  inner.appendChild(frag);
  pruneCoverQueue();
  markSelected(panelBook ? panelBook.path : null);
  $("count").textContent = countLabel(total);
}

// Labels are kept short: #count is a fixed-width box so changing digits never
// resize the search box beside it. The shelf's name is in the context bar.
function countLabel(total) {
  const libN = books.length.toLocaleString();
  if (ctx === "recent") return `${total} of ${libN} PDFs`;
  if (ctx === "shelf" && currentShelf) return `${total.toLocaleString()} PDFs`;
  return `${total.toLocaleString()} / ${libN} PDFs`;
}

function renderEmpty() {
  $("viewport").classList.add("hidden");
  $("hits").classList.add("hidden");
  const empty = $("empty");
  empty.classList.remove("hidden");
  const choose = $("btn-choose-folders");
  const add = $("btn-add-folder-2");
  choose.classList.add("hidden");
  add.classList.add("hidden");
  if (ctx === "recent") {
    $("empty-title").textContent = "Nothing opened yet";
    $("empty-text").textContent =
      "Shelf is indexing every PDF on this computer — search to find any of " +
      "them instantly. Open a PDF and it will appear here with its cover.";
  } else if (ctx === "shelf" && currentShelf) {
    $("empty-title").textContent = `"${currentShelf.name}" is empty`;
    $("empty-text").textContent =
      "Drop PDFs anywhere in the window to add them to this shelf, or use " +
      '"+ Add books" to search every indexed PDF.';
  } else if (busy && books.length === 0) {
    $("empty-title").textContent = "Scanning your computer…";
    $("empty-text").textContent =
      "Shelf is walking your drives for PDFs. Found files become searchable " +
      "immediately and fill in as they are indexed.";
    choose.classList.remove("hidden");
    add.classList.remove("hidden");
  } else if (query) {
    $("empty-title").textContent = "No matches";
    $("empty-text").textContent = "Nothing matches the current search.";
  } else {
    $("empty-title").textContent = "No PDFs found yet";
    $("empty-text").textContent =
      "Add a folder of PDFs, and Shelf will index every document — each gets " +
      "its own procedurally generated cover, no two alike.";
    choose.classList.remove("hidden");
    add.classList.remove("hidden");
  }
  $("count").textContent = "";
  winKey = "";
}

function renderSkeleton() {
  $("empty").classList.add("hidden");
  $("hits").classList.add("hidden");
  const vp = $("viewport");
  vp.classList.remove("hidden");
  const inner = $("vinner");
  inner.innerHTML = "";
  const frag = document.createDocumentFragment();
  for (let i = 0; i < 18; i++) {
    const d = document.createElement("div");
    d.className = "row skel-row";
    frag.appendChild(d);
  }
  inner.appendChild(frag);
  $("count").textContent = "";
  winKey = "";
}

function buildRow(b) {
  const row = document.createElement("div");
  row.className = "row" + (b.indexed ? "" : " unindexed");
  row.dataset.path = b.path;
  row.title = `${b.title}\n${b.path}\ndouble-click to open`;
  const tick = document.createElement("span");
  tick.className = "tick" + (b.indexed ? " done" : "");
  row.appendChild(tick);
  cell(row, "t-title", b.title || shortName(b.path));
  cell(row, "t-author", b.author || "");
  cell(row, "t-year", b.year ? String(b.year) : "");
  cell(row, "t-pages", b.pages ? `${b.pages}` : "");
  cell(row, "t-size", b.size ? fmtSize(b.size) : "");
  cell(row, "t-mod", b.mtime ? fmtDate(b.mtime * 1000) : "");
  row.onclick = () => openPanel(b);
  row.ondblclick = () => openBook(b);
  if (ctx === "shelf" && currentShelf) {
    const x = document.createElement("span");
    x.className = "row-x";
    x.textContent = "✕";
    x.title = "Remove from this shelf";
    x.onclick = (e) => {
      e.stopPropagation();
      removeFromShelf(b);
    };
    row.appendChild(x);
  }
  return row;
}

function cell(parent, cls, text) {
  const s = document.createElement("span");
  s.className = cls;
  if (text) s.textContent = text;
  parent.appendChild(s);
  return s;
}

function coverUrl(b) {
  return convertFileSrc(b.coverPath, "shelf") + "?v=" + b.coverVariant;
}

function buildTile(b) {
  const tile = document.createElement("div");
  tile.className = "tile";
  tile.dataset.path = b.path;
  tile.title = `${b.title}\n${b.path}\ndouble-click to open`;
  const art = document.createElement("div");
  art.className = "tile-art";
  if (b.coverPath) {
    art.appendChild(coverImg(b));
  } else {
    const ph = document.createElement("div");
    ph.className = "tile-ph";
    ph.textContent = b.title || shortName(b.path);
    art.appendChild(ph);
    tileObserver.observe(tile); // lazy: generate only when visible
  }
  const cap = document.createElement("div");
  cap.className = "tile-cap";
  cap.textContent = b.title || shortName(b.path);
  tile.appendChild(art);
  tile.appendChild(cap);
  tile.onclick = () => openPanel(b);
  tile.ondblclick = () => openBook(b);
  if (ctx === "shelf" && currentShelf) {
    const x = document.createElement("span");
    x.className = "tile-x";
    x.textContent = "✕";
    x.title = "Remove from this shelf";
    x.onclick = (e) => {
      e.stopPropagation();
      removeFromShelf(b);
    };
    tile.appendChild(x);
  }
  return tile;
}

function coverImg(b) {
  const img = document.createElement("img");
  img.loading = "lazy";
  img.src = coverUrl(b);
  img.alt = b.title;
  return img;
}

function updateTile(path) {
  const b = bookIdx.get(path);
  const tile = sliceEl.get(path);
  if (!b || !b.coverPath || !tile) return;
  const art = tile.querySelector(".tile-art");
  if (!art || art.querySelector("img")) return;
  art.innerHTML = "";
  art.appendChild(coverImg(b));
}

// -------------------------------------------------- lazy covers (grid) ----
const tileObserver = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (e.isIntersecting) {
        tileObserver.unobserve(e.target);
        requestCover(e.target.dataset.path);
      }
    }
  },
  { root: $("viewport"), rootMargin: "300px 0px" },
);

function requestCover(path) {
  if (!path || coverPending.has(path) || coverFailed.has(path)) return;
  const b = bookIdx.get(path);
  if (!b || b.coverPath) return;
  coverPending.add(path);
  coverQueue.push(path);
  pumpCovers();
}

function pumpCovers() {
  while (coverInflight.size < COVER_CAP && coverQueue.length > 0) {
    const path = coverQueue.shift();
    if (!coverPending.has(path) || coverInflight.has(path)) continue;
    coverInflight.add(path);
    invoke("generate_cover", { path, variant: 0, force: false })
      .then((b) => {
        if (b && b.coverPath) {
          mergeBooks([b]);
          updateTile(path);
        } else {
          coverFailed.add(path);
        }
      })
      .catch(() => coverFailed.add(path))
      .finally(() => {
        coverInflight.delete(path);
        coverPending.delete(path);
        pumpCovers();
      });
  }
}

// Covers only matter for tiles that are (about to be) on screen; anything
// queued for tiles we have scrolled past is dropped.
function pruneCoverQueue() {
  if (effView() !== "grid") {
    coverQueue.length = 0;
    coverPending.clear();
    return;
  }
  const visible = new Set(sliceEl.keys());
  for (let i = coverQueue.length - 1; i >= 0; i--) {
    if (!visible.has(coverQueue[i])) {
      coverPending.delete(coverQueue[i]);
      coverQueue.splice(i, 1);
    }
  }
}

// -------------------------------------------------------------- merging ----
function mergeBooks(incoming) {
  let structural = false;
  let coverish = false;
  for (const b of incoming) {
    if (!b || !b.path) continue;
    const old = bookIdx.get(b.path);
    if (!old) structural = true;
    else {
      if (old.title !== b.title) structural = true;
      if (old.coverPath !== b.coverPath || old.seed !== b.seed) coverish = true;
    }
    bookIdx.set(b.path, b);
  }
  if (structural) {
    // No sort here: every render path sorts through sortBooks/sortedLibrary,
    // so a scan batch only pays O(n) to rebuild the array.
    setBooks([...bookIdx.values()]);
    listDirty = true;
    dataVersion++;
    updateFoot();
  } else if (coverish) {
    setBooks(books.map((b) => bookIdx.get(b.path) || b));
  }
}

// ------------------------------------------------------------- content -----
function setMode(m) {
  mode = m;
  $("mode-titles").classList.toggle("active", m === "titles");
  $("mode-inside").classList.toggle("active", m === "inside");
  if (m === "inside") {
    scheduleContentSearch();
  } else {
    $("hits").classList.add("hidden");
    renderViewport();
  }
}

let contentSearchTimer = null;
function scheduleContentSearch() {
  clearTimeout(contentSearchTimer);
  contentSearchTimer = setTimeout(async () => {
    if (mode !== "inside") return;
    if (!query) {
      contentHits = [];
      renderHits();
      return;
    }
    contentHits = await invoke("search_content", { query });
    renderHits();
  }, 250);
}

function renderHits() {
  if (mode !== "inside") return;
  $("viewport").classList.add("hidden");
  $("empty").classList.add("hidden");
  const hits = $("hits");
  hits.classList.remove("hidden");
  $("count").textContent = query ? `${contentHits.length} matches` : "type to search";
  hits.innerHTML = "";
  if (!query) {
    const p = document.createElement("p");
    p.className = "hits-hint";
    p.textContent =
      "Full-text search across every indexed document. Type any word or phrase.";
    hits.appendChild(p);
    return;
  }
  for (const h of contentHits) {
    const el = document.createElement("div");
    el.className = "hit";
    const file = shortName(h.path);
    el.innerHTML = `<h4></h4><div class="where"></div><div class="snip"></div>`;
    el.querySelector("h4").textContent = h.title || file;
    el.querySelector(".where").textContent = file;
    el.querySelector(".snip").textContent = h.snippet;
    el.onclick = () => {
      const b = bookIdx.get(h.path);
      if (b) openPanel(b);
    };
    hits.appendChild(el);
  }
}

// -------------------------------------------------------------- actions ----
async function addFolder() {
  const picked = await window.__TAURI__.dialog.open({
    directory: true,
    multiple: false,
    title: "Choose a folder of PDFs",
  });
  if (!picked) return;
  await invoke("add_root", { path: picked });
  await refreshRoots();
  await runScan(false);
}

/// "Choose folders instead": replace the auto-configured whole-computer
/// roots with exactly one folder.
async function chooseFolders() {
  const picked = await window.__TAURI__.dialog.open({
    directory: true,
    multiple: false,
    title: "Index only this folder",
  });
  if (!picked) return;
  await invoke("replace_roots", { path: picked });
  await refreshRoots();
  await runScan(false);
}

async function runScan(auto) {
  if (busy) return;
  setBusy(true, auto ? "Scanning your computer…" : "Rescanning…");
  await invoke("scan_library").catch(showErr);
}

function setBusy(b, label) {
  busy = b;
  $("btn-cancel").classList.toggle("hidden", !b);
  $("btn-scan").disabled = b;
  if (b) {
    $("status").classList.remove("hidden");
    $("status-text").textContent = label;
    $("status-bar").style.width = "2%";
    if (books.length === 0 && ctx === "all" && mode === "titles") renderViewport();
  } else {
    $("status-bar").style.width = "100%";
    setTimeout(() => {
      if (!busy) $("status").classList.add("hidden");
    }, 600);
  }
}

let flashTimer = null;
function flashStatus(msg) {
  $("status").classList.remove("hidden");
  $("status-text").textContent = msg;
  $("status-bar").style.width = "100%";
  clearTimeout(flashTimer);
  flashTimer = setTimeout(() => {
    if (!busy) $("status").classList.add("hidden");
  }, 4000);
}

function showErr(e) {
  console.error(e);
  flashStatus("⚠ " + e);
  setBusy(false);
}

// ------------------------------------------------------------- scan events -
function onScanProgress(e) {
  const p = e.payload;
  if (p.phase === "walk") {
    $("status-text").textContent =
      `Scanning · ${(p.filesSeen || 0).toLocaleString()} files seen · ` +
      `${p.done.toLocaleString()} PDFs found`;
    $("status-bar").style.width = "2%";
  } else {
    $("status-text").textContent =
      `Indexing ${Math.min(p.done, p.total).toLocaleString()} / ` +
      `${p.total.toLocaleString()} — ${p.current}`;
    if (p.total > 0) {
      $("status-bar").style.width = `${(p.done / p.total) * 100}%`;
    }
  }
}

async function onWalkDone(e) {
  // metadata pass finished: every found PDF is in the database — they are
  // all searchable now; rows fill in via scan://batch
  setBooks(await invoke("list_books"));
  bookIdx = new Map(books.map((b) => [b.path, b]));
  listDirty = true;
  dataVersion++;
  updateFoot();
  if (mode === "titles") renderViewport();
}

function onScanBatch(e) {
  const booksIn = e.payload.books || [];
  mergeBooks(booksIn);
  // if the panel is open on a book that just finished indexing, refresh it
  if (panelBook) {
    const hit = booksIn.find((b) => b.path === panelBook.path);
    if (hit) {
      panelBook = bookIdx.get(hit.path);
      renderPanel();
    }
  }
  if (mode === "titles") renderViewport();
}

async function onScanDone(e) {
  setBusy(false);
  await bootFromCache();
  if (ctx === "recent") await loadRecent();
  if (ctx === "shelf" && currentShelf) await loadShelfBooks(currentShelf.id);
  const s = e.payload;
  flashStatus(
    `Scan finished — ${s.found.toLocaleString()} PDFs found · ` +
    `${s.indexed.toLocaleString()} indexed` +
    (s.failed ? ` · ${s.failed.toLocaleString()} unreadable` : ""),
  );
}

function onScanError(e) {
  setBusy(false);
  showErr(e.payload);
}

function onCoverOne(e) {
  const { path, book } = e.payload || {};
  if (!path || !book) return;
  mergeBooks([book]);
  updateTile(path);
  if (panelBook && panelBook.path === path) {
    panelBook = bookIdx.get(path);
    renderPanel();
  }
}

// ----------------------------------------------------------- drag & drop --
// OS file drops: in a shelf view they join that shelf; anywhere else they
// are ingested into the library (searchable after the next scan pass).
function wireDragDrop() {
  let webview = null;
  try {
    webview = window.__TAURI__.webview.getCurrentWebview();
  } catch {
    webview = null;
  }
  if (!webview) return;
  webview.onDragDropEvent((event) => {
    const p = event.payload;
    if (p.type === "enter" || p.type === "over") {
      const pdfs = (p.paths || []).some((x) => x.toLowerCase().endsWith(".pdf"));
      if (pdfs) showDropHint();
    } else if (p.type === "exit") {
      hideDropHint();
    } else if (p.type === "drop") {
      hideDropHint();
      const pdfs = (p.paths || []).filter((x) => x.toLowerCase().endsWith(".pdf"));
      if (!pdfs.length) return;
      handleDrop(pdfs);
    }
  });
}

function showDropHint() {
  const hint = $("drop-hint");
  $("drop-target-label").textContent =
    ctx === "shelf" && currentShelf ? ` into "${currentShelf.name}"` : " into your library";
  hint.classList.remove("hidden");
}

function hideDropHint() {
  $("drop-hint").classList.add("hidden");
}

async function handleDrop(pdfs) {
  try {
    if (ctx === "shelf" && currentShelf) {
      const added = await invoke("add_to_shelf", { id: currentShelf.id, paths: pdfs });
      await refreshShelves();
      await loadShelfBooks(currentShelf.id);
      flashStatus(`Added ${added} PDFs to "${currentShelf.name}"`);
    } else {
      const ingested = await invoke("ingest_paths", { paths: pdfs });
      flashStatus(
        `Ingested ${ingested} PDFs into the library` +
          (ingested ? " — indexing…" : ""),
      );
    }
    if (busy) return; // a scan is already running; it will pick these up
    runScan(false);
  } catch (e) {
    showErr(e);
  }
}

async function removeFromShelf(b) {
  if (!currentShelf) return;
  try {
    await invoke("remove_from_shelf", { id: currentShelf.id, path: b.path });
    await refreshShelves();
    await loadShelfBooks(currentShelf.id);
  } catch (e) {
    showErr(e);
  }
}

// ------------------------------------------------------------------ modal --
// One modal, two modes:
//   "books" — search every indexed PDF, multi-select, add to a shelf
//   "shelf" — pick one shelf for the panel's "To shelf…" button
let modalMode = "books";
let modalShelf = null;    // target shelf (books mode)
let modalShelfAdd = null;  // picked shelf (shelf mode)
const modalSelected = new Set();

function openBookPicker(shelf) {
  modalMode = "books";
  modalShelf = shelf;
  modalShelfAdd = null;
  modalSelected.clear();
  $("modal").classList.remove("compact");
  $("modal-title").textContent = `Add books to "${shelf.name}"`;
  $("modal-search").classList.remove("hidden");
  $("modal-search").value = "";
  $("modal-count").textContent = "0 selected";
  $("modal-add").disabled = true;
  renderModalList("");
  $("modal-backdrop").classList.remove("hidden");
  $("modal-search").focus();
}

function openShelfPicker() {
  if (!panelBook) return;
  modalMode = "shelf";
  modalSelected.clear();
  $("modal").classList.add("compact");
  $("modal-title").textContent = `Add "${panelBook.title || shortName(panelBook.path)}" to a shelf`;
  $("modal-search").classList.add("hidden");
  $("modal-count").textContent = "pick a shelf";
  $("modal-add").classList.add("hidden");
  renderModalList("");
  $("modal-backdrop").classList.remove("hidden");
}

function closeModal() {
  $("modal-backdrop").classList.add("hidden");
  $("modal-add").classList.remove("hidden");
}

function renderModalList(q) {
  const list = $("modal-list");
  list.innerHTML = "";
  if (modalMode === "shelf") {
    for (const s of shelves) {
      const row = document.createElement("div");
      row.className = "mrow";
      row.innerHTML = `<span></span><span class="n"></span>`;
      row.firstChild.textContent = s.name;
      row.querySelector(".n").textContent = `${s.count}`;
      row.onclick = () => {
        modalShelfAdd = s;
        commitShelfPick();
      };
      list.appendChild(row);
    }
    if (!shelves.length) {
      const p = document.createElement("p");
      p.className = "mhint";
      p.textContent = "No shelves yet — create one in the sidebar first.";
      list.appendChild(p);
    }
    return;
  }
  // Filter the pre-sorted library: results arrive in the active sort order
  // without a per-keystroke sort.
  const ql = q.toLowerCase();
  const matches =
    ql.length > 0
      ? sortedLibrary().filter(
          (b) =>
            b.title.toLowerCase().includes(ql) ||
            b.author.toLowerCase().includes(ql) ||
            b.path.toLowerCase().includes(ql),
        )
      : [];
  const hint = document.createElement("p");
  hint.className = "mhint";
  hint.textContent = ql
    ? `${matches.length.toLocaleString()} matches in the index`
    : "Search every indexed PDF — type a title, author or filename.";
  list.appendChild(hint);
  const shown = matches.slice(0, 200);
  for (const b of shown) {
    const row = document.createElement("div");
    row.className = "mrow" + (modalSelected.has(b.path) ? " checked" : "");
    row.dataset.path = b.path;
    const box = document.createElement("span");
    box.className = "mcheck";
    const label = document.createElement("span");
    label.className = "mlabel";
    label.textContent = b.title || shortName(b.path);
    const sub = document.createElement("span");
    sub.className = "msub";
    sub.textContent = [b.author, b.year].filter(Boolean).join(" · ") || shortName(b.path);
    row.appendChild(box);
    row.appendChild(label);
    row.appendChild(sub);
    row.onclick = () => {
      if (modalSelected.has(b.path)) {
        modalSelected.delete(b.path);
        row.classList.remove("checked");
      } else {
        modalSelected.add(b.path);
        row.classList.add("checked");
      }
      $("modal-count").textContent = `${modalSelected.size} selected`;
      $("modal-add").disabled = modalSelected.size === 0;
    };
    list.appendChild(row);
  }
}

async function commitBookPicker() {
  if (!modalShelf || modalSelected.size === 0) return;
  const paths = [...modalSelected];
  try {
    const added = await invoke("add_to_shelf", { id: modalShelf.id, paths });
    closeModal();
    await refreshShelves();
    if (currentShelf && currentShelf.id === modalShelf.id) {
      await loadShelfBooks(modalShelf.id);
    }
    flashStatus(`Added ${added} PDFs to "${modalShelf.name}"`);
  } catch (e) {
    showErr(e);
  }
}

async function commitShelfPick() {
  if (!modalShelfAdd || !panelBook) return;
  try {
    await invoke("add_to_shelf", {
      id: modalShelfAdd.id,
      paths: [panelBook.path],
    });
    closeModal();
    await refreshShelves();
    renderPanel();
    flashStatus(`Added to "${modalShelfAdd.name}"`);
  } catch (e) {
    showErr(e);
  }
}

// ------------------------------------------------------------ side panel --
function openPanel(b) {
  panelBook = b;
  $("panel").classList.add("open");
  renderPanel();
  markSelected(b.path);
}

function closePanel() {
  panelBook = null;
  $("panel").classList.remove("open");
  markSelected(null);
}

function markSelected(path) {
  document
    .querySelectorAll(".row.sel, .tile.sel")
    .forEach((n) => n.classList.remove("sel"));
  if (!path) return;
  const el = sliceEl.get(path);
  if (el) el.classList.add("sel");
}

function renderPanel() {
  const b = panelBook;
  if (!b) return;
  $("p-title").textContent = b.title || shortName(b.path);
  $("p-author").textContent = [b.author, b.year].filter(Boolean).join(" · ");
  const cover = $("p-cover");
  const gen = $("p-gen");
  if (b.coverPath) {
    const sig = `${b.coverPath}|${b.coverVariant}`;
    if (cover.dataset.sig !== sig) {
      cover.dataset.sig = sig;
      cover.src = coverUrl(b) + "&t=" + Date.now();
    }
    cover.classList.remove("hidden");
    gen.classList.add("hidden");
  } else {
    cover.classList.add("hidden");
    cover.removeAttribute("src");
    gen.classList.remove("hidden");
  }
  const dl = $("p-meta");
  dl.innerHTML = "";
  const rows = [
    ["File", shortName(b.path)],
    ["Path", b.path],
    ["Size", b.size ? fmtSize(b.size) : "—"],
    ["Pages", b.pages ? String(b.pages) : "—"],
    ["Modified", b.mtime ? fmtDate(b.mtime * 1000) : "—"],
    ["Last opened", relTime(b.lastOpened)],
    ["Indexed", b.indexed ? "yes" : "pending"],
    ["Design", b.engine ? b.engine.replace(/_/g, " ") : "not generated yet"],
    ["Palette", b.palette || "—"],
    ["Seed", b.seed || "—"],
    ["Take", `#${(b.coverVariant ?? 0) + 1}`],
  ];
  for (const [k, v] of rows) {
    const dt = document.createElement("dt");
    dt.textContent = k;
    const dd = document.createElement("dd");
    dd.textContent = v;
    dl.appendChild(dt);
    dl.appendChild(dd);
  }
  // shelves (async — one cheap query)
  invoke("book_shelves", { path: b.path }).then((names) => {
    if (panelBook !== b) return;
    const dt = document.createElement("dt");
    dt.textContent = "Shelves";
    const dd = document.createElement("dd");
    dd.textContent = names.length ? names.join(", ") : "none";
    dl.appendChild(dt);
    dl.appendChild(dd);
  });
}

async function panelAction(fn) {
  if (!panelBook) return;
  const btns = document.querySelectorAll("#panel .btn");
  btns.forEach((x) => (x.disabled = true));
  try {
    await fn();
  } catch (e) {
    showErr(e);
  }
  btns.forEach((x) => (x.disabled = false));
}

async function openCurrent() {
  if (!panelBook) return;
  await invoke("open_path", { path: panelBook.path });
  markOpened(panelBook);
  if (ctx === "recent") await loadRecent();
  else if (mode === "titles") renderViewport();
  renderPanel();
}

async function openBook(b) {
  await invoke("open_path", { path: b.path }).catch(showErr);
  markOpened(b);
  if (ctx === "recent") await loadRecent();
  else if (mode === "titles") renderViewport();
  if (panelBook && panelBook.path === b.path) renderPanel();
}

/** Record last-opened on the in-memory book and invalidate the cached sort. */
function markOpened(b) {
  b.lastOpened = Math.floor(Date.now() / 1000);
  booksRev++;   // same array, changed elements: sortedLibrary() must re-sort
  dataVersion++; // the row order changed: renderViewport() must not reuse the window
  listDirty = true;
}

async function shiftCover(delta) {
  if (!panelBook) return;
  const variant =
    delta > 0 ? (panelBook.coverVariant ?? 0) + 1 : panelBook.coverVariant ?? 0;
  const updated = await invoke("generate_cover", {
    path: panelBook.path,
    variant,
    force: true,
  });
  mergeBooks([updated]);
  updateTile(updated.path);
  panelBook = bookIdx.get(updated.path);
  renderPanel();
}

async function generatePanelCover() {
  if (!panelBook) return;
  const updated = await invoke("generate_cover", {
    path: panelBook.path,
    variant: 0,
    force: false,
  });
  mergeBooks([updated]);
  updateTile(updated.path);
  panelBook = bookIdx.get(updated.path);
  renderPanel();
}

async function reindexCurrent() {
  if (!panelBook) return;
  const updated = await invoke("reindex_one", { path: panelBook.path });
  mergeBooks([updated]);
  if (mode === "titles") renderViewport();
  panelBook = bookIdx.get(updated.path);
  renderPanel();
}

// ---------------------------------------------------------------- utils ----
function shortName(path) {
  return path.replace(/\\/g, "/").split("/").pop() || path;
}

function fmtSize(n) {
  if (n >= 1e9) return (n / 1e9).toFixed(1) + " GB";
  if (n >= 1e6) return (n / 1e6).toFixed(1) + " MB";
  if (n >= 1e3) return (n / 1e3).toFixed(0) + " KB";
  return n + " B";
}

function fmtDate(ms) {
  return new Date(ms).toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

function relTime(ts) {
  if (!ts) return "never";
  const s = Math.floor(Date.now() / 1000) - ts;
  if (s < 0) return "just now";
  if (s < 60) return "just now";
  if (s < 3600) return `${Math.floor(s / 60)} min ago`;
  if (s < 86400) return `${Math.floor(s / 3600)} h ago`;
  if (s < 86400 * 30) return `${Math.floor(s / 86400)} d ago`;
  return fmtDate(ts * 1000);
}

function applyView(v) {
  view = v;
  localStorage.setItem("shelf.view5", v);
  $("view-list").classList.toggle("active", v === "list");
  $("view-grid").classList.toggle("active", v === "grid");
  winKey = "";
  if (mode === "titles") renderViewport();
}

// tiny text prompt (avoids native prompt(); keep it simple)
function textPrompt(title, label, value) {
  return new Promise((resolve) => {
    const backdrop = document.createElement("div");
    backdrop.id = "modal-backdrop";
    const modal = document.createElement("div");
    modal.id = "modal";
    modal.className = "prompt";
    modal.innerHTML = `
      <header class="modal-head"><h3></h3></header>
      <div class="prompt-body"><label></label><input type="text" /></div>
      <footer class="modal-foot">
        <button class="btn subtle cancel">Cancel</button>
        <button class="btn ok">OK</button>
      </footer>`;
    modal.querySelector("h3").textContent = title;
    modal.querySelector("label").textContent = label;
    const input = modal.querySelector("input");
    input.value = value || "";
    backdrop.appendChild(modal);
    document.body.appendChild(backdrop);
    const close = (val) => {
      backdrop.remove();
      resolve(val);
    };
    modal.querySelector(".cancel").onclick = () => close(null);
    modal.querySelector(".ok").onclick = () => close(input.value.trim() || null);
    backdrop.onclick = (e) => {
      if (e.target === backdrop) close(null);
    };
    input.onkeydown = (e) => {
      if (e.key === "Enter") close(input.value.trim() || null);
      if (e.key === "Escape") close(null);
    };
    setTimeout(() => {
      input.focus();
      input.select();
    }, 30);
  });
}

init();
