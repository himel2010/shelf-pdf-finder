//! QA harness: render every registry species at N seeds on each of its
//! families' first palette, report taste-gate pass rates and seed
//! sensitivity. The output is the work list for the integrator.
//!
//!     cargo run -p shelf-core --release --bin qa

use shelf_core::engines;
use shelf_core::palette::palette;
use shelf_core::pcg::Pcg64;
use shelf_core::taste;
use std::time::Instant;

fn main() {
    let reg = engines::registry();
    println!("species: {}", reg.len());
    let mut worst: Vec<(f32, &str)> = Vec::new();
    let mut bad_seed = Vec::new();
    let mut total_ms = 0u128;
    for def in reg {
        let pal = palette(def.families[0]).expect("palette");
        let mut ok = 0usize;
        let mut reasons = Vec::new();
        let t0 = Instant::now();
        for s in 0u64..3 {
            let mut rng = Pcg64::new(0x1000 + s, 0x2000 + s);
            let art = (def.draw)(&mut rng, pal);
            let v = taste::judge(&art, pal);
            if v.ok {
                ok += 1;
            } else if let Some(r) = v.reason {
                reasons.push(r);
            }
        }
        if ok < 2 {
            println!("  GATEFAIL {} {}/3 {:?}", def.name, ok, reasons);
        }
        let mut rng = Pcg64::new(42, 7);
        let a1 = (def.draw)(&mut rng, pal);
        let mut rng2 = Pcg64::new(43, 7);
        let a2 = (def.draw)(&mut rng2, pal);
        let ms = t0.elapsed().as_millis();
        total_ms += ms;
        let rate = ok as f32 / 3.0;
        worst.push((rate, def.name));
        if a1.data() == a2.data() {
            bad_seed.push(def.name);
        }
        if ms > 400 {
            println!("  SLOW  {} {}ms", def.name, ms);
        }
    }
    worst.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    println!("--- gate pass rate (worst 30) ---");
    for (rate, name) in worst.iter().take(30) {
        println!("  {:.2}  {}", rate, name);
    }
    println!("--- seed-insensitive species ---");
    for name in &bad_seed {
        println!("  {}", name);
    }
    println!("total render time (3 seeds x {} species): {} ms", reg.len(), total_ms);
}
