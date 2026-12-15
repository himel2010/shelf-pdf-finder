//! SCHOOL S01B — PORTED SPECIES, ROUND 4 SLICE B: complex-system
//! simulations and network diagrams, ported from the approved Python
//! reference `atlas_r4/engines3.py` (PIL + numpy + scipy) onto the
//! tiny-skia canvas.
//!
//! Design language: the plate as laboratory instrument. Thirteen
//! self-organising systems — an abelian sandpile relaxing, site
//! percolation at the critical threshold, automaton spacetime, turmite
//! trails, implicit metaball iso-bands, a Worley F2-F1 contour web, a
//! composed pure-function field, density-field stars with k-nearest
//! asterisms, an anisotropic Delaunay mesh, Lloyd-relaxed weighted
//! stipple, one travelling-salesman line, PCB trace routing and an
//! octilinear transit diagram — each drawn as a museum specimen plate:
//! monochrome ink on paper with a single restrained accent reserved for
//! the live system (the spanning cluster, the frontier row, the ants,
//! the biggest blobs, the longest bridges, the named line). Grid fields
//! render as batched cell rectangles at the reference lattice sizes;
//! curves are marching-squares contours; the rng chooses the physical
//! parameters of each run — grain count, occupation probability, rule
//! number, drop points, ball radii, chain terms, trace targets — so
//! the same experiment never repeats itself twice.

use super::{art_pixmap, s2, EngineDef};
use crate::canvas;
use crate::palette::{Palette, Rgb};
use crate::pcg::Pcg64;
use std::cmp::Ordering;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Rect, Transform};

type Pt = (f32, f32);

// ---------------------------------------------------------------- helpers ---
// Grid species (sandpile, percolation, automata, turmites, iso-bands)
// render as one batched rect path per colour — the port of the numpy
// LUT renders. Cell values live in a u8 lattice; 255 means paper/skip.

/// Fill every cell of an `n x n` lattice whose value equals `val`, as one
/// batched rectangle path (canvas pixels; cells get +0.4 bleed to avoid
/// hairline seams).
fn fill_cells(pm: &mut Pixmap, idx: &[u8], n: usize, val: u8, paint: &Paint) {
    let cell = 1200.0f32 / n as f32;
    let mut pb = PathBuilder::new();
    for (i, &v) in idx.iter().enumerate() {
        if v != val {
            continue;
        }
        let x = (i % n) as f32 * cell;
        let y = (i / n) as f32 * cell;
        if let Some(r) = Rect::from_xywh(x, y, cell + 0.4, cell + 0.4) {
            pb.push_rect(r);
        }
    }
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, paint, FillRule::Winding, Transform::identity(), None);
    }
}

/// One marching-squares contour of a `g x g` field, drawn at logical line
/// width `w` (the matplotlib contour of the reference).
fn contour_l(pm: &mut Pixmap, f: &[f32], g: usize, level: f32, w: f32, paint: &Paint) {
    let k = 1200.0f32 / g as f32;
    for (x0, y0, x1, y1) in canvas::contour_segments(f, g, g, level) {
        canvas::line(pm, x0 * k, y0 * k, x1 * k, y1 * k, s2(w), paint);
    }
}

/// Linear mix of two palette colours (the `_lerp` of the reference).
fn mix(c1: Rgb, c2: Rgb, t: f32) -> Rgb {
    Rgb::new(
        (c1.r as f32 + (c2.r as f32 - c1.r as f32) * t).round() as u8,
        (c1.g as f32 + (c2.g as f32 - c1.g as f32) * t).round() as u8,
        (c1.b as f32 + (c2.b as f32 - c1.b as f32) * t).round() as u8,
    )
}

// --- Delaunay / Voronoi (delaunay + stipple) -----------------------------

/// Circumcircle test: is `p` strictly inside the circle through CCW a,b,c?
fn in_circle(a: (f64, f64), b: (f64, f64), c: (f64, f64), p: (f64, f64)) -> bool {
    let (ax, ay) = (a.0 - p.0, a.1 - p.1);
    let (bx, by) = (b.0 - p.0, b.1 - p.1);
    let (cx, cy) = (c.0 - p.0, c.1 - p.1);
    let (aa, bb, cc) = (ax * ax + ay * ay, bx * bx + by * by, cx * cx + cy * cy);
    let det = ax * (by * cc - bb * cy)
        - ay * (bx * cc - bb * cx)
        + aa * (bx * cy - by * cx);
    det > 1e-12
}

fn circumcenter(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> (f64, f64) {
    let d = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    if d.abs() < 1e-12 {
        return ((a.0 + c.0) / 2.0, (a.1 + c.1) / 2.0);
    }
    let (aa, bb, cc) = (a.0 * a.0 + a.1 * a.1, b.0 * b.0 + b.1 * b.1, c.0 * c.0 + c.1 * c.1);
    let ux = (aa * (b.1 - c.1) + bb * (c.1 - a.1) + cc * (a.1 - b.1)) / d;
    let uy = (aa * (c.0 - b.0) + bb * (a.0 - c.0) + cc * (b.0 - a.0)) / d;
    (ux, uy)
}

fn count_in_sorted(v: &[(usize, usize)], key: (usize, usize)) -> usize {
    let mut lo = 0usize;
    let mut hi = v.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if v[mid] < key {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    let mut c = 0usize;
    while lo + c < v.len() && v[lo + c] == key {
        c += 1;
    }
    c
}

/// Incremental Bowyer-Watson Delaunay triangulation (f64). Returns CCW
/// triangles referencing only the given points. The super-triangle is
/// ten bounding boxes wide, so hull cells stay well-conditioned.
fn triangulate(pts: &[(f64, f64)]) -> Vec<[usize; 3]> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    let (mut mnx, mut mxx, mut mny, mut mxy) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for &(x, y) in pts {
        mnx = mnx.min(x);
        mxx = mxx.max(x);
        mny = mny.min(y);
        mxy = mxy.max(y);
    }
    let (cx, cy) = ((mnx + mxx) / 2.0, (mny + mxy) / 2.0);
    let d = (mxx - mnx).max(mxy - mny).max(1.0) * 10.0;
    let mut all: Vec<(f64, f64)> = pts.to_vec();
    all.push((cx - d, cy - d)); // n   (super vertex)
    all.push((cx + d, cy - d)); // n+1 (super vertex)
    all.push((cx, cy + d)); //     n+2 (super vertex)
    let mut tris: Vec<[usize; 3]> = vec![[n, n + 1, n + 2]];
    for i in 0..n {
        let p = all[i];
        let mut bad: Vec<usize> = Vec::new();
        for (ti, t) in tris.iter().enumerate() {
            if in_circle(all[t[0]], all[t[1]], all[t[2]], p) {
                bad.push(ti);
            }
        }
        // directed CCW edges of the cavity
        let mut edges: Vec<(usize, usize)> = Vec::with_capacity(bad.len() * 3);
        for &ti in &bad {
            let t = tris[ti];
            edges.push((t[0], t[1]));
            edges.push((t[1], t[2]));
            edges.push((t[2], t[0]));
        }
        let mut sorted_bad = bad.clone();
        sorted_bad.sort_unstable();
        for &ti in sorted_bad.iter().rev() {
            tris.swap_remove(ti);
        }
        // boundary edges appear exactly once undirected; retriangulate fan
        let mut und: Vec<(usize, usize)> = edges
            .iter()
            .map(|&(u, v)| if u < v { (u, v) } else { (v, u) })
            .collect();
        und.sort_unstable();
        for &(u, v) in &edges {
            let key = if u < v { (u, v) } else { (v, u) };
            if count_in_sorted(&und, key) == 1 {
                tris.push([u, v, i]);
            }
        }
    }
    tris.retain(|t| t[0] < n && t[1] < n && t[2] < n);
    tris
}

/// Voronoi cell polygons: circumcentres of the triangles incident to each
/// site, ordered around it (the Lloyd step of the stipple engine).
fn voronoi_cells(pts: &[(f64, f64)], tris: &[[usize; 3]]) -> Vec<Vec<(f64, f64)>> {
    let mut cells: Vec<Vec<(f64, f64)>> = vec![Vec::new(); pts.len()];
    for t in tris {
        let cc = circumcenter(pts[t[0]], pts[t[1]], pts[t[2]]);
        for &i in t {
            cells[i].push(cc);
        }
    }
    for i in 0..pts.len() {
        let p = pts[i];
        let cell = &mut cells[i];
        cell.sort_by(|a, b| {
            let aa = (a.1 - p.1).atan2(a.0 - p.0);
            let bb = (b.1 - p.1).atan2(b.0 - p.0);
            aa.partial_cmp(&bb).unwrap_or(Ordering::Equal)
        });
        cell.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9);
    }
    cells
}

