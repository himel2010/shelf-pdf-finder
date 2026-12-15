//! Engines — the seeded style library. Twelve modern engines (round 3) plus
//! five legacy engines (rounds 1-2), all deterministic: every parameter is
//! drawn from the seeded PCG64 stream, code only, no AI anywhere.

use super::{art_pixmap, s2, ART, ARTSS};
use crate::palette::{gradient3, lerp, Palette, Rgb};
use crate::pcg::Pcg64;
use crate::canvas::{
    contour_levels, contour_segments, fill_circle, fill_rect, fbm, line, polyline,
    sample_bilinear, solid, solid_a, stroke_circle, stroke_quad_curve, box_blur3,
    quantile, stroke_rect,
};
use tiny_skia::Pixmap;

const TIP_BLUE: Rgb = Rgb::new(0x4E, 0x7C, 0x99);
const RIVER_GREEN: Rgb = Rgb::new(0x4E, 0x6B, 0x2E);

// --------------------------------------------------- 1. reaction diffusion ---

pub fn reaction_diffusion(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = 220usize;
    let mut u = vec![1.0f32; n * n];
    let mut v = vec![0.0f32; n * n];
    for _ in 0..rng.int(3, 7) {
        let cx = rng.int(50, n as i64 - 50) as usize;
        let cy = rng.int(50, n as i64 - 50) as usize;
        let r = rng.int(4, 11) as usize;
        for y in (cy.saturating_sub(r))..(cy + r).min(n) {
            for x in (cx.saturating_sub(r))..(cx + r).min(n) {
                let d = (x as i32 - cx as i32).pow(2) + (y as i32 - cy as i32).pow(2);
                if d <= r as i32 * r as i32 {
                    u[y * n + x] = 0.50;
                    v[y * n + x] = 0.25;
                }
            }
        }
    }
    let presets = [
        (0.030, 0.062),
        (0.055, 0.062),
        (0.026, 0.051),
        (0.037, 0.060),
        (0.014, 0.054),
    ];
    let (f, k) = presets[rng.below(5)];
    let (du, dv, dt) = (0.2097f32, 0.105f32, 1.0f32);

    let wrap = |i: i32| -> usize { (i.rem_euclid(n as i32)) as usize };
    let mut lu = vec![0.0f32; n * n];
    let mut lv = vec![0.0f32; n * n];
    for _ in 0..3000 {
        for y in 0..n {
            let (y0, y1) = (wrap(y as i32 - 1), wrap(y as i32 + 1));
            for x in 0..n {
                let (x0, x1) = (wrap(x as i32 - 1), wrap(x as i32 + 1));
                let i = y * n + x;
                lu[i] = (u[y0 * n + x] + u[y1 * n + x] + u[y * n + x0] + u[y * n + x1]) * 0.2
                    + (u[y0 * n + x0] + u[y0 * n + x1] + u[y1 * n + x0] + u[y1 * n + x1]) * 0.05
                    - u[i];
                lv[i] = (v[y0 * n + x] + v[y1 * n + x] + v[y * n + x0] + v[y * n + x1]) * 0.2
                    + (v[y0 * n + x0] + v[y0 * n + x1] + v[y1 * n + x0] + v[y1 * n + x1]) * 0.05
                    - v[i];
            }
        }
        for i in 0..n * n {
            let uvv = u[i] * v[i] * v[i];
            u[i] += dt * (du * lu[i] - uvv + f as f32 * (1.0 - u[i]));
            v[i] += dt * (dv * lv[i] + uvv - (f as f32 + k as f32) * v[i]);
        }
    }

    let mut levels = contour_levels(&u, &[0.42, 0.52, 0.60, 0.68, 0.76, 0.84, 0.92, 0.97]);
    if levels.len() < 3 {
        let mn = u.iter().cloned().fold(f32::MAX, f32::min) + 1e-3;
        let mx = u.iter().cloned().fold(f32::MIN, f32::max);
        levels = (0..6)
            .map(|i| mn + (mx - mn) * i as f32 / 5.0)
            .collect();
    }
    let mut pm = art_pixmap();
    let scale = s2(ART) / n as f32;
    for (li, level) in levels.iter().enumerate() {
        let c = if li % 2 == 0 { pal.ink } else { pal.accent };
        let lw = 1.0 + (2.4 - 1.0) * li as f32 / (levels.len().max(1) - 1) as f32;
        let segs = contour_segments(&u, n, n, *level);
        let paint = solid(c);
        for (x0, y0, x1, y1) in segs {
            line(&mut pm, x0 * scale, y0 * scale, x1 * scale, y1 * scale, s2(lw), &paint);
        }
    }
    pm
}

// ---------------------------------------------------- 2. strange attractor ---

