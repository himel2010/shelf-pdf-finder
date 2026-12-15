//! Atlas — the empirical verification harness.
//!
//! Renders EVERY species in the registry at one fixed seed, measures the
//! taste metrics + pairwise perceptual distance, and writes:
//!   * out/atlas/<idx>_<name>.png — one art square per species
//!   * out/atlas_report.json — per-species metrics + global diversity stats
//!   * out/atlas_sheet_<n>.jpg — contact sheets (60 per sheet)
//!
//! Run: cargo run --release -p shelf-core --bin atlas

use shelf_core::canvas::pixmap_to_image;
use shelf_core::engines;
use shelf_core::palette;
use shelf_core::pcg::Pcg64;
use shelf_core::taste;
use std::fs;

fn main() {
    let out = "target/atlas";
    fs::create_dir_all(out).expect("atlas dir");
    let reg = engines::registry();
    println!("registry size: {}", reg.len());

    let mut report = String::from("{\n  \"species\": [\n");
    let mut hashes: Vec<u64> = Vec::new();
    let mut ok_count = 0usize;
    let mut imgs: Vec<(String, image::RgbaImage)> = Vec::new();

    for (i, def) in reg.iter().enumerate() {
        // first palette family, deterministic seed
        let pal = palette::palette(def.families[0]).expect("palette");
        let mut rng = Pcg64::new(0x5EED_0000 + i as u64, 0xF00D + i as u64);
        let art = (def.draw)(&mut rng, pal);
        let v = taste::judge(&art, pal);
        let img = pixmap_to_image(&art);

        // perceptual hash: 8x8 grayscale of the composited art
        let ph = phash(&img, pal);
        hashes.push(ph);

        if v.ok {
            ok_count += 1;
        }
        // save individual PNG
        let name = format!("{:03}_{}", i, def.name);
        let _ = img.save(format!("{out}/{name}.png"));

        report.push_str(&format!(
            "    {{\"idx\": {}, \"name\": \"{}\", \"ok\": {}, \"score\": {:.1}, \"coverage\": {:.4}, \"occupancy\": {:.3}}},\n",
            i, def.name, v.ok, v.score, v.metrics.coverage, v.metrics.occupancy
        ));
        imgs.push((name, img));
        if i % 50 == 0 {
            println!("  rendered {}/{}", i, reg.len());
        }
    }

    // pairwise diversity: hamming distance on 64-bit phash
    let n = hashes.len();
    let mut total = 0usize;
    let mut min: usize = 64;
    let mut min_pair = (0usize, 0usize);
    let mut pairs = 0usize;
    let mut identical = 0usize;
    for a in 0..n {
        for b in (a + 1)..n {
            let d = (hashes[a] ^ hashes[b]).count_ones();
            total += d as usize;
            pairs += 1;
            if (d as usize) < min {
                min = d as usize;
                min_pair = (a, b);
            }
            if d == 0 {
                identical += 1;
            }
        }
    }
    let mean_d = total as f64 / pairs as f64;
    report.push_str(&format!(
        "  ],\n  \"gate_pass\": {}/{},\n  \"phash_pairs\": {}, \"phash_mean_hamming\": {:.2}, \"phash_min_hamming\": {} ({} vs {}), \"phash_identical_pairs\": {}\n}}\n",
        ok_count, n, pairs, mean_d, min, reg[min_pair.0].name, reg[min_pair.1].name, identical
    ));
    fs::write(format!("{out}/atlas_report.json"), report).expect("report");

    // contact sheets, 60 per sheet (6x10)
    let tile = 100u32;
    for (sheet, chunk) in imgs.chunks(60).enumerate() {
        let cols = 6u32;
        let rows = (chunk.len() as f64 / cols as f64).ceil() as u32;
        let mut sheet_img = image::RgbaImage::new(cols * tile, rows * tile);
        for (k, (_, im)) in chunk.iter().enumerate() {
            let t = image::imageops::resize(im, tile, tile, image::imageops::FilterType::Triangle);
            let (x, y) = ((k as u32 % cols) * tile, (k as u32 / cols) * tile);
            image::imageops::overlay(&mut sheet_img, &t, x as i64, y as i64);
        }
        let _ = sheet_img.save(format!("{out}/atlas_sheet_{:02}.jpg", sheet));
    }
    println!(
        "gate pass: {}/{}; mean phamming {:.2}; min {} ({} vs {}); identical pairs {}",
        ok_count, n, mean_d, min, reg[min_pair.0].name, reg[min_pair.1].name, identical
    );
    println!("atlas written to {out}");
}

/// 8x8 average-hash of the art composited on its paper.
fn phash(img: &image::RgbaImage, pal: &shelf_core::palette::Palette) -> u64 {
    let (w, h) = img.dimensions();
    let mut cells = [0f64; 64];
    let mut count = [0f64; 64];
    for y in 0..h {
        let cy = (y as f64 / h as f64 * 8.0) as usize;
        for x in 0..w {
            let cx = (x as f64 / w as f64 * 8.0) as usize;
            let p = img.get_pixel(x, y);
            let a = p[3] as f64 / 255.0;
            let r = p[0] as f64 * a + pal.paper.r as f64 * (1.0 - a);
            let g = p[1] as f64 * a + pal.paper.g as f64 * (1.0 - a);
            let b = p[2] as f64 * a + pal.paper.b as f64 * (1.0 - a);
            cells[cy * 8 + cx] += 0.299 * r + 0.587 * g + 0.114 * b;
            count[cy * 8 + cx] += 1.0;
        }
    }
    let mut v = [0f64; 64];
    for i in 0..64 {
        v[i] = cells[i] / count[i].max(1.0);
    }
    let mean = v.iter().sum::<f64>() / 64.0;
    let mut h = 0u64;
    for i in 0..64 {
        if v[i] > mean {
            h |= 1 << i;
        }
    }
    h
}