/// Intersection of segment s-e with the line nx*x + ny*y = d.
fn plane_cross(s: (f64, f64), e: (f64, f64), nx: f64, ny: f64, d: f64) -> (f64, f64) {
    let ds = nx * s.0 + ny * s.1 - d;
    let de = nx * e.0 + ny * e.1 - d;
    let t = if (de - ds).abs() < 1e-12 {
        0.5
    } else {
        ds / (ds - de)
    };
    (s.0 + (e.0 - s.0) * t, s.1 + (e.1 - s.1) * t)
}

/// Sutherland-Hodgman clip of a polygon to the box [0,w] x [0,h]
/// (the reference clips its Voronoi polygons to the stipple field).
fn clip_box(poly: &[(f64, f64)], w: f64, h: f64) -> Vec<(f64, f64)> {
    if poly.len() < 3 {
        return poly.to_vec();
    }
    let mut cur: Vec<(f64, f64)> = poly.to_vec();
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (nx, ny, d) in [(-1.0, 0.0, 0.0), (1.0, 0.0, w), (0.0, -1.0, 0.0), (0.0, 1.0, h)] {
        out.clear();
        let n = cur.len();
        for k in 0..n {
            let s = cur[k];
            let e = cur[(k + 1) % n];
            let si = nx * s.0 + ny * s.1 <= d;
            let ei = nx * e.0 + ny * e.1 <= d;
            match (si, ei) {
                (true, true) => out.push(e),
                (true, false) => out.push(plane_cross(s, e, nx, ny, d)),
                (false, true) => {
                    out.push(plane_cross(s, e, nx, ny, d));
                    out.push(e);
                }
                (false, false) => {}
            }
        }
        std::mem::swap(&mut cur, &mut out);
        if cur.is_empty() {
            break;
        }
    }
    cur
}

/// Filled triangle in 560-space scaled by `sc` onto the canvas.
fn fill_tri(pm: &mut Pixmap, t: &[usize; 3], pts: &[(f64, f64)], sc: f32, paint: &Paint) {
    let mut pb = PathBuilder::new();
    pb.move_to(
        s2(pts[t[0]].0 as f32 * sc),
        s2(pts[t[0]].1 as f32 * sc),
    );
    pb.line_to(
        s2(pts[t[1]].0 as f32 * sc),
        s2(pts[t[1]].1 as f32 * sc),
    );
    pb.line_to(
        s2(pts[t[2]].0 as f32 * sc),
        s2(pts[t[2]].1 as f32 * sc),
    );
    pb.close();
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, paint, FillRule::Winding, Transform::identity(), None);
    }
}

// -------------------------------------------------------------- 1. sandpile ---
//
// BAK-TANG-WIESENFELD ABELIAN SANDPILE — one large drop relaxes by
// batched synchronous toppling into the familiar fractal of nested
// rings; heights 0..3 read as paper / pale ink / ink / accent. The
// seed picks grain count and the drop point. Ported at a 150-lattice
// (the 250-lattice reference relaxes in ~11k full-grid waves, far over
// budget); the ring structure and LUT colours are identical.

pub fn sandpile(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = 150usize;
    let grains = rng.int(12000, 20000);
    let jx = rng.int(-12, 13);
    let jy = rng.int(-12, 13);

    let mut g = vec![0i32; n * n];
    let c = n as i64 / 2;
    let cx = (c + jx).clamp(0, n as i64 - 1) as usize;
    let cy = (c + jy).clamp(0, n as i64 - 1) as usize;
    g[cy * n + cx] += grains as i32;

    // batched synchronous relaxation (abelian: order does not matter);
    // grains toppling off the lattice edge are lost, as in the reference
    let mut add = vec![0i32; n * n];
    for _ in 0..20000 {
        let mut any = false;
        for i in 0..n * n {
            let v = g[i];
            let a = if v >= 4 { v / 4 } else { 0 };
            add[i] = a;
            if a > 0 {
                any = true;
            }
        }
        if !any {
            break;
        }
        for y in 0..n {
            for x in 0..n {
                let i = y * n + x;
                let a = add[i];
                if a == 0 {
                    continue;
                }
                g[i] -= 4 * a;
                if y > 0 {
                    g[i - n] += a;
                }
                if y + 1 < n {
                    g[i + n] += a;
                }
                if x > 0 {
                    g[i - 1] += a;
                }
                if x + 1 < n {
                    g[i + 1] += a;
                }
            }
        }
    }

    let mut idx = vec![0u8; n * n];
    for i in 0..n * n {
        idx[i] = g[i].clamp(0, 3) as u8;
    }
    let mut pm = art_pixmap();
    let t1 = mix(pal.paper, pal.ink, 0.38);
    fill_cells(&mut pm, &idx, n, 1, &canvas::solid(t1));
    fill_cells(&mut pm, &idx, n, 2, &canvas::solid(pal.ink));
    fill_cells(&mut pm, &idx, n, 3, &canvas::solid(pal.accent));
    pm
}

// ---------------------------------------------------------- 2. percolation ---
//
// SITE PERCOLATION — an occupied-site lattice at the critical
// threshold, clusters labelled by flood fill. The spanning cluster
// fills in accent, the next-largest and the top seed-chosen cluster
// group in ink, the rest as a pale tint. The seed picks occupation
// probability, cluster-keep count and the tint depth.