pub fn strange_attractor(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let base = [
        (1.5, -1.8, 1.6, 0.9),
        (-1.7, 1.3, -0.6, -1.2),
        (1.7, 1.7, -0.6, -0.9),
        (1.1, -1.0, 1.4, 1.7),
        (1.6, 0.9, -1.2, 1.9),
    ];
    let (mut a, mut b, mut c, mut d) = base[rng.below(base.len())];
    a += rng.uniform(-0.08, 0.08);
    b += rng.uniform(-0.08, 0.08);
    c += rng.uniform(-0.08, 0.08);
    d += rng.uniform(-0.08, 0.08);
    let n = 500_000usize;
    let (mut x, mut y) = (0.1f64, 0.0f64);
    let mut xs = Vec::with_capacity(n);
    let mut ys = Vec::with_capacity(n);
    for _ in 0..n {
        let x1 = (a * y).sin() + c * (a * x).cos();
        let y1 = (b * x).sin() + d * (b * y).cos();
        x = x1;
        y = y1;
        xs.push(x);
        ys.push(y);
    }
    let (mnx, mxx) = (
        xs.iter().cloned().fold(f64::MAX, f64::min),
        xs.iter().cloned().fold(f64::MIN, f64::max),
    );
    let (mny, mxy) = (
        ys.iter().cloned().fold(f64::MAX, f64::min),
        ys.iter().cloned().fold(f64::MIN, f64::max),
    );
    let bins = 600usize;
    let mut hist = vec![0u32; bins * bins];
    let sx = (mxx - mnx).max(1e-9);
    let sy = (mxy - mny).max(1e-9);
    for i in 0..n {
        let bx = (((xs[i] - mnx) / sx) * bins as f64) as usize;
        let by = (((ys[i] - mny) / sy) * bins as f64) as usize;
        if bx < bins && by < bins {
            hist[by * bins + bx] += 1;
        }
    }
    let l: Vec<f32> = hist.iter().map(|h| ((*h as f64 + 1.0).ln()) as f32).collect();
    let l = box_blur3(&l, bins, bins);
    let mut r = quantile(&l, 0.9995);
    if r <= 0.0 {
        r = l.iter().cloned().fold(f32::MIN, f32::max);
    }
    let r = if r <= 0.0 { 1.0 } else { r };
    let mut pm = art_pixmap();
    let cell = ARTSS as f32 / bins as f32;
    for j in 0..bins {
        for i in 0..bins {
            let t = ((l[j * bins + i] / r).clamp(0.0, 1.0) as f64).powf(0.85);
            let c = gradient3(pal.paper, Rgb::new(0xC8, 0x83, 0x4F), pal.ink, t);
            let paint = solid(c);
            fill_rect(
                &mut pm,
                i as f32 * cell,
                j as f32 * cell,
                cell + 1.0,
                cell + 1.0,
                &paint,
            );
        }
    }
    pm
}

// --------------------------------------------------------- 3. dag network ---

