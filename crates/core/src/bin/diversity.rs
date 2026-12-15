//! Diversity deep-check: for pairs that collide on the coarse 8x8 average
//! hash, compute the true mean-absolute-difference of 64x64 grayscale
//! renders. Reports the worst pairs. A pair differing by < 2/255 is a real
//! duplicate; > 8/255 is clearly distinct art.
//!
//! Run: cargo run --release -p shelf-core --bin diversity

use shelf_core::canvas::pixmap_to_image;
use shelf_core::engines;
use shelf_core::palette;
use shelf_core::pcg::Pcg64;
use std::fs;

fn gray64(img: &image::RgbaImage, pal: &shelf_core::palette::Palette) -> Vec<f32> {
    // downsample to 64x64 composited grayscale
    let (w, h) = img.dimensions();
    let n = 64usize;
    let mut cells = vec![0f64; n * n];
    let mut cnt = vec![0f64; n * n];
    for y in 0..h {
        let cy = (y as f64 / h as f64 * n as f64) as usize;
        for x in 0..w {
            let cx = (x as f64 / w as f64 * n as f64) as usize;
            let p = img.get_pixel(x, y);
            let a = p[3] as f64 / 255.0;
            let r = p[0] as f64 * a + pal.paper.r as f64 * (1.0 - a);
            let g = p[1] as f64 * a + pal.paper.g as f64 * (1.0 - a);
            let b = p[2] as f64 * a + pal.paper.b as f64 * (1.0 - a);
            cells[cy * n + cx] += 0.299 * r + 0.587 * g + 0.114 * b;
            cnt[cy * n + cx] += 1.0;
        }
    }
    cells.iter().zip(cnt.iter()).map(|(s, c)| (*s / c.max(1.0)) as f32).collect()
}

fn main() {
    let reg = engines::registry();
    println!("registry: {}", reg.len());
    let mut grays: Vec<(String, Vec<f32>)> = Vec::new();
    for (i, def) in reg.iter().enumerate() {
        let pal = palette::palette(def.families[0]).expect("palette");
        let mut rng = Pcg64::new(0x5EED_0000 + i as u64, 0xF00D + i as u64);
        let art = (def.draw)(&mut rng, pal);
        let img = pixmap_to_image(&art);
        grays.push((def.name.to_string(), gray64(&img, pal)));
        if i % 100 == 0 {
            println!("  gray {i}/{}", reg.len());
        }
    }
    // full pairwise on the 64x64 grayscale: mean absolute difference
    let n = grays.len();
    let mut hist = vec![0usize; 26]; // buckets of 2 gray levels
    let mut worst: Vec<(f32, usize, usize)> = Vec::new();
    for a in 0..n {
        for b in (a + 1)..n {
            let mut dsum = 0f32;
            for k in 0..4096 {
                dsum += (grays[a].1[k] - grays[b].1[k]).abs();
            }
            let mad = dsum / 4096.0;
            let bucket = (mad / 2.0) as usize;
            hist[bucket.min(25)] += 1;
            if mad < 4.0 {
                worst.push((mad, a, b));
            }
        }
    }
    worst.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    println!("\nMAD histogram (bucket = mean-abs-diff / 2 gray levels):");
    for (k, v) in hist.iter().enumerate() {
        if *v > 0 {
            println!("  {:2}-{:2}: {} pairs", k * 2, k * 2 + 2, v);
        }
    }
    println!("\nworst 20 pairs (most similar):");
    for (mad, a, b) in worst.iter().take(20) {
        println!("  MAD {mad:.2}: {} vs {}", grays[*a].0, grays[*b].0);
    }
    let _ = fs::write(
        "target/atlas/diversity_pairs.txt",
        worst.iter().map(|(m, a, b)| format!("{m:.2} {} {}", grays[*a].0, grays[*b].0)).collect::<Vec<_>>().join("\n"),
    );
    let dup = worst.iter().filter(|(m, _, _)| *m < 2.0).count();
    println!("\npairs with MAD < 2 (true duplicates): {dup}");
    println!("pairs with MAD < 4 (very similar): {}", worst.len());
}