pub fn percolation(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = 230usize;
    let p = rng.uniform(0.586, 0.606);
    let keep_k = rng.int(30, 50) as usize;
    let tint = rng.uniform_f32(0.40, 0.50);

    let mut m = vec![false; n * n];
    for v in m.iter_mut() {
        *v = rng.f64() < p;
    }

    // 4-connected component labelling (ndimage.label semantics)
    let mut lab = vec![0usize; n * n];
    let mut nlab = 0usize;
    let mut stack: Vec<usize> = Vec::new();
    for s in 0..n * n {
        if !m[s] || lab[s] != 0 {
            continue;
        }
        nlab += 1;
        lab[s] = nlab;
        stack.clear();
        stack.push(s);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % n, i / n);
            if x > 0 && m[i - 1] && lab[i - 1] == 0 {
                lab[i - 1] = nlab;
                stack.push(i - 1);
            }
            if x + 1 < n && m[i + 1] && lab[i + 1] == 0 {
                lab[i + 1] = nlab;
                stack.push(i + 1);
            }
            if y > 0 && m[i - n] && lab[i - n] == 0 {
                lab[i - n] = nlab;
                stack.push(i - n);
            }
            if y + 1 < n && m[i + n] && lab[i + n] == 0 {
                lab[i + n] = nlab;
                stack.push(i + n);
            }
        }
    }

    let mut sizes = vec![0usize; nlab + 1];
    for i in 0..n * n {
        sizes[lab[i]] += 1;
    }
    let mut order: Vec<usize> = (1..=nlab).collect();
    order.sort_by(|&a, &b| sizes[b].cmp(&sizes[a])); // stable, like argsort(-sizes)
    let big1 = order.first().copied().unwrap_or(0);
    let big2 = order.get(1).copied().unwrap_or(0);
    let k = keep_k.min(order.len());
    let mut rank = vec![usize::MAX; nlab + 1];
    for (r, &l) in order.iter().enumerate() {
        rank[l] = r;
    }

    // 0 pale tint, 1 ink, 2 accent, 255 paper
    let mut idx = vec![255u8; n * n];
    for i in 0..n * n {
        let l = lab[i];
        if l == 0 {
            continue;
        }
        idx[i] = 0;
        if l == big1 {
            idx[i] = 2;
        } else if l == big2 {
            idx[i] = 1;
        } else if rank[l] < k {
            idx[i] = 1;
        }
    }

    let mut pm = art_pixmap();
    let mut_c = mix(pal.paper, pal.ink, tint);
    fill_cells(&mut pm, &idx, n, 0, &canvas::solid(mut_c));
    fill_cells(&mut pm, &idx, n, 1, &canvas::solid(pal.ink));
    fill_cells(&mut pm, &idx, n, 2, &canvas::solid(pal.accent));
    pm
}

// -------------------------------------------------------------- 3. ca_rule ---
//
// ELEMENTARY CELLULAR AUTOMATON — a Wolfram rule run for a full
// spacetime plate from either a single centre seed or a sparse random
// row; the current frontier row prints in accent. The seed picks rule
// number, seed style and initial density. (Rule 18 of the reference
// table dies from a single seed and blanks the plate; it is dropped.)

pub fn ca_rule(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let w = 300usize;
    let rules = [30i64, 45, 60, 73, 90, 105, 110, 126, 150];
    let rule = *rng.choose(&rules);
    let single = rng.bernoulli(0.5);
    let dens = rng.uniform(0.20, 0.24);

    let rtab: Vec<u8> = (0..8)
        .map(|i| ((rule as u32 >> i) & 1) as u8)
        .collect();
    let mut row = vec![0u8; w];
    if single {
        row[w / 2] = 1;
    } else {
        for v in row.iter_mut() {
            *v = if rng.f64() < dens { 1 } else { 0 };
        }
    }

    let mut idx = vec![255u8; w * w];
    let mut nxt = vec![0u8; w];
    for t in 0..w {
        for i in 0..w {
            if row[i] == 1 {
                idx[t * w + i] = 0;
            }
        }
        for i in 0..w {
            let l = row[(i + w - 1) % w];
            let c = row[i];
            let r = row[(i + 1) % w];
            nxt[i] = rtab[((l as usize) << 2) | ((c as usize) << 1) | r as usize];
        }
        std::mem::swap(&mut row, &mut nxt);
    }
    // accent: the live frontier row
    for i in 0..w {
        if idx[(w - 1) * w + i] == 0 {
            idx[(w - 1) * w + i] = 1;
        }
    }

    let mut pm = art_pixmap();
    fill_cells(&mut pm, &idx, w, 0, &canvas::solid(pal.ink));
    fill_cells(&mut pm, &idx, w, 1, &canvas::solid(pal.accent));
    pm
}

// --------------------------------------------------------------- 4. langton ---
//
// LANGTON'S ANT COLONY — four to seven RL turmites on a torus, each
// turning right on ink and left on paper. Multi-ant torus runs can
// annihilate their own trails, so the plate keeps the run's densest
// moment (a running max snapshot); each ant's position at that moment
// stamps a 5x5 accent block — the live frontier. The seed picks colony
// size, run length, nest spread and each ant's start and heading.

pub fn langton(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = 200usize;
    let nants = rng.int(4, 7) as usize;
    let steps = rng.int(20000, 32000) as usize;
    let spread = rng.int(22, 38);

    let mut g = vec![0u8; n * n];
    let dx = [0i64, 1, 0, -1];
    let dy = [1i64, 0, -1, 0];
    let c = n as i64 / 2;
    let mut ants: Vec<(i64, i64, usize)> = Vec::with_capacity(nants);
    for _ in 0..nants {
        let ax = c + rng.int(-spread, spread);
        let ay = c + rng.int(-spread, spread);
        let ad = rng.below(4);
        ants.push((
            ax.clamp(0, n as i64 - 1),
            ay.clamp(0, n as i64 - 1),
            ad,
        ));
    }

    // run the colony, snapshotting the densest state (with hysteresis so
    // the copy only happens every 64 new ink cells)
    let mut best = vec![0u8; n * n];
    let mut best_ants: Vec<(i64, i64, usize)> = ants.clone();
    let mut bestc: i64 = -1;
    let mut cnt: i64 = 0;
    for _ in 0..steps {
        for a in ants.iter_mut() {
            let (x, y, d) = *a;
            let i = (y as usize) * n + x as usize;
            let nd = if g[i] == 1 { (d + 1) % 4 } else { (d + 3) % 4 };
            g[i] ^= 1;
            if g[i] == 1 {
                cnt += 1;
            } else {
                cnt -= 1;
            }
            let nx = x + dx[nd];
            let ny = y + dy[nd];
            *a = (
                nx.rem_euclid(n as i64),
                ny.rem_euclid(n as i64),
                nd,
            );
        }
        if cnt > bestc + 64 {
            bestc = cnt;
            best.copy_from_slice(&g);
            best_ants.copy_from_slice(&ants);
        }
    }
    if bestc < 0 {
        best.copy_from_slice(&g);
        best_ants.copy_from_slice(&ants);
    }

    let mut idx = vec![255u8; n * n];
    for i in 0..n * n {
        if best[i] == 1 {
            idx[i] = 0;
        }
    }
    // accent: every ant's position at the frozen moment (5x5 block)
    for &(ax, ay, _) in &best_ants {
        for oy in -2i64..=2 {
            for ox in -2i64..=2 {
                let xx = (ax + ox).rem_euclid(n as i64) as usize;
                let yy = (ay + oy).rem_euclid(n as i64) as usize;
                idx[yy * n + xx] = 1;
            }
        }
    }

    let mut pm = art_pixmap();
    fill_cells(&mut pm, &idx, n, 0, &canvas::solid(pal.ink));
    fill_cells(&mut pm, &idx, n, 1, &canvas::solid(pal.accent));
    pm
}