pub fn dag_network(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ncol = rng.int(5, 8) as usize;
    let mut xs_v = Vec::new();
    for li in 0..ncol {
        xs_v.push(70.0 + (530.0 - 70.0) * li as f32 / (ncol - 1) as f32);
    }
    // nodes: (x, y, layer)
    let mut nodes: Vec<(f32, f32, usize)> = Vec::new();
    for (li, &x) in xs_v.iter().enumerate() {
        let cnt = if li == 0 || li == ncol - 1 {
            rng.int(2, 4)
        } else {
            rng.int(3, 5)
        } as usize;
        let base: Vec<f32> = (0..cnt)
            .map(|i| 110.0 + (490.0 - 110.0) * i as f32 / (cnt - 1) as f32)
            .collect();
        for y in base {
            nodes.push((x, y + rng.uniform_f32(-22.0, 22.0), li));
        }
    }
    let mut by_layer: Vec<Vec<usize>> = vec![Vec::new(); ncol];
    for (idx, n) in nodes.iter().enumerate() {
        by_layer[n.2].push(idx);
    }
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for (idx, n) in nodes.iter().enumerate() {
        if n.2 >= ncol - 1 {
            continue;
        }
        for _ in 0..rng.int(1, 4) {
            let tgt_layer = (n.2 + rng.int(1, 3) as usize).min(ncol - 1);
            let pool = &by_layer[tgt_layer];
            let j = pool[rng.below(pool.len())];
            if !edges.contains(&(idx, j)) {
                edges.push((idx, j));
            }
        }
    }
    // golden causal path
    let mut cur = by_layer[0][rng.below(by_layer[0].len())];
    let mut path: Vec<usize> = vec![cur];
    let mut pset: Vec<usize> = vec![cur];
    while nodes[cur].2 < ncol - 1 {
        let options: Vec<usize> = edges
            .iter()
            .filter(|e| e.0 == cur)
            .map(|e| e.1)
            .collect();
        if options.is_empty() {
            break;
        }
        cur = options[rng.below(options.len())];
        path.push(cur);
        pset.push(cur);
    }
    let pos = |i: usize| -> usize { path.iter().position(|p| *p == i).unwrap_or(usize::MAX) };

    // edges
    for &(i, j) in &edges {
        let gold = pset.contains(&i) && pset.contains(&j) && pos(j) == pos(i).saturating_add(1)
            && pos(i) != usize::MAX;
        let (x1, y1) = (nodes[i].0, nodes[i].1);
        let (x2, y2) = (nodes[j].0, nodes[j].1);
        let rad = *rng.choose(&[-1.0f32, 1.0]) * rng.uniform_f32(0.10, 0.30);
        let paint = if gold {
            solid_a(pal.accent, 1.0)
        } else {
            solid_a(pal.ink, 0.45)
        };
        let lw = if gold { 2.6 } else { 1.15 };
        stroke_quad_curve(&mut pm, s2(x1), s2(y1), s2(x2), s2(y2), rad, s2(lw), &paint);
    }
    // nodes
    for (idx, &(x, y, _)) in nodes.iter().enumerate() {
        let sz = 28.0 + 34.0 * rng.f64() as f32; // matplotlib scatter area
        let diam = sz.sqrt() * 100.0 / 72.0;
        let r = diam / 2.0;
        let gold = pset.contains(&idx);
        if gold {
            let paint = solid(pal.accent);
            fill_circle(&mut pm, s2(x), s2(y), s2(r) * 1.79, &paint);
            let paper_paint = solid(pal.paper);
            fill_circle(&mut pm, s2(x), s2(y), s2(r) * 1.30, &paper_paint);
            let ring = solid(pal.accent);
            stroke_circle(&mut pm, s2(x), s2(y), s2(r) * 1.30, s2(2.4), &ring);
        } else {
            let paper_paint = solid(pal.paper);
            fill_circle(&mut pm, s2(x), s2(y), s2(r) * 1.38, &paper_paint);
            let ring = solid(pal.ink);
            stroke_circle(&mut pm, s2(x), s2(y), s2(r) * 1.38, s2(1.3), &ring);
        }
    }
    pm
}

// -------------------------------------------------------- 4. fbm contour ---

pub fn fbm_contour(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let size = 400usize;
    let f1 = fbm(rng, size, 6, 4);
    let f2 = fbm(rng, size, 5, 3);
    let f3 = fbm(rng, size, 5, 3);
    let mut field = vec![0.0f32; size * size];
    for j in 0..size {
        for i in 0..size {
            let wx = i as f32 + 55.0 * (f2[j * size + i] - 0.5);
            let wy = j as f32 + 55.0 * (f3[j * size + i] - 0.5);
            field[j * size + i] = sample_bilinear(&f1, size, size, wx, wy);
        }
    }
    let qs: Vec<f64> = (0..13)
        .map(|i| 0.04 + (0.96 - 0.04) * i as f64 / 12.0)
        .collect();
    let levels = contour_levels(&field, &qs);
    let mut pm = art_pixmap();
    let scale = s2(ART) / size as f32;
    for (li, level) in levels.iter().enumerate() {
        let c = if li % 2 == 0 { pal.ink } else { pal.accent };
        let lw = if li % 2 == 0 { 1.6 } else { 0.7 };
        let paint = solid(c);
        for (x0, y0, x1, y1) in contour_segments(&field, size, size, *level) {
            line(
                &mut pm,
                x0 * scale,
                y0 * scale,
                x1 * scale,
                y1 * scale,
                s2(lw),
                &paint,
            );
        }
    }
    pm
}

// ---------------------------------------------------------- 5. flow field ---

