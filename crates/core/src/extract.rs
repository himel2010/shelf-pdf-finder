//! Text extraction + metadata sniffing for PDFs. pdf-extract does the text
//! (pure Rust, no external tools); lopdf reads the Info dictionary and page
//! count. Both are wrapped in catch_unwind: a malformed PDF must never take
//! the whole scan down — the book just ends up unindexed.

use std::panic::{catch_unwind, AssertUnwindSafe};

pub struct Extracted {
    pub text: String,
    pub meta_title: Option<String>,
    pub meta_author: Option<String>,
    pub pages: Option<i32>,
}

/// Extract up to `max_pages` pages of text, capped to `max_chars` characters.
pub fn extract(path: &str, max_pages: usize, max_chars: usize) -> Option<Extracted> {
    let pages: Vec<String> = catch_unwind(AssertUnwindSafe(|| {
        pdf_extract::extract_text_by_pages(path).ok()
    }))
    .ok()
    .flatten()?;

    let mut text = String::new();
    for p in pages.iter().take(max_pages) {
        text.push_str(p);
        text.push('\n');
        if text.len() > max_chars {
            break;
        }
    }
    if text.len() > max_chars {
        text.truncate(max_chars);
    }
    // normalise whitespace runs to single spaces (helps keyword density)
    let mut norm = String::with_capacity(text.len());
    let mut last_ws = false;
    for c in text.chars() {
        if c.is_whitespace() {
            if !last_ws {
                norm.push(' ');
            }
            last_ws = true;
        } else {
            norm.push(c);
            last_ws = false;
        }
    }
    if norm.trim().is_empty() {
        return None;
    }
    let (title, author, pages_n) = metadata(path);
    Some(Extracted {
        text: norm,
        meta_title: title,
        meta_author: author,
        pages: pages_n,
    })
}

/// Read Title / Author / page count via lopdf, defensively.
fn metadata(path: &str) -> (Option<String>, Option<String>, Option<i32>) {
    let res = catch_unwind(AssertUnwindSafe(|| -> Option<(Option<String>, Option<String>, Option<i32>)> {
        let doc = lopdf::Document::load(path).ok()?;
        let pages = doc.get_pages().len() as i32;
        let info_ref = doc.trailer.get(b"Info").ok()?;
        let (_, info_obj) = doc.dereference(info_ref).ok()?;
        let dict = info_obj.as_dict().ok()?;
        let title = dict_string(dict, b"Title");
        let author = dict_string(dict, b"Author");
        Some((title, author, Some(pages)))
    }));
    match res {
        Ok(Some((t, a, p))) => (t, a, p),
        _ => (None, None, None),
    }
}

fn dict_string(dict: &lopdf::Dictionary, key: &[u8]) -> Option<String> {
    let obj = dict.get(key).ok()?;
    match obj {
        lopdf::Object::String(bytes, _) => Some(decode_pdf_string(bytes)),
        lopdf::Object::Stream(_) => None,
        _ => None,
    }
}

/// PDF strings may be UTF-16BE (with BOM) or PDFDocEncoding/latin-1.
fn decode_pdf_string(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        let mut s = String::new();
        let mut i = 2;
        while i + 1 < bytes.len() {
            let cp = u16::from_be_bytes([bytes[i], bytes[i + 1]]);
            s.push(char::from_u32(cp as u32).unwrap_or('\u{FFFD}'));
            i += 2;
        }
        s
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}