// ------------------------------------------------------------ 5. metaballs ---
//
// METABALL FIELD — six to nine implicit blobs summed on a 280-lattice,
// banded by field quantiles and ringed with ink contours. Band colours
// cycle paper / pale ink / ink / accent, so the blob cores end up
// accent with a knocked-out paper centre ring. The seed picks blob
// count, centres and radii.

pub fn metaballs(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let g = 280usize;
    let nb = rng.int(6, 10) as usize;
    let mut blobs: Vec<(f64, f64, f64)> = Vec::with_capacity(nb);
    for _ in 0..nb {
        let cx = rng.uniform(70.0, (g - 70) as f64);
        let cy = rng.uniform(70.0, (g - 70) as f64);
        let r = rng.uniform(18.0, 42.0);
        blobs.push((cx, cy, r));
    }

    let mut f = vec![0f32; g * g];
    for y in 0..g {
        let fy = y as f64;
        for x in 0..g {
            let fx = x as f64;
            let mut s = 0f64;
            for &(cx, cy, r) in &blobs {
                s += (r * r) / ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy) + 30.0);
            }
            f[y * g + x] = s as f32;
        }
    }

    let mut levels = canvas::contour_levels(&f, &[0.30, 0.52, 0.68, 0.80]);
    if levels.len() < 3 {
        let mn = f.iter().cloned().fold(f32::MAX, f32::min);
        let mx = f.iter().cloned().fold(f32::MIN, f32::max);
        levels = (0..4)
            .map(|i| mn + (mx - mn) * i as f32 / 3.0)
            .collect();
    }

    // bands cycle [paper(skip), tint, ink, accent]
    let mut idx = vec![255u8; g * g];
    for i in 0..g * g {
        let v = f[i];
        let mut b = 0usize;
        while b < levels.len() && v > levels[b] {
            b += 1;
        }
        let col = b % 4;
        if col != 0 {
            idx[i] = (col - 1) as u8;
        }
    }

    let mut pm = art_pixmap();
    let t1 = mix(pal.paper, pal.ink, 0.32);
    fill_cells(&mut pm, &idx, g, 0, &canvas::solid(t1));
    fill_cells(&mut pm, &idx, g, 1, &canvas::solid(pal.ink));
    fill_cells(&mut pm, &idx, g, 2, &canvas::solid(pal.accent));
    let ink = canvas::solid(pal.ink);
    for &lv in &levels {
        contour_l(&mut pm, &f, g, lv, 1.4, &ink);
    }
    pm
}

// ---------------------------------------------------------------- 6. worley ---
//
// WORLEY CELLULAR NOISE — a 9x9 jittered grid of feature points; the
// (F2-F1)/(F1+F2) field is contoured at six high quantiles into the
// cell-web, alternate levels in accent, the first level heaviest.
// Feature points are stamped as ink dots. The seed picks the point
// count per cell and every jittered position.

pub fn worley(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let g = 300usize;
    let ncell = 9usize;
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for i in 0..ncell {
        for j in 0..ncell {
            let k = 1 + rng.int(0, 2) as usize;
            for _ in 0..k {
                let fx = rng.f64();
                let fy = rng.f64();
                pts.push((
                    (j as f64 + fx) / ncell as f64 * g as f64,
                    (i as f64 + fy) / ncell as f64 * g as f64,
                ));
            }
        }
    }

    // exact 2-nearest field (brute force over the feature points)
    let mut l = vec![0f32; g * g];
    for y in 0..g {
        let fy = y as f64;
        for x in 0..g {
            let fx = x as f64;
            let mut d1 = f64::MAX;
            let mut d2 = f64::MAX;
            for &(px, py) in &pts {
                let d = (fx - px) * (fx - px) + (fy - py) * (fy - py);
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                } else if d < d2 {
                    d2 = d;
                }
            }
            let (d1, d2) = (d1.sqrt(), d2.sqrt());
            l[y * g + x] = ((d2 - d1) / (d1 + d2 + 1e-9)) as f32;
        }
    }

    let mut levels = canvas::contour_levels(&l, &[0.72, 0.80, 0.86, 0.91, 0.95, 0.98]);
    if levels.len() < 3 {
        let mn = l.iter().cloned().fold(f32::MAX, f32::min);
        let mx = l.iter().cloned().fold(f32::MIN, f32::max);
        levels = (0..5)
            .map(|i| mn + (mx - mn) * i as f32 / 4.0)
            .collect();
    }

    let mut pm = art_pixmap();
    let nl = levels.len().max(1);
    for (li, &lv) in levels.iter().enumerate() {
        let col = if li >= 2 && li % 2 == 0 { pal.accent } else { pal.ink };
        let t = li as f32 / (nl - 1) as f32;
        let w = 1.4 * (2.8 - 1.8 * t);
        contour_l(&mut pm, &l, g, lv, w, &canvas::solid(col));
    }
    // feature-point dots anchor the cells
    let k = 1200.0f32 / g as f32;
    let ink = canvas::solid(pal.ink);
    for &(px, py) in &pts {
        canvas::fill_circle(&mut pm, px as f32 * k, py as f32 * k, s2(3.0), &ink);
    }
    pm
}

// ------------------------------------------------------------- 7. harmonics ---
//
// COMPOSITION PATTERN NETWORK — a pure-function field: an initial
// channel (x, y, radius or angle) pushed through three to five composed
// stages of sin / cos / tanh / abs / square / gaussian against a
// second channel, normalised to unit variance, banded by quantiles and
// ringed with thin ink contours. The seed picks the whole formula.