pub fn flow_field(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let size = 480usize;
    // psi from a 480x160 (h,w) noise field (horizontal swell), stretched to a
    // 480x480 square — 4 stacked octaves of bilinear value noise.
    let gw = 160usize;
    let gh = 480usize;
    let mut total = vec![0.0f32; gh * gw];
    let mut amp = 1.0f32;
    let mut norm = 0.0f32;
    for o in 0..4 {
        let n = (4usize * (1usize << o)).max(3);
        let mut grid = vec![0.0f32; n * n];
        for v in grid.iter_mut() {
            *v = rng.f64() as f32;
        }
        let sx = n as f32 / gw as f32;
        let sy = n as f32 / gh as f32;
        for y in 0..gh {
            let gy = y as f32 * sy;
            let y0 = gy.floor() as usize;
            let y1 = (y0 + 1).min(n - 1);
            let fy = gy - y0 as f32;
            for x in 0..gw {
                let gx = x as f32 * sx;
                let x0 = gx.floor() as usize;
                let x1 = (x0 + 1).min(n - 1);
                let fx = gx - x0 as f32;
                let v = grid[y0 * n + x0] * (1.0 - fx) * (1.0 - fy)
                    + grid[y0 * n + x1] * fx * (1.0 - fy)
                    + grid[y1 * n + x0] * (1.0 - fx) * fy
                    + grid[y1 * n + x1] * fx * fy;
                total[y * gw + x] += amp * v;
            }
        }
        norm += amp;
        amp *= 0.5;
    }
    for v in total.iter_mut() {
        *v /= norm;
    }
    let mut psi = vec![0.0f32; size * size];
    for j in 0..size {
        for i in 0..size {
            // stretch x: 160 -> 480 (3x wider cells)
            psi[j * size + i] = total[j * gw + (i * gw / size)];
        }
    }
    // curl: central differences
    let mut vx = vec![0.0f32; size * size];
    let mut vy = vec![0.0f32; size * size];
    for j in 0..size {
        for i in 0..size {
            let ip = (i + 1).min(size - 1);
            let im = i.max(1) - 1;
            let jp = (j + 1).min(size - 1);
            let jm = j.max(1) - 1;
            vy[j * size + i] = (psi[jp * size + i] - psi[jm * size + i]) / 2.0;
            vx[j * size + i] = (psi[j * size + ip] - psi[j * size + im]) / 2.0;
        }
    }
    let mut g = 0.0f32;
    for i in 0..size * size {
        g = g.max(vx[i].abs()).max(vy[i].abs());
    }
    let g = g.max(1e-12);
    for i in 0..size * size {
        vx[i] = vx[i] / g * 1.15;
        vy[i] = vy[i] / g * 1.15;
    }
    let u0 = 1.30f32;
    let npart = 900usize;
    let steps = 460usize;
    let dt = 0.8f32;
    let mut px = vec![0.0f32; npart];
    let mut py = vec![0.0f32; npart];
    let mut alive = vec![true; npart];
    // trajectories: stored as steps of (x, y) with sentinel for gaps
    let mut traj: Vec<Vec<(f32, f32)>> = vec![Vec::new(); npart];
    for p in 0..npart {
        px[p] = rng.uniform_f32(5.0, size as f32 - 5.0);
        py[p] = rng.uniform_f32(5.0, size as f32 - 5.0);
    }
    for _ in 0..steps {
        for p in 0..npart {
            if !alive[p] {
                continue;
            }
            let vxp = sample_bilinear(&vx, size, size, px[p], py[p]) + u0;
            let vyp = sample_bilinear(&vy, size, size, px[p], py[p]);
            px[p] += vxp * dt;
            py[p] += vyp * dt;
            if px[p] > 2.0 && px[p] < size as f32 - 2.0 && py[p] > 2.0 && py[p] < size as f32 - 2.0 {
                traj[p].push((px[p], py[p]));
            } else {
                alive[p] = false;
            }
        }
    }
    let accent_set: std::collections::HashSet<usize> =
        rng.sample_indices(npart, npart / 5).into_iter().collect();
    let sc = ART / size as f32;
    let mut pm = art_pixmap();
    for p in 0..npart {
        if traj[p].len() < 8 {
            continue;
        }
        let pts: Vec<(f32, f32)> = traj[p]
            .iter()
            .map(|(x, y)| (s2(x * sc), s2(y * sc)))
            .collect();
        let paint = if accent_set.contains(&p) {
            solid_a(pal.accent, 0.6)
        } else {
            solid_a(pal.ink, 0.6)
        };
        polyline(&mut pm, &pts, s2(1.45), &paint);
    }
    pm
}

// ------------------------------------------------------------ 6. hilbert ---

