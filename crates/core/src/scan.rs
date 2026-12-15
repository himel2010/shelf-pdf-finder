//! PDF discovery — parallel directory walk (jwalk) with a user-editable
//! skip-list of noisy directories, streaming progress and cancellation.
//!
//! (Everything reads the NTFS MFT / USN journal directly — that needs admin
//! rights and raw-volume access, so v1 stays with a parallel walk + the
//! persistent SQLite cache. The cache is what makes every launch after the
//! first feel instant; the walk only reconciles changes.)

use jwalk::WalkDir;

/// Noisy directory names that are never worth walking for PDFs. Matched
/// case-insensitively against each path COMPONENT (whole-name equality, not
/// substring — a folder called "Windows Internals" is *not* skipped).
///
/// This list is user-editable by design: delete a line to scan that tree,
/// add one to skip more. "packages"/"windowsapps" stand in for the whole
/// `AppData\Local\Packages` forest (Store app data — huge, never user PDFs).
pub static SKIP_DIRS: &[&str] = &[
    // Windows system / noise
    "windows",
    "winnt",
    "program files",
    "program files (x86)",
    "programdata",
    "$recycle.bin",
    "system volume information",
    // Windows Store app data (component-wise: see comment above)
    "packages",
    "windowsapps",
    // developer / VCS noise
    "node_modules",
    ".git",
    "__pycache__",
    "site-packages",
];

fn is_skipped_name(name: &std::ffi::OsStr) -> bool {
    let lower = name.to_string_lossy().to_ascii_lowercase();
    SKIP_DIRS.contains(&lower.as_str())
}

/// Recursively collect every *.pdf (and *.PDF) under `root`, sorted by
/// the caller. No progress reporting; see [`scan_pdfs_progress`].
pub fn scan_pdfs(root: &str) -> Vec<String> {
    scan_pdfs_progress(root, &|_, _| true).0
}

/// Walk `root` with live progress and cancellation.
///
/// `progress(files_seen, pdfs_found)` is called roughly every 128 entries so
/// the UI can stream a live counter ("12,381 files seen · 892 PDFs found")
/// without drowning in IPC; returning `false` from the callback cancels the
/// walk early. Returns the paths collected so far plus whether the walk ran
/// to completion (a partial result must NOT be treated as the whole library).
pub fn scan_pdfs_progress(
    root: &str,
    progress: &dyn Fn(usize, usize) -> bool,
) -> (Vec<String>, bool) {
    let mut out: Vec<String> = Vec::new();
    let mut seen: usize = 0;
    let mut tick: usize = 0;

    let walker = WalkDir::new(root)
        .skip_hidden(false)
        .sort(false)
        // prune skip-listed directories BEFORE jwalk descends into them
        // (this is what keeps whole-computer walks out of node_modules etc.)
        .process_read_dir(|_depth, _path, _read_dir_state, children| {
            children.retain(|child| match child {
                Ok(entry) => {
                    if entry.file_type.is_dir() {
                        !is_skipped_name(&entry.file_name)
                    } else {
                        true
                    }
                }
                Err(_) => false,
            });
        });

    for entry in walker {
        seen += 1;
        tick += 1;
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        if entry.file_type().is_file() {
            let name = entry.file_name().to_string_lossy();
            if name.to_ascii_lowercase().ends_with(".pdf") {
                if let Some(p) = entry.path().to_str() {
                    out.push(p.to_string());
                }
            }
        }
        if tick >= 128 {
            tick = 0;
            if !progress(seen, out.len()) {
                // cancelled — partial result, completion = false
                return (out, false);
            }
        }
    }
    (out, true)
}