pub fn harmonics(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let g = 300usize;
    let ch0 = rng.below(4);
    let nchain = rng.int(3, 6) as usize;
    let mut chain: Vec<(usize, usize, f64, bool)> = Vec::with_capacity(nchain);
    for _ in 0..nchain {
        let fno = rng.below(6);
        let ch = rng.below(4);
        let k = rng.uniform(0.6, 2.4);
        let compose = rng.bernoulli(0.5);
        chain.push((fno, ch, k, compose));
    }
    let fns: [fn(f64) -> f64; 6] = [
        |v| v.sin(),
        |v| v.cos(),
        |v| v.tanh(),
        |v| v.abs(),
        |v| v * v - 0.5,
        |v| (-v * v * 2.0).exp(),
    ];

    let mut z = vec![0f64; g * g];
    for y in 0..g {
        let yf = y as f64 / g as f64 * 2.0 - 1.0;
        for x in 0..g {
            let xf = x as f64 / g as f64 * 2.0 - 1.0;
            let chan = |c: usize| -> f64 {
                match c {
                    0 => xf,
                    1 => yf,
                    2 => (xf * xf + yf * yf).sqrt(),
                    _ => yf.atan2(xf),
                }
            };
            let mut v = chan(ch0);
            for &(fno, ch, k, compose) in &chain {
                let gch = chan(ch);
                v = if compose {
                    fns[fno](v + k * gch)
                } else {
                    fns[fno](v) + k * fns[fno](gch)
                };
            }
            z[y * g + x] = v;
        }
    }

    // normalise to zero mean, unit variance
    let n = (g * g) as f64;
    let mean = z.iter().sum::<f64>() / n;
    let var = z.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n;
    let sd = var.sqrt() + 1e-9;
    let f: Vec<f32> = z.iter().map(|v| ((v - mean) / sd) as f32).collect();

    let mut levels = canvas::contour_levels(&f, &[0.16, 0.35, 0.58, 0.76, 0.90]);
    if levels.len() < 3 {
        let mn = f.iter().cloned().fold(f32::MAX, f32::min);
        let mx = f.iter().cloned().fold(f32::MIN, f32::max);
        levels = (0..5)
            .map(|i| mn + (mx - mn) * i as f32 / 4.0)
            .collect();
    }

    // bands cycle [paper(skip), tint, ink, accent]
    let mut idx = vec![255u8; g * g];
    for i in 0..g * g {
        let v = f[i];
        let mut b = 0usize;
        while b < levels.len() && v > levels[b] {
            b += 1;
        }
        let col = b % 4;
        if col != 0 {
            idx[i] = (col - 1) as u8;
        }
    }

    let mut pm = art_pixmap();
    let t1 = mix(pal.paper, pal.ink, 0.30);
    fill_cells(&mut pm, &idx, g, 0, &canvas::solid(t1));
    fill_cells(&mut pm, &idx, g, 1, &canvas::solid(pal.ink));
    fill_cells(&mut pm, &idx, g, 2, &canvas::solid(pal.accent));
    let ink = canvas::solid(pal.ink);
    for &lv in &levels {
        contour_l(&mut pm, &f, g, lv, 1.0, &ink);
    }
    pm
}

// --------------------------------------------------------- 8. constellation ---
//
// DENSITY-FIELD STARS — an fBm sky rejection-samples 230 stars; the
// k-nearest neighbours weave a faint asterism web (kept with seeded
// probability), the seven brightest stars join in one accent line,
// and the four brightest carry registration crosshairs. The seed
// picks the sky, the line density and every magnitude (Pareto).

pub fn constellation(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let size = 560usize;
    let dens = canvas::fbm(rng, size, 4, 3);
    let boost = rng.uniform(1.25, 1.45);
    let keep_p = rng.uniform(0.50, 0.68);
    let nstar = 230usize;

    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(nstar);
    let mut tries = 0usize;
    while pts.len() < nstar && tries < 40000 {
        tries += 1;
        let x = rng.uniform(14.0, 546.0);
        let y = rng.uniform(14.0, 546.0);
        let xi = (x as usize).min(size - 1);
        let yi = (y as usize).min(size - 1);
        let d = dens[yi * size + xi] as f64;
        if rng.f64() < d * boost {
            pts.push((x as f32, y as f32));
        }
    }
    let n = pts.len();
    if n < 4 {
        return art_pixmap();
    }

    // Pareto(2.1) magnitudes, clipped 0.2..3.4
    let mut mags = Vec::with_capacity(n);
    for _ in 0..n {
        let u = rng.f64().clamp(1e-9, 1.0);
        let m = (1.0 / u).powf(1.0 / 2.1);
        mags.push(m.clamp(0.2, 3.4));
    }

    // k = 3 nearest neighbours per star; keep each with seeded probability
    let ink_line = canvas::solid_a(pal.ink, 0.42);
    let acc_line = canvas::solid_a(pal.accent, 0.95);
    let mut pm = art_pixmap();
    let sc = 600.0f32 / size as f32;
    let px = |p: (f32, f32)| -> Pt { (s2(p.0 * sc), s2(p.1 * sc)) };
    for i in 0..n {
        // three nearest j != i
        let mut cand: Vec<(f64, usize)> = Vec::with_capacity(n - 1);
        for j in 0..n {
            if j == i {
                continue;
            }
            let ddx = (pts[i].0 - pts[j].0) as f64;
            let ddy = (pts[i].1 - pts[j].1) as f64;
            cand.push((ddx * ddx + ddy * ddy, j));
        }
        cand.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal));
        for c in cand.iter().take(3) {
            let j = c.1;
            if j > i && rng.f64() < keep_p {
                let a = px(pts[i]);
                let b = px(pts[j]);
                canvas::line(&mut pm, a.0, a.1, b.0, b.1, s2(1.7), &ink_line);
            }
        }
    }

    // the seven brightest stars, joined in one accent polyline
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        mags[b]
            .partial_cmp(&mags[a])
            .unwrap_or(Ordering::Equal)
    });
    let topn = 7.min(n);
    let top = &order[..topn];
    let bright: Vec<Pt> = top.iter().map(|&i| px(pts[i])).collect();
    canvas::polyline(&mut pm, &bright, s2(3.1), &acc_line);

    // stars: radius grows with magnitude
    let ink = canvas::solid(pal.ink);
    for i in 0..n {
        let r = 1.6 + 1.6 * mags[i] as f32;
        let c = px(pts[i]);
        canvas::fill_circle(&mut pm, c.0, c.1, s2(r), &ink);
    }
    // registration crosshairs on the four brightest
    for &i in top.iter().take(4) {
        let c = px(pts[i]);
        canvas::line(&mut pm, c.0 - s2(14.0), c.1, c.0 + s2(14.0), c.1, s2(1.4), &ink);
        canvas::line(&mut pm, c.0, c.1 - s2(14.0), c.0, c.1 + s2(14.0), s2(1.4), &ink);
    }
    pm
}

// -------------------------------------------------------------- 9. delaunay ---
//
// ANISOTROPIC DELAUNAY MESH — 170 fBm-density sites plus the four
// corners, triangulated (Bowyer-Watson); every edge drawn faint, then
// high-density triangles filled accent and mid-density in translucent
// ink. The seed picks the density field, the site cloud, and both
// fill thresholds.