pub fn hilbert(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    // The curve itself is fully deterministic (a fixed figure); the seed
    // places the accent band along it, so every book gets its own take.
    let (t0, t1) = (rng.f64(), rng.f64());
    // L-system: A -> -BF+AFA+FB-, B -> +AF-BFB-FA+
    let mut s = "A".to_string();
    for _ in 0..6 {
        let mut next = String::with_capacity(s.len() * 11);
        for ch in s.chars() {
            match ch {
                'A' => next.push_str("-BF+AFA+FB-"),
                'B' => next.push_str("+AF-BFB-FA+"),
                _ => next.push(ch),
            }
        }
        s = next;
    }
    let mut x = 0i64;
    let mut y = 0i64;
    let mut d = 0usize;
    let dirs = [(0i64, 1i64), (1, 0), (0, -1), (-1, 0)];
    let mut pts: Vec<(f32, f32)> = vec![(0.0, 0.0)];
    for ch in s.chars() {
        match ch {
            'F' => {
                x += dirs[d].0;
                y += dirs[d].1;
                pts.push((x as f32, y as f32));
            }
            '+' => d = (d + 1) % 4,
            '-' => d = (d + 3) % 4,
            _ => {}
        }
    }
    let (mnx, mny) = (
        pts.iter().map(|p| p.0).fold(f32::MAX, f32::min),
        pts.iter().map(|p| p.1).fold(f32::MAX, f32::min),
    );
    let m = (pts.iter().map(|p| p.0 - mnx).fold(f32::MIN, f32::max))
        .max(pts.iter().map(|p| p.1 - mny).fold(f32::MIN, f32::max));
    let m = if m <= 0.0 { 1.0 } else { m };
    let span = ARTSS as f32 - 160.0;
    let pts: Vec<(f32, f32)> = pts
        .iter()
        .map(|p| (80.0 + (p.0 - mnx) * span / m, 80.0 + (p.1 - mny) * span / m))
        .collect();
    let mut pm = art_pixmap();
    let nseg = pts.len() - 1;
    // seeded accent band: starts in 10..75% of the curve, spans 2..12%
    let band0 = 0.10 + 0.65 * t0;
    let band_len = 0.02 + 0.10 * t1;
    let bm0 = (nseg as f64 * band0) as usize;
    let bm1 = ((nseg as f64 * (band0 + band_len)) as usize).min(nseg - 1);
    for i in 0..nseg {
        let c = if (bm0..=bm1).contains(&i) { pal.accent } else { pal.ink };
        let w = (4.0 + 2.4 * (i as f32 * 0.011).sin()).max(3.0);
        let paint = solid(c);
        line(
            &mut pm,
            pts[i].0,
            pts[i].1,
            pts[i + 1].0,
            pts[i + 1].1,
            w,
            &paint,
        );
    }
    pm
}

// ---------------------------------------------------------------- 7. dla ---

pub fn dla(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = 520usize;
    let c = (n / 2) as f64;
    let mut g = vec![false; n * n];
    let mut order = vec![0i32; n * n];
    let seed_pts = [(0i64, 0i64), (0, -1), (0, 1), (-1, 0), (1, 0)];
    let mut count = 0i32;
    for &(dx, dy) in &seed_pts {
        let (x, y) = ((n / 2) as i64 + dx, (n / 2) as i64 + dy);
        if x >= 0 && y >= 0 && (x as usize) < n && (y as usize) < n {
            g[y as usize * n + x as usize] = true;
            count += 1;
            order[y as usize * n + x as usize] = count;
        }
    }
    let target = 6400i32;
    let m = 1600usize;
    let mut r = 3.0f64;
    let mut wx = vec![0i64; m];
    let mut wy = vec![0i64; m];
    // spawn one walker on a ring just outside the current aggregate radius
    fn spawn_one(rng: &mut Pcg64, r: f64, c: f64, n: usize) -> (i64, i64) {
        let ang = rng.uniform(0.0, std::f64::consts::TAU);
        let rad = r + 26.0 + rng.uniform(0.0, 6.0);
        let x = (c + rad * ang.cos()).clamp(2.0, n as f64 - 3.0);
        let y = (c + rad * ang.sin()).clamp(2.0, n as f64 - 3.0);
        (x as i64, y as i64)
    }
    for i in 0..m {
        let (x, y) = spawn_one(rng, r, c, n);
        wx[i] = x;
        wy[i] = y;
    }
    let dxs = [0i64, 0, 1, -1];
    let dys = [1i64, -1, 0, 0];
    for _ in 0..5000 {
        if count >= target {
            break;
        }
        for w in 0..m {
            let mv = rng.below(4);
            wx[w] = (wx[w] + dxs[mv]).clamp(1, n as i64 - 2);
            wy[w] = (wy[w] + dys[mv]).clamp(1, n as i64 - 2);
            let (x, y) = (wx[w] as usize, wy[w] as usize);
            let stuck = g[(y + 1) * n + x]
                || g[(y - 1) * n + x]
                || g[y * n + x + 1]
                || g[y * n + x - 1];
            if stuck {
                if !g[y * n + x] {
                    count += 1;
                    order[y * n + x] = count;
                    g[y * n + x] = true;
                }
                // stuck walkers respawn outside the aggregate (as in the
                // reference vectorised model)
                let rr = ((wx[w] as f64 - c).hypot(wy[w] as f64 - c)).max(r);
                r = rr + 2.0;
                let (sx, sy) = spawn_one(rng, r, c, n);
                wx[w] = sx;
                wy[w] = sy;
                continue;
            }
            let dist = (wx[w] as f64 - c).hypot(wy[w] as f64 - c);
            if dist > r + 70.0 {
                let (sx, sy) = spawn_one(rng, r, c, n);
                wx[w] = sx;
                wy[w] = sy;
            }
        }
    }
    // collect + draw
    let mut pts: Vec<(f32, f32, f32)> = Vec::new(); // x, y, t
    for y in 0..n {
        for x in 0..n {
            if g[y * n + x] {
                pts.push((x as f32, y as f32, order[y * n + x] as f32 / count.max(1) as f32));
            }
        }
    }
    if pts.is_empty() {
        return art_pixmap();
    }
    let mnx = pts.iter().map(|p| p.0).fold(f32::MAX, f32::min) - 6.0;
    let mxx = pts.iter().map(|p| p.0).fold(f32::MIN, f32::max) + 6.0;
    let mny = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min) - 6.0;
    let mxy = pts.iter().map(|p| p.1).fold(f32::MIN, f32::max) + 6.0;
    let span = (mxx - mnx).max(mxy - mny).max(1.0);
    let mut pm = art_pixmap();
    let side = 2.7; // scatter marker s=3.8 pt^2 at dpi 100
    for band in 0..5usize {
        let hi = if band == 4 {
            1.1
        } else {
            (band + 1) as f32 / 5.0
        };
        let c = lerp(pal.ink, TIP_BLUE, band as f64 / 4.0);
        let paint = solid(c);
        for &(x, y, t) in &pts {
            if t >= band as f32 / 5.0 && t < hi {
                let px = (x - mnx) / span * ARTSS as f32;
                let py = (y - mny) / span * ARTSS as f32;
                fill_rect(&mut pm, px, py, s2(side), s2(side), &paint);
            }
        }
    }
    pm
}

