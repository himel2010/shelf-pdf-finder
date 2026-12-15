//! Diagnostic: full taste metrics for the named species across seeds.
//!     cargo run -p shelf-core --release --example diag -- thermal neuron ...
use shelf_core::engines;
use shelf_core::palette::palette;
use shelf_core::pcg::Pcg64;
use shelf_core::taste;

fn main() {
    let names: Vec<String> = std::env::args().skip(1).collect();
    for name in &names {
        let def = match engines::by_name(name) {
            Some(d) => d,
            None => {
                println!("?? {} not found", name);
                continue;
            }
        };
        let pal = palette(def.families[0]).expect("palette");
        println!("=== {} ===", def.name);
        for s in 0u64..3 {
            let mut rng = Pcg64::new(0x1000 + s, 0x2000 + s);
            let art = (def.draw)(&mut rng, pal);
            let v = taste::judge(&art, pal);
            println!(
                "  seed{} ok={:5} score={:6.1} {:?}",
                s, v.ok, v.score, v.reason
            );
            println!(
                "      cov={:.3} occ={:.3} spr={:.3} bal={:.3} void={:.3} tex={:.4} str={:.4}",
                v.metrics.coverage,
                v.metrics.occupancy,
                v.metrics.spread,
                v.metrics.balance,
                v.metrics.void_,
                v.metrics.texture,
                v.metrics.structure
            );
        }
    }
}