pub fn delaunay(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let size = 560usize;
    let dens = canvas::fbm(rng, size, 4, 3);
    let boost = rng.uniform(1.35, 1.65);
    let hi_q = rng.uniform(0.86, 0.94);
    let mid_q = rng.uniform(0.56, 0.68);

    let mut pts: Vec<(f64, f64)> = Vec::new();
    let mut tries = 0usize;
    while pts.len() < 170 && tries < 30000 {
        tries += 1;
        let x = rng.uniform(14.0, 546.0);
        let y = rng.uniform(14.0, 546.0);
        let xi = (x as usize).min(size - 1);
        let yi = (y as usize).min(size - 1);
        let d = dens[yi * size + xi] as f64;
        if rng.f64() < d * boost {
            pts.push((x, y));
        }
    }
    pts.push((0.0, 0.0));
    pts.push((size as f64, 0.0));
    pts.push((0.0, size as f64));
    pts.push((size as f64, size as f64));

    let tris = triangulate(&pts);
    if tris.is_empty() {
        return art_pixmap();
    }

    // density at each triangle centroid decides its fill class
    let dens_c: Vec<f32> = tris
        .iter()
        .map(|t| {
            let cx = (pts[t[0]].0 + pts[t[1]].0 + pts[t[2]].0) / 3.0;
            let cy = (pts[t[0]].1 + pts[t[1]].1 + pts[t[2]].1) / 3.0;
            let xi = (cx as usize).min(size - 1);
            let yi = (cy as usize).min(size - 1);
            dens[yi * size + xi]
        })
        .collect();
    let hi = canvas::quantile(&dens_c, hi_q);
    let mid = canvas::quantile(&dens_c, mid_q);

    let sc = 600.0f32 / size as f32;
    let mut pm = art_pixmap();
    let edge_p = canvas::solid_a(pal.ink, 0.42);
    for t in &tris {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let pa = (s2(pts[a].0 as f32 * sc), s2(pts[a].1 as f32 * sc));
            let pb = (s2(pts[b].0 as f32 * sc), s2(pts[b].1 as f32 * sc));
            canvas::line(&mut pm, pa.0, pa.1, pb.0, pb.1, s2(1.4), &edge_p);
        }
    }
    let acc_fill = canvas::solid_a(pal.accent, 0.9);
    let ink_fill = canvas::solid_a(pal.ink, 0.5);
    for (ti, t) in tris.iter().enumerate() {
        let dc = dens_c[ti];
        if dc >= hi && rng.bernoulli(0.8) {
            fill_tri(&mut pm, t, &pts, sc, &acc_fill);
        } else if dc >= mid && rng.bernoulli(0.35) {
            fill_tri(&mut pm, t, &pts, sc, &ink_fill);
        }
    }
    pm
}

// --------------------------------------------------------------- 10. stipple ---
//
// WEIGHTED VORONOI STIPPLE — a Gaussian-plus-fBm density field (the
// seed picks centre, spread and grain) sampled by 420 sites relaxed by
// twelve rounds of Lloyd's algorithm (Delaunay-Voronoi centroids,
// clipped to the field). Dot radius follows local density; the top
// 7% print in accent. Twelve rounds keep the render inside budget.

pub fn stipple(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let g = 220usize;
    let cx = rng.uniform(70.0, 150.0);
    let cy = rng.uniform(70.0, 150.0);
    let sig = rng.uniform(45.0, 75.0);
    let fbm_amt = rng.uniform(0.30, 0.40);

    let mut d = vec![0f32; g * g];
    for y in 0..g {
        let fy = y as f64 - cy;
        for x in 0..g {
            let fx = x as f64 - cx;
            d[y * g + x] = (-(fx * fx + fy * fy) / (2.0 * sig * sig)).exp() as f32;
        }
    }
    let noise = canvas::fbm(rng, g, 4, 3);
    let mut mx = 0f32;
    for i in 0..g * g {
        d[i] += fbm_amt as f32 * noise[i];
        mx = mx.max(d[i]);
    }
    for v in d.iter_mut() {
        *v /= mx.max(1e-9);
    }

    let npt = 420usize;
    let mut p: Vec<(f64, f64)> = Vec::with_capacity(npt);
    for _ in 0..npt {
        let x = rng.uniform(10.0, (g - 10) as f64);
        let y = rng.uniform(10.0, (g - 10) as f64);
        p.push((x, y));
    }

    // Lloyd relaxation: move each site to its clipped Voronoi centroid
    for _ in 0..12 {
        let tris = triangulate(&p);
        let cells = voronoi_cells(&p, &tris);
        for i in 0..npt {
            let cell = clip_box(&cells[i], g as f64, g as f64);
            if cell.len() < 3 {
                continue;
            }
            let mut sx = 0.0;
            let mut sy = 0.0;
            for &(vx, vy) in &cell {
                sx += vx;
                sy += vy;
            }
            p[i] = (sx / cell.len() as f64, sy / cell.len() as f64);
        }
        for q in p.iter_mut() {
            q.0 = q.0.clamp(1.0, (g - 1) as f64);
            q.1 = q.1.clamp(1.0, (g - 1) as f64);
        }
    }

    let mut dens_at = vec![0f32; npt];
    for i in 0..npt {
        let xi = (p[i].0 as usize).min(g - 1);
        let yi = (p[i].1 as usize).min(g - 1);
        dens_at[i] = d[yi * g + xi];
    }
    let hi = canvas::quantile(&dens_at, 0.93);

    let sc = 600.0f32 / g as f32;
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);
    for i in 0..npt {
        let sz = 2.2 + dens_at[i] * 16.0;
        let r = 0.7 * sz;
        let col = if dens_at[i] >= hi { &acc } else { &ink };
        canvas::fill_circle(
            &mut pm,
            s2(p[i].0 as f32 * sc),
            s2(p[i].1 as f32 * sc),
            s2(r),
            col,
        );
    }
    pm
}

// -------------------------------------------------------------------- 11. tsp ---
//
// TRAVELLING SALESMAN — 430 fBm-density cities on one closed tour:
// greedy nearest-neighbour, then 2200 capped 2-opt reversals. The
// single line IS the plate; the seven longest bridges print in accent.
// The seed picks the city cloud and every 2-opt move.

fn tour_len(pts: &[(f64, f64)], t: &[usize]) -> f64 {
    let n = t.len();
    if n < 2 {
        return 0.0;
    }
    let mut s = 0.0;
    for k in 0..n {
        let a = pts[t[k]];
        let b = pts[t[(k + 1) % n]];
        s += ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt();
    }
    s
}

pub fn tsp(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let size = 560usize;
    let dens = canvas::fbm(rng, size, 4, 3);
    let boost = rng.uniform(1.7, 2.1);

    let mut pts: Vec<(f64, f64)> = Vec::new();
    let mut tries = 0usize;
    while pts.len() < 430 && tries < 60000 {
        tries += 1;
        let x = rng.uniform(14.0, 546.0);
        let y = rng.uniform(14.0, 546.0);
        let xi = (x as usize).min(size - 1);
        let yi = (y as usize).min(size - 1);
        let d = dens[yi * size + xi] as f64;
        if rng.f64() < d * boost {
            pts.push((x, y));
        }
    }
    let n = pts.len().max(2);
    if n < 3 {
        return art_pixmap();
    }

    // greedy nearest-neighbour tour
    let mut used = vec![false; n];
    let mut tour: Vec<usize> = vec![0];
    used[0] = true;
    for _ in 1..n {
        let last = *tour.last().unwrap();
        let mut bestj = usize::MAX;
        let mut bestd = f64::MAX;
        for j in 0..n {
            if used[j] {
                continue;
            }
            let ddx = pts[j].0 - pts[last].0;
            let ddy = pts[j].1 - pts[last].1;
            let dd = ddx * ddx + ddy * ddy;
            if dd < bestd {
                bestd = dd;
                bestj = j;
            }
        }
        if bestj == usize::MAX {
            break;
        }
        tour.push(bestj);
        used[bestj] = true;
    }

    // capped 2-opt improvement
    let mut best = tour_len(&pts, &tour);
    for _ in 0..2200 {
        let i = rng.int(1, n as i64) as usize;
        let j = rng.int(1, n as i64) as usize;
        let (i, j) = if i <= j { (i, j) } else { (j, i) };
        if j - i < 2 || j >= tour.len() {
            continue;
        }
        let mut cand: Vec<usize> = Vec::with_capacity(tour.len());
        cand.extend_from_slice(&tour[..i]);
        for k in (i..=j).rev() {
            cand.push(tour[k]);
        }
        cand.extend_from_slice(&tour[j + 1..]);
        let cl = tour_len(&pts, &cand);
        if cl < best - 1e-9 {
            tour = cand;
            best = cl;
        }
    }

    let sc = 600.0f32 / size as f32;
    let mut pm = art_pixmap();
    let mut poly: Vec<Pt> = tour
        .iter()
        .map(|&i| (s2(pts[i].0 as f32 * sc), s2(pts[i].1 as f32 * sc)))
        .collect();
    if let Some(first) = poly.first().copied() {
        poly.push(first);
    }
    canvas::polyline(&mut pm, &poly, s2(2.4), &canvas::solid(pal.ink));

    // accent: the seven longest bridges
    let m = tour.len();
    let mut lens: Vec<(f64, usize)> = (0..m)
        .map(|i| {
            let a = pts[tour[i]];
            let b = pts[tour[(i + 1) % m]];
            (((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt(), i)
        })
        .collect();
    lens.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));
    let acc = canvas::solid_a(pal.accent, 0.95);
    for &(_, i) in lens.iter().take(7) {
        let j = (i + 1) % m;
        let pa = (s2(pts[tour[i]].0 as f32 * sc), s2(pts[tour[i]].1 as f32 * sc));
        let pb = (s2(pts[tour[j]].0 as f32 * sc), s2(pts[tour[j]].1 as f32 * sc));
        canvas::line(&mut pm, pa.0, pa.1, pb.0, pb.1, s2(4.5), &acc);
    }
    pm
}