// ------------------------------------------------------------- 8. physarum ---

pub fn physarum(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = 380usize;
    let mut field = vec![0.0f32; n * n];
    let na = 2400usize;
    let mut ang = vec![0.0f32; na];
    let mut px = vec![0.0f32; na];
    let mut py = vec![0.0f32; na];
    for i in 0..na {
        ang[i] = rng.uniform(0.0, std::f64::consts::TAU) as f32;
        px[i] = rng.uniform_f32(10.0, n as f32 - 10.0);
        py[i] = rng.uniform_f32(10.0, n as f32 - 10.0);
    }
    let (so, sa, ra, speed, dep) = (9.0f32, 0.42f32, 0.62f32, 1.15f32, 0.72f32);
    let wrap = |i: i32| -> usize { (i.rem_euclid(n as i32)) as usize };

    for _ in 0..330 {
        for i in 0..na {
            let amid = sample_bilinear(
                &field, n, n,
                px[i] + so * ang[i].cos(),
                py[i] + so * ang[i].sin(),
            );
            let al = sample_bilinear(
                &field, n, n,
                px[i] + so * (ang[i] - sa).cos(),
                py[i] + so * (ang[i] - sa).sin(),
            );
            let ar = sample_bilinear(
                &field, n, n,
                px[i] + so * (ang[i] + sa).cos(),
                py[i] + so * (ang[i] + sa).sin(),
            );
            let mut turn = 0.0f32;
            if amid > al {
                turn += ra;
            }
            if amid > ar {
                turn += ra;
            }
            if al > amid {
                turn -= ra;
            }
            if ar > amid {
                turn -= ra;
            }
            ang[i] += turn + rng.uniform_f32(-0.08, 0.08);
            px[i] += speed * ang[i].cos();
            py[i] += speed * ang[i].sin();
            if px[i] < 5.0 || px[i] > n as f32 - 6.0 || py[i] < 5.0 || py[i] > n as f32 - 6.0 {
                let bx = (n as f32 / 2.0 - px[i]).atan2(n as f32 / 2.0 - py[i]);
                ang[i] = std::f32::consts::PI + bx + rng.uniform_f32(-0.5, 0.5);
                px[i] = px[i].clamp(6.0, n as f32 - 7.0);
                py[i] = py[i].clamp(6.0, n as f32 - 7.0);
            }
            let ix = (px[i] as i64).clamp(0, n as i64 - 1) as usize;
            let iy = (py[i] as i64).clamp(0, n as i64 - 1) as usize;
            field[iy * n + ix] += dep;
        }
        // wrap-around box blur (9-tap) + decay, mirroring np.roll semantics
        let mut tmp = field.clone();
        for y in 0..n {
            for x in 0..n {
                let (y0, y1) = (wrap(y as i32 - 1), wrap(y as i32 + 1));
                let (x0, x1) = (wrap(x as i32 - 1), wrap(x as i32 + 1));
                let v = field[y * n + x]
                    + (field[y0 * n + x] + field[y1 * n + x] + field[y * n + x0]
                        + field[y * n + x1])
                        * 0.125
                    + (field[y0 * n + x0] + field[y0 * n + x1] + field[y1 * n + x0]
                        + field[y1 * n + x1])
                        * 0.125;
                tmp[y * n + x] = v * 0.5;
            }
        }
        for v in tmp.iter_mut() {
            *v *= 0.955;
        }
        field = tmp;
    }
    let l: Vec<f32> = field.iter().map(|f| ((f + 1.0).ln()) as f32).collect();
    let mut levels = contour_levels(
        &l,
        &[0.30, 0.50, 0.62, 0.72, 0.80, 0.87, 0.93, 0.97],
    );
    if levels.len() < 3 {
        let mn = l.iter().cloned().fold(f32::MAX, f32::min);
        let mx = l.iter().cloned().fold(f32::MIN, f32::max);
        levels = (0..6).map(|i| mn + (mx - mn) * i as f32 / 5.0).collect();
    }
    let mut pm = art_pixmap();
    let scale = s2(ART) / n as f32;
    for (li, level) in levels.iter().enumerate() {
        let c = if li % 2 == 0 { pal.ink } else { pal.accent };
        let lw = 0.7 + (2.0 - 0.7) * li as f32 / (levels.len().max(1) - 1) as f32;
        let paint = solid(c);
        for (x0, y0, x1, y1) in contour_segments(&l, n, n, *level) {
            line(
                &mut pm,
                x0 * scale,
                y0 * scale,
                x1 * scale,
                y1 * scale,
                s2(lw),
                &paint,
            );
        }
    }
    pm
}