// ---------------------------------------------------------------- 12. circuit ---
//
// PCB TRACE ROUTING — left-to-right runs across a 26x17 channel grid,
// each walk stepping up / flat / flat / down with occupancy blocking;
// bends carry a via (ink ring with a paper hole), ends carry annular
// pads. One named trace prints in accent, wider. The seed picks the
// trace target, start rows and every step.

pub fn circuit(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let m = 20.0f32; // plate margin (the reference runs full bleed)
    let cols = 26usize;
    let rows = 17usize;
    let cw = (600.0 - 2.0 * m) / cols as f32;
    let chh = (600.0 - 2.0 * m) / rows as f32;
    let want = rng.int(12, 16) as usize;
    let steps_choice = [-1i64, 0, 0, 1];

    let pitch = cols + 2;
    let mut occ = vec![false; (rows + 1) * pitch];
    let mut traces: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut attempts = 0usize;
    while traces.len() < want && attempts < 200 {
        attempts += 1;
        let r0 = rng.int(2, rows as i64 - 2) as usize;
        let mut path: Vec<(usize, usize)> = vec![(0, r0)];
        let mut r = r0;
        for c in 1..=cols {
            if occ[r * pitch + c] {
                break;
            }
            let step = *rng.choose(&steps_choice);
            let mut nr = r as i64 + step;
            if nr < 1 || nr >= rows as i64 || occ[nr as usize * pitch + c] {
                nr = r as i64;
            }
            if occ[nr as usize * pitch + c] {
                break;
            }
            path.push((c, nr as usize));
            r = nr as usize;
        }
        if path.len() < (cols * 50) / 100 {
            continue;
        }
        for &(c, rr) in &path {
            occ[rr * pitch + c] = true;
        }
        traces.push(path);
    }
    if traces.is_empty() {
        return art_pixmap();
    }
    let acc_trace = rng.below(traces.len());

    let mut pm = art_pixmap();
    let x = |c: usize| m + c as f32 * cw;
    let y = |r: usize| m + r as f32 * chh;
    let paper_p = canvas::solid(pal.paper);
    for (ti, path) in traces.iter().enumerate() {
        let is_acc = ti == acc_trace;
        let paint = canvas::solid(if is_acc { pal.accent } else { pal.ink });
        let w = if is_acc { 6.0 } else { 4.5 };
        let mut prev = path[0];
        for &(c, rr) in &path[1..] {
            canvas::line(
                &mut pm,
                s2(x(prev.0)),
                s2(y(prev.1)),
                s2(x(c)),
                s2(y(rr)),
                s2(w),
                &paint,
            );
            if prev.1 != rr {
                // bend via: filled pad with a paper hole
                canvas::fill_circle(&mut pm, s2(x(c)), s2(y(rr)), s2(5.5), &paint);
                canvas::fill_circle(&mut pm, s2(x(c)), s2(y(rr)), s2(2.0), &paper_p);
            }
            prev = (c, rr);
        }
        // annular end pads
        for (pc, pr) in [path[0], *path.last().unwrap()] {
            canvas::stroke_circle(&mut pm, s2(x(pc)), s2(y(pr)), s2(8.5), s2(4.5), &paint);
        }
    }
    pm
}

// ----------------------------------------------------------------- 13. subway ---
//
// OCTILINEAR TRANSIT DIAGRAM — five to eight lines walked across a 12x12
// grid from plate edge to plate edge, each stepping 2-4 cells forward
// with a seeded lateral drift. A paper underlay under every line opens
// the crossings; interior points become stations — shared nodes print
// as filled interchanges with a paper core, single stations as papered
// rings. One named line prints in accent. The seed picks line count,
// directions and every walk.

pub fn subway(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let grid = 12i64;
    let m = 30.0f32;
    let gs = (600.0 - 2.0 * m) / grid as f32;
    let nlines = rng.int(5, 9) as usize;
    let acc_line = rng.below(nlines.max(1));
    let drift = [-2i64, -1, 0, 0, 1, 2];

    let mut lines: Vec<Vec<(i64, i64)>> = Vec::with_capacity(nlines);
    for _ in 0..nlines {
        let r = rng.f64();
        let mut pts: Vec<(i64, i64)> = Vec::new();
        if r < 0.42 {
            // left to right
            let sy = rng.int(2, grid - 1);
            pts.push((0, sy));
            while pts.last().unwrap().0 < grid {
                let (x, y) = *pts.last().unwrap();
                let dx = rng.int(2, 5);
                let dy = *rng.choose(&drift);
                let nx = (x + dx).min(grid);
                let ny = (y + dy).clamp(0, grid);
                if (nx, ny) != (x, y) {
                    pts.push((nx, ny));
                }
            }
        } else if r < 0.62 {
            // right to left
            let sy = rng.int(2, grid - 1);
            pts.push((grid, sy));
            while pts.last().unwrap().0 > 0 {
                let (x, y) = *pts.last().unwrap();
                let dx = rng.int(2, 5);
                let dy = *rng.choose(&drift);
                let nx = (x - dx).max(0);
                let ny = (y + dy).clamp(0, grid);
                if (nx, ny) != (x, y) {
                    pts.push((nx, ny));
                }
            }
        } else if r < 0.82 {
            // top to bottom
            let sx = rng.int(2, grid - 1);
            pts.push((sx, 0));
            while pts.last().unwrap().1 < grid {
                let (x, y) = *pts.last().unwrap();
                let dy = rng.int(2, 5);
                let dx = *rng.choose(&drift);
                let ny = (y + dy).min(grid);
                let nx = (x + dx).clamp(0, grid);
                if (nx, ny) != (x, y) {
                    pts.push((nx, ny));
                }
            }
        } else {
            // bottom to top
            let sx = rng.int(2, grid - 1);
            pts.push((sx, grid));
            while pts.last().unwrap().1 > 0 {
                let (x, y) = *pts.last().unwrap();
                let dy = rng.int(2, 5);
                let dx = *rng.choose(&drift);
                let ny = (y - dy).max(0);
                let nx = (x + dx).clamp(0, grid);
                if (nx, ny) != (x, y) {
                    pts.push((nx, ny));
                }
            }
        }
        lines.push(pts);
    }

    let pos = |p: (i64, i64)| -> Pt {
        (s2(m + p.0 as f32 * gs), s2(m + p.1 as f32 * gs))
    };
    let mut pm = art_pixmap();

    // paper underlay opens every crossing
    let paper_p = canvas::solid(pal.paper);
    for pts in &lines {
        for w in pts.windows(2) {
            let a = pos(w[0]);
            let b = pos(w[1]);
            canvas::line(&mut pm, a.0, a.1, b.0, b.1, s2(13.0), &paper_p);
        }
    }
    // the lines
    for (li, pts) in lines.iter().enumerate() {
        let paint = canvas::solid(if li == acc_line { pal.accent } else { pal.ink });
        for w in pts.windows(2) {
            let a = pos(w[0]);
            let b = pos(w[1]);
            canvas::line(&mut pm, a.0, a.1, b.0, b.1, s2(6.5), &paint);
        }
    }

    // stations at interior points (seeded share), in insertion order
    let mut shared: Vec<((i64, i64), u32)> = Vec::new();
    for pts in &lines {
        if pts.len() < 3 {
            continue;
        }
        for p in &pts[1..pts.len() - 1] {
            if rng.f64() < 0.6 {
                if let Some(e) = shared.iter_mut().find(|e| e.0 == *p) {
                    e.1 += 1;
                } else {
                    shared.push((*p, 1));
                }
            }
        }
    }
    let ink_p = canvas::solid(pal.ink);
    for &((x, y), cnt) in &shared {
        let c = pos((x, y));
        if cnt > 1 {
            // interchange: filled disc with a paper core
            canvas::fill_circle(&mut pm, c.0, c.1, s2(7.5), &ink_p);
            canvas::fill_circle(&mut pm, c.0, c.1, s2(3.0), &paper_p);
        } else {
            // single station: papered ring
            canvas::fill_circle(&mut pm, c.0, c.1, s2(5.0), &paper_p);
            canvas::stroke_circle(&mut pm, c.0, c.1, s2(5.0), s2(3.5), &ink_p);
        }
    }
    pm
}

// -------------------------------------------------------------------- DEFS ---

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "sandpile",
        label: "ABELIAN SANDPILE - BAK TANG WIESENFELD 1987",
        families: &["rye", "sepia", "bone"],
        draw: sandpile,
    },
    EngineDef {
        name: "percolation",
        label: "SITE PERCOLATION - CRITICAL CLUSTER MAP",
        families: &["ivory", "coldblue", "salt"],
        draw: percolation,
    },
    EngineDef {
        name: "ca_rule",
        label: "ELEMENTARY CELLULAR AUTOMATON - SPACETIME PLATE",
        families: &["noir", "charcoal", "bone"],
        draw: ca_rule,
    },
    EngineDef {
        name: "langton",
        label: "LANGTON ANT COLONY - TURMITE HIGHWAYS",
        families: &["indigo", "plum"],
        draw: langton,
    },
    EngineDef {
        name: "metaballs",
        label: "METABALL FIELD - IMPLICIT ISO BANDS",
        families: &["oxblood", "carnelian", "sepia"],
        draw: metaballs,
    },
    EngineDef {
        name: "worley",
        label: "WORLEY CELLS - F2 MINUS F1 CONTOUR WEB",
        families: &["ultramarine", "glacier"],
        draw: worley,
    },
    EngineDef {
        name: "harmonics",
        label: "COMPOSITION PATTERN NETWORK - PURE FUNCTIONS",
        families: &["moss", "meadow", "verdigris"],
        draw: harmonics,
    },
    EngineDef {
        name: "constellation",
        label: "DENSITY FIELD STARS - NEAREST NEIGHBOR ASTERISMS",
        families: &["night", "abyss", "indigo"],
        draw: constellation,
    },
    EngineDef {
        name: "delaunay",
        label: "DELAUNAY MESH - ANISOTROPIC POINT DENSITY",
        families: &["forest", "moss", "verdigris"],
        draw: delaunay,
    },
    EngineDef {
        name: "stipple",
        label: "WEIGHTED VORONOI STIPPLE - LLOYD RELAXED",
        families: &["sepia", "warmgray", "rye"],
        draw: stipple,
    },
    EngineDef {
        name: "tsp",
        label: "TRAVELLING SALESMAN - GREEDY TOUR WITH 2-OPT",
        families: &["destijl", "noir"],
        draw: tsp,
    },
    EngineDef {
        name: "circuit",
        label: "CIRCUIT TRACE ROUTING - PADS AND VIAS",
        families: &["verdigris", "coldblue", "glacier"],
        draw: circuit,
    },
    EngineDef {
        name: "subway",
        label: "TRANSIT DIAGRAM - OCTILINEAR INTERCHANGES",
        families: &["destijl", "noir", "charcoal"],
        draw: subway,
    },
];

// ------------------------------------------------------------------- tests ---

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::palette;

    #[test]
    fn species_render_pass_gate_or_near() {
        for def in DEFS {
            let pal = palette(def.families[0]).unwrap();
            let mut pass = 0;
            for s in 0u64..3 {
                let mut rng = Pcg64::new(0x1000 + s, 0x2000 + s);
                let art = (def.draw)(&mut rng, pal);
                assert_eq!((art.width(), art.height()), (1200, 1200));
                let v = crate::taste::judge(&art, pal);
                if v.ok {
                    pass += 1;
                }
            }
            assert!(
                pass >= 2,
                "{} failed the taste gate on {} of 3 seeds",
                def.name,
                3 - pass
            );
        }
    }

    #[test]
    fn species_are_deterministic_and_seed_sensitive() {
        use sha2::{Digest, Sha256};
        for def in DEFS {
            let pal = palette(def.families[0]).unwrap();
            let mut a = Pcg64::new(42, 7);
            let art1 = (def.draw)(&mut a, pal);
            let mut b = Pcg64::new(42, 7);
            let art2 = (def.draw)(&mut b, pal);
            assert_eq!(art1.data(), art2.data(), "{} not deterministic", def.name);
            let mut c = Pcg64::new(43, 7);
            let art3 = (def.draw)(&mut c, pal);
            let mut ha = Sha256::new();
            ha.update(art1.data());
            let h1: String = format!("{:x}", ha.finalize());
            let mut hb = Sha256::new();
            hb.update(art3.data());
            let h3: String = format!("{:x}", hb.finalize());
            assert_ne!(h1, h3, "{} ignores its seed", def.name);
        }
    }

    #[test]
    fn defs_match_the_manifest() {
        assert_eq!(DEFS.len(), 13, "must contribute exactly 13 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def
                .name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