// --------------------------------------------------------- 9. harmonograph ---

// 6.28 below is a deliberate parameter ported verbatim from the Python
// reference — replacing it with TAU would change every harmonograph cover.
#[allow(clippy::approx_constant)]
pub fn harmonograph(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = 90_000usize;
    let t_max = 56.0 * std::f64::consts::PI;

    let comp = |rng: &mut Pcg64| -> Box<dyn Fn(f64) -> f64> {
        let f1 = rng.int(2, 6) as f64;
        let f2 = f1 + rng.int(1, 4) as f64 + rng.uniform(-0.012, 0.012);
        let (a1, a2) = (rng.uniform(0.55, 1.0), rng.uniform(0.25, 0.6));
        let (p1, p2) = (rng.uniform(0.0, 6.28), rng.uniform(0.0, 6.28));
        let (d1, d2) = (rng.uniform(0.0006, 0.0022), rng.uniform(0.0006, 0.0022));
        Box::new(move |t: f64| -> f64 {
            a1 * (f1 * t + p1).sin() * (-d1 * t).exp()
                + a2 * (f2 * t + p2).sin() * (-d2 * t).exp()
        })
    };
    let fx = comp(rng);
    let fy = comp(rng);

    let mut pts1 = Vec::with_capacity(n);
    let mut pts2 = Vec::with_capacity(n);
    let mut peak = 1e-9f64;
    for i in 0..n {
        let t = t_max * i as f64 / (n - 1) as f64;
        let (x, y) = (fx(t), fy(t));
        peak = peak.max(x.abs()).max(y.abs());
        pts1.push((x, y));
        let (x2, y2) = (fx(t * 1.0009 + 1.3), fy(t * 1.0009 + 0.4));
        peak = peak.max(x2.abs()).max(y2.abs());
        pts2.push((x2, y2));
    }
    let s = 250.0 / peak;
    let mut pm = art_pixmap();
    let p1: Vec<(f32, f32)> = pts1
        .iter()
        .map(|(x, y)| (s2(300.0 + *x as f32 * s as f32), s2(300.0 + *y as f32 * s as f32)))
        .collect();
    let p2: Vec<(f32, f32)> = pts2
        .iter()
        .map(|(x, y)| (s2(300.0 + *x as f32 * s as f32), s2(300.0 + *y as f32 * s as f32)))
        .collect();
    let ink = solid_a(pal.ink, 0.95);
    let accent = solid_a(pal.accent, 0.55);
    polyline(&mut pm, &p1, s2(0.55), &ink);
    polyline(&mut pm, &p2, s2(0.38), &accent);
    pm
}

// ------------------------------------------------------ 10. circle packing ---

pub fn circle_packing(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let s = ARTSS as f32;
    let mut pm = art_pixmap();
    let nn = 700usize;
    let mut kx: Vec<f32> = Vec::new();
    let mut ky: Vec<f32> = Vec::new();
    let mut kr: Vec<f32> = Vec::new();
    for _ in 0..nn {
        let r = (6.0 + rng.f64().powf(2.4) * 100.0) as f32;
        let cx = rng.uniform_f32(40.0, s - 40.0);
        let cy = rng.uniform_f32(40.0, s - 40.0);
        let mut clash = false;
        for j in 0..kx.len() {
            let dx = cx - kx[j];
            let dy = cy - ky[j];
            if dx * dx + dy * dy < (r + kr[j]) * (r + kr[j]) * 1.01 {
                clash = true;
                break;
            }
        }
        if clash {
            continue;
        }
        if !(40.0 + r < cx && cx < s - 40.0 - r && 40.0 + r < cy && cy < s - 40.0 - r) {
            continue;
        }
        kx.push(cx);
        ky.push(cy);
        kr.push(r);
    }
    // draw largest first
    let mut order: Vec<usize> = (0..kr.len()).collect();
    order.sort_by(|&a, &b| kr[b].partial_cmp(&kr[a]).unwrap_or(std::cmp::Ordering::Equal));
    let ink_paint = solid(pal.ink);
    for (j, &i) in order.iter().enumerate() {
        let r = kr[i];
        let fill = rng.f64() < 0.26;
        if fill {
            let accent_paint = solid(pal.accent);
            fill_circle(&mut pm, kx[i], ky[i], r, &accent_paint);
            stroke_circle(&mut pm, kx[i], ky[i], r, 3.0, &ink_paint);
        } else {
            stroke_circle(&mut pm, kx[i], ky[i], r, 3.0, &ink_paint);
        }
        if j < 5 {
            for f in [0.62, 0.34] {
                stroke_circle(&mut pm, kx[i], ky[i], r * f, 2.0, &ink_paint);
            }
        }
    }
    pm
}

// --------------------------------------------------------- 11. type river ---

pub fn type_river(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let s = ARTSS as f32;
    let mut pm = art_pixmap();
    let greens = [pal.ink, pal.accent, RIVER_GREEN];
    let cum = [0.55, 0.85, 1.0];
    let mut y = 96.0f32;
    let mut row_i = 0usize;
    let mut stanza_next = rng.int(4, 9) as usize;
    while y < s - 70.0 {
        if row_i == stanza_next {
            y += 44.0;
            stanza_next = row_i + rng.int(4, 9) as usize;
        }
        let nwords = rng.int(2, 8) as usize;
        let words: Vec<f32> = (0..nwords).map(|_| (rng.int(2, 13) as f32) * 22.0 + 16.0).collect();
        let total: f32 = words.iter().sum::<f32>() + 34.0 * (words.len() as f32 - 1.0);
        let align = row_i % 3;
        let x = if align == 0 {
            90.0 + rng.uniform_f32(0.0, 60.0)
        } else if align == 1 {
            (s - total) / 2.0 + rng.uniform_f32(-40.0, 40.0)
        } else {
            s - 90.0 - total - rng.uniform_f32(0.0, 60.0)
        };
        let mut x = x.max(60.0);
        for w in &words {
            if x + w > s - 60.0 {
                break;
            }
            let pick = rng.weighted(&cum);
            let paint = solid(greens[pick]);
            crate::canvas::fill_rounded_rect(&mut pm, x, y, *w, 30.0, 7.0, &paint);
            if rng.f64() < 0.12 {
                let ul = solid(pal.accent);
                crate::canvas::fill_rounded_rect(&mut pm, x, y + 34.0, *w, 3.0, 2.0, &ul);
            }
            x += w + 34.0;
        }
        if rng.f64() < 0.16 {
            let dot = solid(pal.accent);
            fill_circle(&mut pm, 68.0, y + 16.0, 8.0, &dot);
        }
        y += 48.0;
        row_i += 1;
    }
    pm
}

// ----------------------------------------------- 12. recursive subdivision ---

pub fn recursive_subdivision(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let s = ARTSS as f32;
    let m = 40.0f32;
    let mut pm = art_pixmap();
    let fills = [
        Rgb::new(0xB0, 0x34, 0x2B),
        Rgb::new(0xD9, 0xA9, 0x3B),
        Rgb::new(0x2C, 0x4E, 0x8A),
    ];
    let cum = [0.42, 0.77, 1.0];

    fn split(
        pm: &mut Pixmap,
        rng: &mut Pcg64,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        depth: u32,
        pal: &Palette,
        fills: [Rgb; 3],
        cum: [f64; 3],
    ) {
        let (w, h) = (x1 - x0, y1 - y0);
        if depth >= 6 || (w < 235.0 && h < 235.0) || rng.f64() < 0.15 {
            if rng.f64() < 0.30 {
                let col = fills[rng.weighted(&cum)];
                let paint = solid(col);
                fill_rect(pm, x0, y0, w, h, &paint);
            }
            let paint = solid(pal.ink);
            stroke_rect(pm, x0, y0, w, h, 13.0, &paint);
            return;
        }
        let q = (*rng.choose(&[0.36, 0.5, 0.62]) + rng.uniform(-0.04, 0.04)) as f32;
        if w >= h {
            let xm = x0 + w * q;
            split(pm, rng, x0, y0, xm, y1, depth + 1, pal, fills, cum);
            split(pm, rng, xm, y0, x1, y1, depth + 1, pal, fills, cum);
        } else {
            let ym = y0 + h * q;
            split(pm, rng, x0, y0, x1, ym, depth + 1, pal, fills, cum);
            split(pm, rng, x0, ym, x1, y1, depth + 1, pal, fills, cum);
        }
    }

    split(&mut pm, rng, m, m, s - m, s - m, 0, pal, fills, cum);
    let paint = solid(pal.ink);
    stroke_rect(&mut pm, m - 7.0, m - 7.0, s - 2.0 * m + 14.0, s - 2.0 * m + 14.0, 13.0, &paint);
    pm
}
