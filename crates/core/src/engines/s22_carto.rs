//! FAMILY: carto — CARTOGRAPHY & TERRITORY
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * the plate is a territory: coastlines, contours, grids and survey
//!     furniture span edge to edge; the figure claims the whole plate
//!   * blue-line survey aesthetic — engraving + contour, hairline
//!     graticules, double neatlines, hachures, dashed seams
//!   * hierarchy of stroke weights: heavy figure line (2.5–3.5), working
//!     lines (1–1.6), hairline furniture (0.8–1.0, translucent muted)
//!   * ONE accent moment per plate (a route, a marked parcel, a beacon)
//!   * earthy chart palettes — sepia / rye / moss / glacier inks on paper
//!
//! Every engine is a DISTINCT algorithm and draws all seeded variation
//! from the Pcg64 stream, so different books get different territories.

use crate::canvas::{fill_circle, line, polyline, solid, solid_a, stroke_circle,
    fill_rect, stroke_rect, quad_edge_points,
    blit_coverage, sample_bilinear, fbm, contour_segments, quantile, contour_levels};
use crate::palette::{lerp, Palette};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2};
use tiny_skia::Pixmap;

// const FAMILY: &str = "carto";
// const FAMILY_LABEL: &str = "CARTOGRAPHY & TERRITORY";

pub static DEFS: &[EngineDef] = &[
        EngineDef {
            name: "carto_island_survey",
            label: "ISLAND SURVEY - COAST CONTOURS",
            families: &["sepia", "rye", "bone"],
            draw: island_survey,
        },
        EngineDef {
            name: "carto_archipelago",
            label: "ARCHIPELAGO - ATOLL CHAIN",
            families: &["glacier", "salt", "ice"],
            draw: archipelago,
        },
        EngineDef {
            name: "carto_city_plan",
            label: "CITY BLOCKS - STREET HIERARCHY",
            families: &["warmgray", "bone", "ivory"],
            draw: city_plan,
        },
        EngineDef {
            name: "carto_road_map",
            label: "ROAD NETWORK - GRADE INTERCHANGE",
            families: &["rye", "sepia", "warmgray"],
            draw: road_map,
        },
        EngineDef {
            name: "carto_river_basin",
            label: "RIVER BASIN - TRIBUTARY TREE",
            families: &["sepia", "moss", "forest"],
            draw: river_basin,
        },
        EngineDef {
            name: "carto_topo",
            label: "TOPOGRAPHIC SHEET - INDEX CONTOURS",
            families: &["rye", "sepia", "moss"],
            draw: topo,
        },
        EngineDef {
            name: "carto_cadastral",
            label: "CADASTRAL PLAT - PARCEL LINES",
            families: &["ivory", "bone", "warmgray"],
            draw: cadastral,
        },
        EngineDef {
            name: "carto_nautical",
            label: "NAUTICAL CHART - SOUNDING FIELD",
            families: &["salt", "glacier", "ice"],
            draw: nautical,
        },
        EngineDef {
            name: "carto_flight",
            label: "FLIGHT MAP - GREAT CIRCLE HUB",
            families: &["ultramarine", "indigo", "salt"],
            draw: flight,
        },
        EngineDef {
            name: "carto_metro",
            label: "METRO MAP - OCTILINEAR LINES",
            families: &["destijl", "noir", "ivory"],
            draw: metro,
        },
        EngineDef {
            name: "carto_borders",
            label: "TERRITORY SHARDS - VORONOI STATES",
            families: &["oxblood", "sepia", "plum"],
            draw: borders,
        },
        EngineDef {
            name: "carto_trail",
            label: "TRAIL PROFILE - ELEVATION SWEEP",
            families: &["moss", "forest", "sepia"],
            draw: trail,
        },
        EngineDef {
            name: "carto_dune_map",
            label: "DUNE ATLAS - MIGRATION ARROWS",
            families: &["rye", "sepia", "ivory"],
            draw: dune_map,
        },
        EngineDef {
            name: "carto_glacier_map",
            label: "GLACIER RETREAT - MORAINES",
            families: &["ice", "glacier", "salt"],
            draw: glacier_map,
        },
        EngineDef {
            name: "carto_antique",
            label: "ANTIQUE PLATE - RHUMB LINES",
            families: &["sepia", "ivory", "rye"],
            draw: antique,
        },
        EngineDef {
            name: "carto_urban_heat",
            label: "URBAN HEAT - ISO TONES",
            families: &["carnelian", "oxblood", "sepia"],
            draw: urban_heat,
        },
        EngineDef {
            name: "carto_cadastral_grid",
            label: "LAND OFFICE - SECTION GRID",
            families: &["bone", "ivory", "warmgray"],
            draw: cadastral_grid,
        },
        EngineDef {
            name: "carto_volcano",
            label: "VOLCANO MAP - HAZARD ZONES",
            families: &["charcoal", "carnelian", "oxblood"],
            draw: volcano,
        },
        EngineDef {
            name: "carto_ocean_floor",
            label: "BATHYMETRY - ABYSSAL PLAIN",
            families: &["abyss", "night", "indigo"],
            draw: ocean_floor,
        },
        EngineDef {
            name: "carto_border_fort",
            label: "FORTIFICATION PLAN - BASTION TRACE",
            families: &["sepia", "oxblood", "warmgray"],
            draw: border_fort,
        },
        EngineDef {
            name: "carto_pirate",
            label: "TREASURE MAP - DASH ROUTE",
            families: &["rye", "sepia", "carnelian"],
            draw: pirate,
        },
        EngineDef {
            name: "carto_shore",
            label: "SHORELINE STUDY - EROSION ARCS",
            families: &["ice", "salt", "glacier"],
            draw: shore,
        },
        EngineDef {
            name: "carto_lighthouse",
            label: "LIGHT SWEEP - BEAM RANGES",
            families: &["night", "abyss", "ultramarine"],
            draw: lighthouse,
        },
        EngineDef {
            name: "carto_survey",
            label: "TRIANGULATION NET - TRIG POINTS",
            families: &["noir", "bone", "salt"],
            draw: survey,
        },
        EngineDef {
            name: "carto_moon",
            label: "SELENOGRAPHY - CRATER FIELDS",
            families: &["bone", "ivory", "charcoal"],
            draw: moon,
        },
];

// ===========================================================================
// shared helpers — logical coordinates are 0..600, scaled by s2() on draw
// ===========================================================================

const TAU: f32 = std::f32::consts::TAU;

fn sp(pts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect()
}

/// Closed polygon: polyline + first point.
fn closed(pm: &mut Pixmap, pts: &[(f32, f32)], w: f32, paint: &tiny_skia::Paint) {
    let mut v = sp(pts);
    if let Some(f) = v.first().copied() {
        v.push(f);
    }
    polyline(pm, &v, s2(w), paint);
}

/// Dashed polyline over logical coordinates (dash/gap in logical units).
fn dashed_polyline(
    pm: &mut Pixmap,
    pts: &[(f32, f32)],
    w: f32,
    paint: &tiny_skia::Paint,
    dash: f32,
    gap: f32,
) {
    if pts.len() < 2 {
        return;
    }
    let w = s2(w);
    let dash = s2(dash).max(2.0);
    let gap = s2(gap).max(2.0);
    let scaled = sp(pts);
    let mut on = true;
    let mut pen = 0.0f32;
    let mut cur = scaled[0];
    for &tgt in &scaled[1..] {
        let dx = tgt.0 - cur.0;
        let dy = tgt.1 - cur.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-6 {
            continue;
        }
        let ux = dx / len;
        let uy = dy / len;
        let mut pos = 0.0f32;
        while pos < len {
            let unit = if on { dash } else { gap };
            let step = (unit - pen).min(len - pos).max(0.5);
            let p0 = (cur.0 + ux * pos, cur.1 + uy * pos);
            let p1 = (cur.0 + ux * (pos + step), cur.1 + uy * (pos + step));
            if on {
                line(pm, p0.0, p0.1, p1.0, p1.1, w, paint);
            }
            pos += step;
            pen += step;
            if pen >= unit - 0.25 {
                on = !on;
                pen = 0.0;
            }
        }
        cur = tgt;
    }
}

/// Points along a circular arc (logical coords).
fn arc_pts(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, n: usize) -> Vec<(f32, f32)> {
    let n = n.max(2);
    let mut v = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        v.push((cx + r * a.cos(), cy + r * a.sin()));
    }
    v
}

/// Irregular closed radial blob (logical coords). `wobble` in 0..0.5.
fn blob(rng: &mut Pcg64, cx: f32, cy: f32, rx: f32, ry: f32, wobble: f32, n: usize) -> Vec<(f32, f32)> {
    let n = n.max(5);
    let phase = rng.f64() as f32 * TAU;
    let mut rads = Vec::with_capacity(n);
    for _ in 0..n {
        rads.push(rng.uniform_f32(1.0 - wobble, 1.0 + wobble));
    }
    let mut sm = vec![0f32; n];
    for i in 0..n {
        let a = rads[(i + n - 1) % n];
        let b = rads[i];
        let c = rads[(i + 1) % n];
        sm[i] = (a + 2.0 * b + c) / 4.0;
    }
    (0..n)
        .map(|i| {
            let a = phase + i as f32 / n as f32 * TAU;
            (cx + rx * a.cos() * sm[i], cy + ry * a.sin() * sm[i])
        })
        .collect()
}

/// Perpendicular hachure ticks along a polyline, oriented away from
/// (refx, refy). spacing/len/w in logical units.
fn hachure_ticks(
    pm: &mut Pixmap,
    pts: &[(f32, f32)],
    refx: f32,
    refy: f32,
    spacing: f32,
    len: f32,
    w: f32,
    paint: &tiny_skia::Paint,
) {
    if pts.len() < 2 {
        return;
    }
    let spacing = s2(spacing).max(4.0);
    let len = s2(len);
    let w = s2(w);
    let mut dist = spacing; // force a tick right away
    for i in 1..pts.len() {
        let (x0, y0) = (s2(pts[i - 1].0), s2(pts[i - 1].1));
        let (x1, y1) = (s2(pts[i].0), s2(pts[i].1));
        let dx = x1 - x0;
        let dy = y1 - y0;
        let l = (dx * dx + dy * dy).sqrt();
        if l < 1e-6 {
            continue;
        }
        let ux = dx / l;
        let uy = dy / l;
        let mut pos = 0.0f32;
        while pos < l {
            let step = (spacing - dist).min(l - pos);
            pos += step;
            dist += step;
            if dist >= spacing - 0.25 {
                dist = 0.0;
                let px = x0 + ux * pos;
                let py = y0 + uy * pos;
                let mut nx = -uy;
                let mut ny = ux;
                let rx = px - s2(refx);
                let ry = py - s2(refy);
                if nx * rx + ny * ry < 0.0 {
                    nx = -nx;
                    ny = -ny;
                }
                line(pm, px, py, px + nx * len, py + ny * len, w, paint);
            }
        }
    }
}

/// Double neatline (the survey plate border).
fn frame2(pm: &mut Pixmap, p_out: &tiny_skia::Paint, p_in: &tiny_skia::Paint) {
    stroke_rect(pm, s2(34.0), s2(34.0), s2(532.0), s2(532.0), s2(1.4), p_out);
    stroke_rect(pm, s2(40.0), s2(40.0), s2(520.0), s2(520.0), s2(0.7), p_in);
}

/// Faint graticule inside the neatline.
fn graticule(pm: &mut Pixmap, nv: usize, nh: usize, paint: &tiny_skia::Paint) {
    let nv = nv.max(1);
    let nh = nh.max(1);
    for i in 1..nv {
        let x = 34.0 + 532.0 * i as f32 / nv as f32;
        line(pm, s2(x), s2(34.0), s2(x), s2(566.0), 1.2, paint);
    }
    for j in 1..nh {
        let y = 34.0 + 532.0 * j as f32 / nh as f32;
        line(pm, s2(34.0), s2(y), s2(566.0), s2(y), 1.2, paint);
    }
}

/// Convex hull (monotone chain); input need not be sorted.
fn hull(pts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut p = pts.to_vec();
    if p.len() < 3 {
        return p;
    }
    p.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    });
    let cross = |o: (f32, f32), a: (f32, f32), b: (f32, f32)| -> f32 {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut lower: Vec<(f32, f32)> = Vec::new();
    for &q in &p {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<(f32, f32)> = Vec::new();
    for &q in p.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

// ===========================================================================
// 1. ISLAND SURVEY — closed coast contours with hachured shoals
// ===========================================================================

fn island_survey(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 200usize;
    let noise = fbm(rng, n, 5, 3);
    let cx = rng.uniform_f32(255.0, 345.0);
    let cy = rng.uniform_f32(250.0, 340.0);
    let rad = rng.uniform_f32(150.0, 205.0);
    let squash = rng.uniform_f32(0.75, 1.15);
    let mut h = vec![0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let gx = x as f32 * 600.0 / (n - 1) as f32;
            let gy = y as f32 * 600.0 / (n - 1) as f32;
            let dx = (gx - cx) / rad;
            let dy = (gy - cy) / (rad * squash);
            let d2 = dx * dx + dy * dy;
            let fall = (-2.2 * d2).exp();
            h[y * n + x] = fall * (0.45 + 0.75 * noise[y * n + x]);
        }
    }
    let k = 600.0 / (n - 1) as f32;
    let faint = solid_a(pal.muted, 0.30);
    graticule(&mut pm, 5, 5, &faint);
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // shoal contours (dashed feel by skipping segments)
    for &q in &[0.34f64, 0.46] {
        let lv = quantile(&h, q);
        let segs = contour_segments(&h, n, n, lv);
        let paint = solid_a(pal.muted, 0.75);
        for (i, s) in segs.iter().enumerate() {
            if i % 3 == 2 {
                continue;
            }
            line(
                &mut pm,
                s2(s.0 * k),
                s2(s.1 * k),
                s2(s.2 * k),
                s2(s.3 * k),
                s2(0.9),
                &paint,
            );
        }
    }
    // coast + inner contours
    let coast = quantile(&h, 0.60);
    let coast_segs = contour_segments(&h, n, n, coast);
    let coast_paint = solid(pal.ink);
    for s in &coast_segs {
        line(
            &mut pm,
            s2(s.0 * k),
            s2(s.1 * k),
            s2(s.2 * k),
            s2(s.3 * k),
            s2(2.6),
            &coast_paint,
        );
    }
    let in_specs: [(f64, f32, f64); 3] = [(0.71, 1.1, 0.35), (0.79, 0.95, 0.5), (0.87, 0.85, 0.62)];
    for &(q, w, t) in &in_specs {
        let lv = quantile(&h, q);
        if lv <= coast {
            continue;
        }
        let segs = contour_segments(&h, n, n, lv);
        let paint = solid(lerp(pal.ink, pal.muted, t));
        for s in &segs {
            line(
                &mut pm,
                s2(s.0 * k),
                s2(s.1 * k),
                s2(s.2 * k),
                s2(s.3 * k),
                s2(w),
                &paint,
            );
        }
    }
    // hachured shoals: ticks off the coast, pointing seaward
    let hach = solid_a(pal.ink, 0.65);
    let mut tick_pts: Vec<(f32, f32)> = Vec::new();
    for s in coast_segs.chunks(2) {
        if let Some(sg) = s.first() {
            tick_pts.push((sg.0 * k, sg.1 * k));
            tick_pts.push((sg.2 * k, sg.3 * k));
        }
    }
    hachure_ticks(&mut pm, &tick_pts, cx, cy, 12.0, 6.5, 0.9, &hach);

    // island interior stipple, denser toward the summit
    let stip = solid_a(pal.ink, 0.20);
    let x0 = (cx - rad * 1.25).max(42.0);
    let x1 = (cx + rad * 1.25).min(558.0);
    let y0 = (cy - rad * squash * 1.25).max(42.0);
    let y1 = (cy + rad * squash * 1.25).min(558.0);
    if x1 > x0 && y1 > y0 {
        for _ in 0..1500 {
            let sx = rng.uniform_f32(x0, x1);
            let sy = rng.uniform_f32(y0, y1);
            let v = sample_bilinear(&h, n, n, sx, sy);
            if v > coast {
                let t = ((v - coast) / (1.0 - coast).max(0.05)).clamp(0.0, 1.0);
                if rng.bernoulli((0.10 + 0.68 * t) as f64) {
                    fill_circle(&mut pm, s2(sx), s2(sy), s2(0.8), &stip);
                }
            }
        }
    }

    // survey furniture: crosses, scale bar, north tick
    let cross = solid_a(pal.muted, 0.55);
    for &gx in &[132.0, 300.0, 468.0] {
        for &gy in &[132.0, 300.0, 468.0] {
            line(&mut pm, s2(gx - 7.0), s2(gy), s2(gx + 7.0), s2(gy), s2(0.9), &cross);
            line(&mut pm, s2(gx), s2(gy - 7.0), s2(gx), s2(gy + 7.0), s2(0.9), &cross);
        }
    }
    let bar = solid(pal.ink);
    let bar_f = solid_a(pal.ink, 0.55);
    line(&mut pm, s2(66.0), s2(540.0), s2(166.0), s2(540.0), s2(1.2), &bar);
    for i in 0..4 {
        let bx = 66.0 + i as f32 * 33.0;
        line(&mut pm, s2(bx), s2(534.0), s2(bx), s2(540.0), s2(1.0), &bar);
        if i % 2 == 0 {
            fill_rect(&mut pm, s2(bx), s2(537.0), s2(33.0), s2(3.0), &bar_f);
        }
    }
    line(&mut pm, s2(540.0), s2(84.0), s2(540.0), s2(62.0), s2(1.3), &bar);
    stroke_circle(&mut pm, s2(540.0), s2(90.0), s2(4.0), s2(0.9), &bar);
    pm
}

// ===========================================================================
// 2. ARCHIPELAGO — atoll chain with reef rings and depth shades
// ===========================================================================

fn archipelago(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(pal.muted, 0.28);
    graticule(&mut pm, 5, 5, &faint);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    let y0 = rng.uniform_f32(170.0, 250.0);
    let y1 = rng.uniform_f32(350.0, 430.0);
    let rad = rng.uniform_f32(-0.25, 0.25);
    let count = 5 + rng.below(4); // 5..8 islands
    let curve = quad_edge_points(46.0, y0, 554.0, y1, rad, 64);
    let mut centers: Vec<(f32, f32)> = Vec::new();
    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        let idx = ((t * 63.0).round() as usize).min(63);
        centers.push((
            curve[idx].0 + rng.uniform_f32(-14.0, 14.0),
            curve[idx].1 + rng.uniform_f32(-18.0, 18.0),
        ));
    }
    let major = rng.below(count);
    let shade = solid_a(pal.ink, 0.10);
    let reef = solid_a(pal.muted, 0.85);
    let reef2 = solid_a(pal.muted, 0.38);
    let stip = solid_a(pal.ink, 0.25);
    for (i, &(bx, by)) in centers.iter().enumerate() {
        let base = if i == major {
            rng.uniform_f32(30.0, 44.0)
        } else {
            rng.uniform_f32(14.0, 26.0)
        };
        // water shade stipple in the reef band
        let nshade = (base * 6.0) as i32;
        for _ in 0..nshade.max(30) {
            let a = rng.f64() as f32 * TAU;
            let rr = base * rng.uniform_f32(1.15, 2.15);
            let sx = bx + rr * a.cos();
            let sy = by + rr * a.sin();
            if sx > 44.0 && sx < 556.0 && sy > 44.0 && sy < 556.0 {
                fill_circle(&mut pm, s2(sx), s2(sy), s2(1.0), &shade);
            }
        }
        // reef rings (dashed inner, faint outer)
        let r1 = blob(rng, bx, by, base * 1.8, base * 1.8, 0.22, 14);
        dashed_polyline(&mut pm, &r1, 0.9, &reef, 6.0, 4.0);
        let r2 = blob(rng, bx, by, base * 2.6, base * 2.6, 0.3, 14);
        let mut pts2 = sp(&r2);
        if let Some(f) = pts2.first().copied() {
            pts2.push(f);
        }
        polyline(&mut pm, &pts2, s2(0.8), &reef2);
        // island coast + interior
        let cw = base * rng.uniform_f32(0.9, 1.2);
        let ch = base * rng.uniform_f32(0.72, 1.05);
        let wob = rng.uniform_f32(0.18, 0.34);
        let coast = blob(rng, bx, by, cw, ch, wob, 12);
        closed(&mut pm, &coast, 1.8, &ink);
        let nstip = (base * base / 26.0) as i32;
        for _ in 0..nstip.max(12) {
            let a = rng.f64() as f32 * TAU;
            let rr = base * rng.uniform_f32(0.05, 0.68);
            fill_circle(
                &mut pm,
                s2(bx + rr * a.cos()),
                s2(by + rr * a.sin()),
                s2(0.8),
                &stip,
            );
        }
        fill_circle(&mut pm, s2(bx), s2(by), s2(2.0), &ink);
    }
    // scattered islets off the chain
    let corners = [(92.0, 108.0), (508.0, 122.0), (86.0, 478.0), (516.0, 468.0)];
    for &(ox, oy) in &corners {
        if !rng.bernoulli(0.75) {
            continue;
        }
        let bx = ox + rng.uniform_f32(-22.0, 22.0);
        let by = oy + rng.uniform_f32(-22.0, 22.0);
        let base = rng.uniform_f32(5.0, 9.0);
        let coast = blob(rng, bx, by, base, base * 0.8, 0.3, 9);
        closed(&mut pm, &coast, 1.1, &ink);
        let r2 = blob(rng, bx, by, base * 2.2, base * 2.0, 0.25, 11);
        let mut pts2 = sp(&r2);
        if let Some(f) = pts2.first().copied() {
            pts2.push(f);
        }
        polyline(&mut pm, &pts2, s2(0.8), &reef2);
    }
    // the passage route (accent moment)
    let accent = solid(pal.accent);
    let mut route: Vec<(f32, f32)> = vec![(46.0, y0)];
    route.extend(centers.iter().copied());
    route.push((554.0, y1));
    dashed_polyline(&mut pm, &route, 1.5, &accent, 8.0, 6.0);
    pm
}

// ===========================================================================
// 3. CITY PLAN — orthogonal blocks, arterial emphasis
// ===========================================================================

fn city_plan(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let ink_soft = solid_a(pal.ink, 0.85);
    let minor = solid(lerp(pal.ink, pal.muted, 0.45));
    let minor_a = solid_a(lerp(pal.ink, pal.muted, 0.45), 0.8);
    let lot = solid_a(pal.ink, 0.12);
    let bldg = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.75);

    let mut xs: Vec<f32> = vec![40.0];
    while *xs.last().unwrap() < 516.0 {
        let last = *xs.last().unwrap();
        xs.push(last + rng.uniform_f32(42.0, 74.0));
    }
    if let Some(l) = xs.last_mut() {
        *l = 560.0;
    }
    let mut ys: Vec<f32> = vec![40.0];
    while *ys.last().unwrap() < 516.0 {
        let last = *ys.last().unwrap();
        ys.push(last + rng.uniform_f32(42.0, 74.0));
    }
    if let Some(l) = ys.last_mut() {
        *l = 560.0;
    }
    let art_off = rng.below(3);

    // streets
    for (i, &x) in xs.iter().enumerate() {
        let w = if i == 0 || i == xs.len() - 1 {
            1.8
        } else if i % 3 == art_off {
            3.0
        } else {
            1.0
        };
        let paint = if i % 3 == art_off || i == 0 || i == xs.len() - 1 {
            &ink_soft
        } else {
            &minor_a
        };
        line(&mut pm, s2(x), s2(40.0), s2(x), s2(560.0), s2(w), paint);
    }
    for (i, &y) in ys.iter().enumerate() {
        let w = if i == 0 || i == ys.len() - 1 {
            1.8
        } else if i % 3 == art_off {
            3.0
        } else {
            1.0
        };
        let paint = if i % 3 == art_off || i == 0 || i == ys.len() - 1 {
            &ink_soft
        } else {
            &minor_a
        };
        line(&mut pm, s2(40.0), s2(y), s2(560.0), s2(y), s2(w), paint);
    }

    // blocks: buildings / parks / lot splits
    let park_dot = solid_a(pal.muted, 0.4);
    let mut parks = 0;
    for xi in 0..xs.len() - 1 {
        for yi in 0..ys.len() - 1 {
            let (bx, by) = (xs[xi], ys[yi]);
            let (bw, bh) = (xs[xi + 1] - bx, ys[yi + 1] - by);
            if bw < 30.0 || bh < 30.0 {
                continue;
            }
            let r = rng.f64();
            if r < 0.22 && parks < 3 {
                parks += 1;
                for _ in 0..12 {
                    let px = rng.uniform_f32(bx + 5.0, bx + bw - 5.0);
                    let py = rng.uniform_f32(by + 5.0, by + bh - 5.0);
                    fill_circle(&mut pm, s2(px), s2(py), s2(1.0), &park_dot);
                }
                let path0 = (bx + 4.0, by + bh - 6.0);
                let path1 = (bx + bw - 4.0, by + 6.0);
                line(&mut pm, s2(path0.0), s2(path0.1), s2(path1.0), s2(path1.1), s2(0.9), &minor);
            } else if r < 0.62 {
                let k = 1 + rng.below(3);
                for _ in 0..k {
                    let w = rng.uniform_f32(8.0, (bw - 12.0).max(10.0).min(22.0));
                    let h = rng.uniform_f32(8.0, (bh - 12.0).max(10.0).min(22.0));
                    if w < 6.0 || h < 6.0 {
                        continue;
                    }
                    let px = rng.uniform_f32(bx + 4.0, (bx + bw - 4.0 - w).max(bx + 4.0));
                    let py = rng.uniform_f32(by + 4.0, (by + bh - 4.0 - h).max(by + 4.0));
                    stroke_rect(&mut pm, s2(px), s2(py), s2(w), s2(h), s2(0.8), &bldg);
                    if rng.bernoulli(0.16) {
                        fill_rect(&mut pm, s2(px), s2(py), s2(w), s2(h), &lot);
                    }
                }
            } else {
                // lot split hairline
                if rng.bernoulli(0.5) && bh > 34.0 {
                    let yy = by + bh * rng.uniform_f32(0.35, 0.65);
                    line(&mut pm, s2(bx + 2.0), s2(yy), s2(bx + bw - 2.0), s2(yy), s2(0.8), &minor);
                } else if bw > 34.0 {
                    let xx = bx + bw * rng.uniform_f32(0.35, 0.65);
                    line(&mut pm, s2(xx), s2(by + 2.0), s2(xx), s2(by + bh - 2.0), s2(0.8), &minor);
                }
            }
        }
    }

    // the boulevard (accent moment) sweeping across the grid
    let accent = solid(pal.accent);
    let by0 = rng.uniform_f32(180.0, 420.0);
    let by1 = rng.uniform_f32(180.0, 420.0);
    let brad = rng.uniform_f32(0.1, 0.22) * if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
    let bpts = quad_edge_points(40.0, by0, 560.0, by1, brad, 48);
    polyline(&mut pm, &sp(&bpts), s2(2.2), &accent);
    // plaza circle at an arterial crossing
    let plx = xs[1 + art_off % (xs.len() - 2)];
    let ply = ys[1 + rng.below(ys.len() - 2).max(1)];
    stroke_circle(&mut pm, s2(plx), s2(ply), s2(7.0), s2(1.3), &ink);
    fill_circle(&mut pm, s2(plx), s2(ply), s2(2.0), &ink);

    stroke_rect(&mut pm, s2(36.0), s2(36.0), s2(528.0), s2(528.0), s2(1.2), &ink);
    pm
}

// ===========================================================================
// 4. ROAD MAP — grade interchanges, road class weights
// ===========================================================================

fn road_map(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let county = solid_a(pal.muted, 0.18);
    graticule(&mut pm, 2, 2, &county);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // six towns on a jittered 3x2 grid
    let gx = [150.0, 300.0, 450.0];
    let gy = [190.0, 410.0];
    let mut cities: Vec<(f32, f32)> = Vec::new();
    for &yy in &gy {
        for &xx in &gx {
            cities.push((
                xx + rng.uniform_f32(-34.0, 34.0),
                yy + rng.uniform_f32(-28.0, 28.0),
            ));
        }
    }
    // highway links: rows, columns, one diagonal
    let mut links: Vec<((f32, f32), (f32, f32))> = Vec::new();
    for r in 0..2 {
        links.push((cities[r * 3], cities[r * 3 + 1]));
        links.push((cities[r * 3 + 1], cities[r * 3 + 2]));
    }
    for c in 0..3 {
        links.push((cities[c], cities[c + 3]));
    }
    links.push((cities[1], cities[5]));
    let mut curves: Vec<Vec<(f32, f32)>> = Vec::new();
    for (a, b) in &links {
        let c = quad_edge_points(a.0, a.1, b.0, b.1, rng.uniform_f32(-0.12, 0.12), 36);
        polyline(&mut pm, &sp(&c), s2(3.0), &ink);
        curves.push(c);
    }

    // secondary roads from each town
    let sec_col = solid(lerp(pal.ink, pal.muted, 0.35));
    let mut nodes: Vec<(f32, f32)> = cities.clone();
    for &(cx, cy) in &cities {
        for _ in 0..2 {
            let a = rng.f64() as f32 * TAU;
            let dist = rng.uniform_f32(80.0, 150.0);
            let tx = (cx + a.cos() * dist).clamp(64.0, 536.0);
            let ty = (cy + a.sin() * dist).clamp(64.0, 536.0);
            let c = quad_edge_points(cx, cy, tx, ty, rng.uniform_f32(-0.18, 0.18), 24);
            polyline(&mut pm, &sp(&c), s2(1.5), &sec_col);
            nodes.push((tx, ty));
        }
    }
    // local roads: short hairlines between nearby nodes
    let local = solid_a(pal.muted, 0.6);
    for _ in 0..16 {
        let a = *rng.choose(&nodes);
        let b = *rng.choose(&nodes);
        let d = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
        if d > 28.0 && d < 220.0 {
            line(&mut pm, s2(a.0), s2(a.1), s2(b.0), s2(b.1), s2(0.9), &local);
        }
    }
    // interchange knots at towns
    let knot_accent = rng.below(cities.len());
    let accent = solid(pal.accent);
    for (i, &(cx, cy)) in cities.iter().enumerate() {
        let (ring, dot) = if i == knot_accent {
            (&accent, &accent)
        } else {
            (&ink, &ink)
        };
        stroke_circle(&mut pm, s2(cx), s2(cy), s2(8.0), s2(1.6), ring);
        fill_circle(&mut pm, s2(cx), s2(cy), s2(2.4), dot);
        // ramp arcs
        let a0 = rng.f64() as f32 * TAU;
        let ramp = if i == knot_accent { &accent } else { &soft };
        for k in 0..3 {
            let aa = a0 + k as f32 * TAU / 3.0;
            let arc = arc_pts(cx, cy, 14.0, aa, aa + 1.1, 10);
            polyline(&mut pm, &sp(&arc), s2(1.0), ramp);
        }
    }
    // hamlets along the highways
    let town = solid_a(pal.ink, 0.85);
    for _ in 0..16 {
        let c = rng.choose(&curves);
        let p = *rng.choose(c);
        let px = (p.0 + rng.uniform_f32(-6.0, 6.0)).clamp(50.0, 550.0);
        let py = (p.1 + rng.uniform_f32(-6.0, 6.0)).clamp(50.0, 550.0);
        fill_circle(&mut pm, s2(px), s2(py), s2(1.7), &town);
        stroke_circle(&mut pm, s2(px), s2(py), s2(3.4), s2(0.8), &soft);
    }
    pm
}

// ===========================================================================
// 5. RIVER BASIN — dendritic tributary tree with a dashed divide
// ===========================================================================

fn river_basin(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    struct Rb {
        x: f32,
        y: f32,
        ang: f32,
        w: f32,
        steps: u8,
    }
    let mut all_pts: Vec<(f32, f32)> = Vec::new();
    let mouth_x = 300.0 + rng.uniform_f32(-30.0, 30.0);
    let mut stack = vec![Rb {
        x: mouth_x,
        y: 562.0,
        ang: -std::f32::consts::FRAC_PI_2 + rng.uniform_f32(-0.12, 0.12),
        w: 7.5,
        steps: 7,
    }];
    while let Some(b) = stack.pop() {
        let mut x = b.x;
        let mut y = b.y;
        let mut ang = b.ang;
        let w = b.w;
        let mut path = vec![(x, y)];
        let nseg = 3 + rng.below(3);
        for _ in 0..nseg {
            ang += rng.uniform_f32(-0.36, 0.36);
            let len = rng.uniform_f32(16.0, 30.0) * (w / 7.5).max(0.45).min(1.2);
            x += ang.cos() * len;
            y += ang.sin() * len;
            x = x.clamp(44.0, 556.0);
            y = y.clamp(44.0, 556.0);
            path.push((x, y));
        }
        polyline(&mut pm, &sp(&path), s2(w.max(0.9)), &ink);
        all_pts.extend(path.iter().copied());
        // junction dot
        fill_circle(&mut pm, s2(x), s2(y), s2((w * 0.42).max(0.9)), &ink);
        let nw = w * rng.uniform_f32(0.60, 0.78);
        if nw >= 0.9 && b.steps > 0 {
            let spread = rng.uniform_f32(0.45, 0.85);
            let kids = if rng.bernoulli(0.2) { 3 } else { 2 };
            for k in 0..kids {
                let da = spread * (k as f32 - (kids as f32 - 1.0) / 2.0) * 1.15
                    + rng.uniform_f32(-0.12, 0.12);
                stack.push(Rb {
                    x,
                    y,
                    ang: ang + da,
                    w: nw,
                    steps: b.steps - 1,
                });
            }
        }
    }

    // basin divide: offset convex hull of the drainage, dashed
    let mut hpts = hull(&all_pts);
    if hpts.len() >= 3 {
        let mut cx = 0.0;
        let mut cy = 0.0;
        for &p in &hpts {
            cx += p.0;
            cy += p.1;
        }
        cx /= hpts.len() as f32;
        cy /= hpts.len() as f32;
        for p in hpts.iter_mut() {
            let dx = p.0 - cx;
            let dy = p.1 - cy;
            let d = (dx * dx + dy * dy).sqrt().max(1.0);
            p.0 = (p.0 + dx / d * 26.0).clamp(40.0, 560.0);
            p.1 = (p.1 + dy / d * 26.0).clamp(40.0, 560.0);
        }
        let div = solid_a(pal.muted, 0.85);
        let mut closed_pts = hpts.clone();
        closed_pts.push(hpts[0]);
        dashed_polyline(&mut pm, &closed_pts, 1.3, &div, 7.0, 5.0);
    }

    // mouth delta (accent moment): three short diverging strokes at the sea
    let accent = solid(pal.accent);
    for k in -1..=1 {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * 0.5;
        let x0 = mouth_x + k as f32 * 4.0;
        line(
            &mut pm,
            s2(x0),
            s2(562.0),
            s2(x0 - a.cos() * 16.0),
            s2(562.0 - a.sin() * 16.0),
            s2(1.6),
            &accent,
        );
    }
    pm
}

// ===========================================================================
// 6. TOPOGRAPHIC SHEET — index contour weights + bench marks
// ===========================================================================

fn topo(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 200usize;
    let field = fbm(rng, n, 5, 3);
    let k = 600.0 / (n - 1) as f32;
    let faint = solid_a(pal.muted, 0.20);
    graticule(&mut pm, 6, 6, &faint);
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    let levels = contour_levels(&field, &[0.33, 0.46, 0.59, 0.72, 0.84, 0.93]);
    for (i, &lv) in levels.iter().enumerate() {
        let segs = contour_segments(&field, n, n, lv);
        if segs.is_empty() {
            continue;
        }
        let (w, paint) = if i % 3 == 0 {
            (2.3, solid(pal.ink))
        } else {
            (0.95, solid(lerp(pal.ink, pal.muted, 0.4)))
        };
        for s in &segs {
            line(
                &mut pm,
                s2(s.0 * k),
                s2(s.1 * k),
                s2(s.2 * k),
                s2(s.3 * k),
                s2(w),
                &paint,
            );
        }
    }

    // bench marks on the high ground
    let hi = quantile(&field, 0.86);
    let bm = solid(pal.ink);
    let mut placed = 0;
    let mut tries = 0;
    while placed < 5 && tries < 500 {
        tries += 1;
        let gx = rng.uniform_f32(70.0, 530.0);
        let gy = rng.uniform_f32(70.0, 530.0);
        if sample_bilinear(&field, n, n, gx, gy) > hi {
            placed += 1;
            let x = s2(gx);
            let y = s2(gy);
            let r = s2(4.5);
            let a0 = -std::f32::consts::FRAC_PI_2;
            let mut pts = Vec::new();
            for j in 0..3 {
                let a = a0 + j as f32 * TAU / 3.0;
                pts.push((x + r * a.cos(), y + r * a.sin()));
            }
            let f0 = pts[0];
            pts.push(f0);
            polyline(&mut pm, &pts, s2(0.9), &bm);
            fill_circle(&mut pm, x, y, s2(1.0), &bm);
        }
    }

    // frame degree ticks at graticule crossings
    let tick = solid_a(pal.muted, 0.8);
    for i in 0..=6 {
        let x = 34.0 + 532.0 * i as f32 / 6.0;
        line(&mut pm, s2(x), s2(34.0), s2(x), s2(28.0), s2(0.9), &tick);
        line(&mut pm, s2(x), s2(566.0), s2(x), s2(572.0), s2(0.9), &tick);
    }
    for j in 0..=6 {
        let y = 34.0 + 532.0 * j as f32 / 6.0;
        line(&mut pm, s2(34.0), s2(y), s2(28.0), s2(y), s2(0.9), &tick);
        line(&mut pm, s2(566.0), s2(y), s2(572.0), s2(y), s2(0.9), &tick);
    }
    pm
}

// ===========================================================================
// 7. CADASTRAL PLAT — parcel lines, one inked lot, road band
// ===========================================================================

fn cadastral(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let theta = rng.uniform_f32(-0.085, 0.085); // hand-surveyed tilt
    let (ct, st) = (theta.cos(), theta.sin());
    let rot = |x: f32, y: f32| -> (f32, f32) {
        let dx = x - 300.0;
        let dy = y - 300.0;
        (300.0 + dx * ct - dy * st, 300.0 + dx * st + dy * ct)
    };

    struct Item {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        d: u8,
    }
    let road_y = 70.0 + 460.0 * rng.uniform_f32(0.40, 0.60);
    let mut leaves: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut queue = vec![Item { x: 70.0, y: 70.0, w: 460.0, h: 460.0, d: 0 }];
    while let Some(it) = queue.pop() {
        if it.d == 0 {
            // reserve the road right-of-way band
            queue.push(Item { x: it.x, y: it.y, w: it.w, h: (road_y - 7.0 - it.y).max(20.0), d: 1 });
            queue.push(Item {
                x: it.x,
                y: road_y + 7.0,
                w: it.w,
                h: (it.y + it.h - road_y - 7.0).max(20.0),
                d: 1,
            });
            continue;
        }
        if (it.w < 130.0 && it.h < 130.0) || it.d > 6 || it.w < 46.0 || it.h < 46.0 {
            leaves.push((it.x, it.y, it.w, it.h));
            continue;
        }
        let horiz = it.h > it.w;
        let t = rng.uniform_f32(0.36, 0.64);
        if horiz {
            let s = it.h * t;
            queue.push(Item { x: it.x, y: it.y, w: it.w, h: s, d: it.d + 1 });
            queue.push(Item { x: it.x, y: it.y + s, w: it.w, h: it.h - s, d: it.d + 1 });
        } else {
            let s = it.w * t;
            queue.push(Item { x: it.x, y: it.y, w: s, h: it.h, d: it.d + 1 });
            queue.push(Item { x: it.x + s, y: it.y, w: it.w - s, h: it.h, d: it.d + 1 });
        }
    }

    // parcel lines
    let parcel = solid_a(lerp(pal.ink, pal.muted, 0.42), 0.9);
    for &(x, y, w, h) in &leaves {
        let pts = [rot(x, y), rot(x + w, y), rot(x + w, y + h), rot(x, y + h)];
        let mut p = sp(&pts);
        if let Some(f) = p.first().copied() {
            p.push(f);
        }
        polyline(&mut pm, &p, s2(0.9), &parcel);
    }

    // the road band: double line + right-of-way ticks
    let road_top = [rot(70.0, road_y - 7.0), rot(530.0, road_y - 7.0)];
    let road_bot = [rot(70.0, road_y + 7.0), rot(530.0, road_y + 7.0)];
    let rp = sp(&road_top);
    let rq = sp(&road_bot);
    line(&mut pm, rp[0].0, rp[0].1, rp[1].0, rp[1].1, s2(1.6), &ink);
    line(&mut pm, rq[0].0, rq[0].1, rq[1].0, rq[1].1, s2(1.6), &ink);
    let row_tick = solid_a(pal.muted, 0.8);
    let mut rx = 86.0;
    while rx < 528.0 {
        let a = rot(rx, road_y - 7.0);
        let b = rot(rx, road_y + 7.0);
        line(&mut pm, s2(a.0), s2(a.1), s2(b.0), s2(b.1), s2(0.8), &row_tick);
        rx += rng.uniform_f32(46.0, 78.0);
    }

    // plat boundary, heavy
    let bpts = [
        rot(70.0, 70.0),
        rot(530.0, 70.0),
        rot(530.0, 530.0),
        rot(70.0, 530.0),
    ];
    let mut bp = sp(&bpts);
    if let Some(f) = bp.first().copied() {
        bp.push(f);
    }
    polyline(&mut pm, &bp, s2(2.4), &ink);

    // corner monuments
    for &(x, y) in &bpts {
        stroke_circle(&mut pm, s2(x), s2(y), s2(2.6), s2(1.0), &ink);
    }

    // lot markers at parcel centres
    let dot = solid_a(pal.ink, 0.85);
    for &(x, y, w, h) in &leaves {
        if w > 240.0 && h > 240.0 {
            continue;
        }
        let c = rot(x + w / 2.0, y + h / 2.0);
        fill_circle(&mut pm, s2(c.0), s2(c.1), s2(0.8), &dot);
    }

    // the inked parcel (accent moment): diagonal hatch + outline
    let mut best: Option<(f32, f32, f32, f32)> = None;
    for &(x, y, w, h) in &leaves {
        if w < 70.0 || h < 70.0 || w > 200.0 || h > 200.0 {
            continue;
        }
        if best.is_none() || rng.bernoulli(0.35) {
            best = Some((x, y, w, h));
        }
    }
    let accent = solid(pal.accent);
    if let Some((x, y, w, h)) = best {
        let mut pts = Vec::new();
        let step = 7.0;
        let span = w + h;
        let mut off = -h;
        while off < span {
            off += step;
            let a = if off <= w { (x + off, y) } else { (x + w, y + (off - w)) };
            let b = if off >= h { (x + (off - h), y + h) } else { (x, y + off) };
            pts.push(rot(a.0, a.1));
            pts.push(rot(b.0, b.1));
        }
        for ch in pts.chunks(2) {
            if ch.len() == 2 {
                line(&mut pm, s2(ch[0].0), s2(ch[0].1), s2(ch[1].0), s2(ch[1].1), s2(1.0), &accent);
            }
        }
        let outline = [rot(x, y), rot(x + w, y), rot(x + w, y + h), rot(x, y + h)];
        let mut op = sp(&outline);
        if let Some(f) = op.first().copied() {
            op.push(f);
        }
        polyline(&mut pm, &op, s2(1.5), &accent);
    }

    // survey crosses outside the plat
    let cross = solid_a(pal.muted, 0.5);
    for &(gx, gy) in &[(56.0, 56.0), (544.0, 56.0), (56.0, 544.0), (544.0, 544.0)] {
        line(&mut pm, s2(gx - 6.0), s2(gy), s2(gx + 6.0), s2(gy), s2(0.9), &cross);
        line(&mut pm, s2(gx), s2(gy - 6.0), s2(gx), s2(gy + 6.0), s2(0.9), &cross);
    }
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);
    pm
}

// ===========================================================================
// 8. NAUTICAL CHART — sounding field with fathom curves
// ===========================================================================

fn nautical(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 180usize;
    let field = fbm(rng, n, 5, 3);
    let k = 600.0 / (n - 1) as f32;
    let ink = solid(pal.ink);
    let faint = solid_a(pal.muted, 0.25);
    graticule(&mut pm, 4, 4, &faint);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    let coast_lv = quantile(&field, 0.82);
    // land: coast line + landward stipple
    let coast_segs = contour_segments(&field, n, n, coast_lv);
    for s in &coast_segs {
        line(
            &mut pm,
            s2(s.0 * k),
            s2(s.1 * k),
            s2(s.2 * k),
            s2(s.3 * k),
            s2(2.2),
            &ink,
        );
    }
    let land = solid_a(pal.ink, 0.30);
    for _ in 0..650 {
        let gx = rng.uniform_f32(44.0, 556.0);
        let gy = rng.uniform_f32(44.0, 556.0);
        if sample_bilinear(&field, n, n, gx, gy) > coast_lv {
            fill_circle(&mut pm, s2(gx), s2(gy), s2(0.9), &land);
        }
    }

    // fathom curves: deep ones dashed muted, the shallow one accent dashed
    for (qi, q) in [0.58f64, 0.68, 0.75].iter().enumerate() {
        let lv = quantile(&field, *q);
        if lv >= coast_lv {
            continue;
        }
        let segs = contour_segments(&field, n, n, lv);
        if qi == 2 {
            let accent = solid(pal.accent);
            let mut dd: Vec<(f32, f32)> = Vec::new();
            for s in &segs {
                dd.push((s.0 * k, s.1 * k));
                dd.push((s.2 * k, s.3 * k));
            }
            dashed_polyline(&mut pm, &dd, 1.3, &accent, 9.0, 6.0);
        } else {
            let paint = solid_a(pal.muted, 0.8);
            for (i, s) in segs.iter().enumerate() {
                if i % 4 == 3 {
                    continue;
                }
                line(
                    &mut pm,
                    s2(s.0 * k),
                    s2(s.1 * k),
                    s2(s.2 * k),
                    s2(s.3 * k),
                    s2(0.9),
                    &paint,
                );
            }
        }
    }

    // soundings: jittered dot field, size by depth
    let rows = 26;
    for gy in 0..rows {
        for gx in 0..rows {
            let px = 46.0 + 508.0 * (gx as f32 + rng.uniform_f32(0.15, 0.85)) / rows as f32;
            let py = 46.0 + 508.0 * (gy as f32 + rng.uniform_f32(0.15, 0.85)) / rows as f32;
            let v = sample_bilinear(&field, n, n, px, py);
            if v >= coast_lv {
                continue;
            }
            let d = ((coast_lv - v) / coast_lv.max(1e-4)).clamp(0.0, 1.0); // 1 = deep
            let r = 0.7 + (1.0 - d) * 1.5;
            let paint = solid(lerp(pal.ink, pal.muted, (d * 0.75) as f64));
            if rng.bernoulli(0.22) {
                stroke_circle(&mut pm, s2(px), s2(py), s2(1.5), s2(0.7), &paint);
            } else {
                fill_circle(&mut pm, s2(px), s2(py), s2(r), &paint);
            }
        }
    }

    // compass rose, small, bottom-right
    let (rx, ry) = (534.0, 534.0);
    stroke_circle(&mut pm, s2(rx), s2(ry), s2(14.0), s2(0.9), &soft);
    stroke_circle(&mut pm, s2(rx), s2(ry), s2(9.0), s2(0.7), &soft);
    fill_circle(&mut pm, s2(rx), s2(ry), s2(1.4), &ink);
    for j in 0..8 {
        let a = j as f32 * TAU / 8.0;
        let len = if j % 2 == 0 { 5.0 } else { 3.0 };
        line(
            &mut pm,
            s2(rx + 14.0 * a.cos()),
            s2(ry + 14.0 * a.sin()),
            s2(rx + (14.0 - len) * a.cos()),
            s2(ry + (14.0 - len) * a.sin()),
            s2(0.9),
            &ink,
        );
    }

    // a wreck symbol in open water (accent moment)
    let deep_q = quantile(&field, 0.45);
    let mut wx = 300.0;
    let mut wy = 300.0;
    for _ in 0..80 {
        wx = rng.uniform_f32(120.0, 480.0);
        wy = rng.uniform_f32(120.0, 480.0);
        if sample_bilinear(&field, n, n, wx, wy) < deep_q {
            break;
        }
    }
    let accent = solid(pal.accent);
    fill_circle(&mut pm, s2(wx), s2(wy), s2(1.8), &accent);
    for rr in [5.0f32, 8.0, 11.0] {
        let arc = arc_pts(wx, wy, rr, std::f32::consts::PI * 0.15, std::f32::consts::PI * 0.85, 10);
        polyline(&mut pm, &sp(&arc), s2(0.9), &accent);
    }
    pm
}

// ===========================================================================
// 9. FLIGHT MAP — great-circle hub over a curved graticule
// ===========================================================================

fn flight(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);

    // curved meridians, straight parallels
    let grat = solid_a(pal.muted, 0.32);
    for i in 0..=8 {
        let x = 40.0 + 520.0 * i as f32 / 8.0;
        let rad = 0.05 * if i % 2 == 0 { 1.0 } else { -1.0 };
        let c = quad_edge_points(x, 34.0, x, 566.0, rad, 16);
        polyline(&mut pm, &sp(&c), 1.2, &grat);
    }
    for j in 0..=6 {
        let y = 34.0 + 532.0 * j as f32 / 6.0;
        line(&mut pm, s2(34.0), s2(y), s2(566.0), s2(y), 1.2, &grat);
    }
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    let hx = 600.0 * rng.uniform_f32(0.40, 0.58);
    let hy = 600.0 * rng.uniform_f32(0.42, 0.60);
    let nspoke = 11 + rng.below(5);
    let mut rims: Vec<(f32, f32)> = Vec::new();
    let a_off = rng.f64() as f32 * TAU;
    for i in 0..nspoke {
        let a = a_off + i as f32 * TAU / nspoke as f32 + rng.uniform_f32(-0.1, 0.1);
        let dist = rng.uniform_f32(230.0, 285.0);
        let mut px = hx + dist * a.cos();
        let mut py = hy + dist * a.sin();
        px = px.clamp(48.0, 552.0);
        py = py.clamp(48.0, 552.0);
        rims.push((px, py));
    }

    // spokes
    for (i, &(rx, ry)) in rims.iter().enumerate() {
        let rad = rng.uniform_f32(0.05, 0.17) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let c = quad_edge_points(hx, hy, rx, ry, rad, 40);
        let primary = i % 3 != 2;
        let (w, paint) = if primary {
            (2.0, solid(pal.ink))
        } else {
            (1.1, solid_a(pal.muted, 0.85))
        };
        polyline(&mut pm, &sp(&c), s2(w), &paint);
        fill_circle(&mut pm, s2(rx), s2(ry), s2(1.7), &ink);
    }
    // a few through great circles: rim pairs across the hub
    for _k in 0..3 {
        let i = rng.below(rims.len());
        let j = (i + nspoke / 2 + rng.below(3)) % rims.len();
        if i == j {
            continue;
        }
        let c = quad_edge_points(rims[i].0, rims[i].1, rims[j].0, rims[j].1, rng.uniform_f32(-0.08, 0.08), 40);
        let paint = solid_a(pal.ink, 0.8);
        polyline(&mut pm, &sp(&c), s2(1.6), &paint);
    }

    // the hub (accent moment)
    let accent = solid(pal.accent);
    stroke_circle(&mut pm, s2(hx), s2(hy), s2(9.0), s2(1.8), &ink);
    fill_circle(&mut pm, s2(hx), s2(hy), s2(4.6), &accent);
    for j in 0..4 {
        let a = j as f32 * TAU / 4.0 + 0.4;
        line(
            &mut pm,
            s2(hx + 13.0 * a.cos()),
            s2(hy + 13.0 * a.sin()),
            s2(hx + 19.0 * a.cos()),
            s2(hy + 19.0 * a.sin()),
            s2(1.1),
            &ink,
        );
    }

    // secondary airfield with thin feeders
    if rng.bernoulli(0.65) {
        let sx = (if hx < 300.0 { 470.0 } else { 130.0 }) + rng.uniform_f32(-30.0, 30.0);
        let sy = rng.uniform_f32(120.0, 480.0);
        stroke_circle(&mut pm, s2(sx), s2(sy), s2(6.0), s2(1.2), &soft);
        fill_circle(&mut pm, s2(sx), s2(sy), s2(1.8), &ink);
        for j in 0..4 {
            let a = rng.f64() as f32 * TAU + j as f32 * 0.6;
            let d = rng.uniform_f32(70.0, 130.0);
            let tx = (sx + d * a.cos()).clamp(50.0, 550.0);
            let ty = (sy + d * a.sin()).clamp(50.0, 550.0);
            let c = quad_edge_points(sx, sy, tx, ty, rng.uniform_f32(-0.12, 0.12), 24);
            polyline(&mut pm, &sp(&c), s2(0.9), &soft);
        }
    }
    pm
}

// ===========================================================================
// 10. METRO MAP — octilinear lines, interchange rings, river
// ===========================================================================

fn metro(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let paper = solid(pal.paper);

    // faint city block grid
    let grid = solid_a(pal.muted, 0.13);
    graticule(&mut pm, 7, 7, &grid);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // the river, under everything
    let ry0 = rng.uniform_f32(150.0, 450.0);
    let ry1 = rng.uniform_f32(150.0, 450.0);
    let rrad = rng.uniform_f32(0.12, 0.28) * if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
    let river = quad_edge_points(36.0, ry0, 564.0, ry1, rrad, 48);
    let river_fill = solid_a(pal.muted, 0.22);
    polyline(&mut pm, &sp(&river), s2(6.0), &river_fill);
    let river_edge = solid_a(pal.muted, 0.4);
    polyline(&mut pm, &sp(&river), s2(0.9), &river_edge);

    // octilinear lines
    let nlines = 4 + rng.below(2); // 4..5
    let accent_line = rng.below(nlines);
    let mut all_verts: Vec<Vec<(f32, f32)>> = Vec::new();
    for _li in 0..nlines {
        // start on a random edge, heading inward
        let side = rng.below(4);
        let (mut px, mut py) = match side {
            0 => (rng.uniform_f32(120.0, 480.0), 52.0),
            1 => (rng.uniform_f32(120.0, 480.0), 548.0),
            2 => (52.0, rng.uniform_f32(120.0, 480.0)),
            _ => (548.0, rng.uniform_f32(120.0, 480.0)),
        };
        let inward = match side {
            0 => (0.0, 1.0),
            1 => (0.0, -1.0),
            2 => (1.0, 0.0),
            _ => (-1.0, 0.0),
        };
        let mut dir = inward;
        if rng.bernoulli(0.5) {
            // skew to a diagonal that still points inward
            let cand = if dir.1 != 0.0 {
                if rng.bernoulli(0.5) { (0.7071, dir.1 * 0.7071) } else { (-0.7071, dir.1 * 0.7071) }
            } else if rng.bernoulli(0.5) {
                (dir.0 * 0.7071, 0.7071)
            } else {
                (dir.0 * 0.7071, -0.7071)
            };
            if cand.0 * inward.0 + cand.1 * inward.1 > 0.0 {
                dir = cand;
            }
        }
        let mut verts = vec![(px, py)];
        let nverts = 5 + rng.below(4);
        for _ in 0..nverts {
            let step = rng.uniform_f32(62.0, 118.0);
            let mut q = (px + dir.0 * step, py + dir.1 * step);
            let mut guard = 0;
            while (q.0 < 64.0 || q.0 > 536.0 || q.1 < 64.0 || q.1 > 536.0) && guard < 8 {
                if q.0 < 64.0 || q.0 > 536.0 {
                    dir.0 = -dir.0;
                }
                if q.1 < 64.0 || q.1 > 536.0 {
                    dir.1 = -dir.1;
                }
                q = (px + dir.0 * step, py + dir.1 * step);
                guard += 1;
            }
            px = q.0;
            py = q.1;
            verts.push(q);
            // octilinear 45-degree turn
            if rng.bernoulli(0.78) {
                let turn = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
                let (dx, dy) = dir;
                dir = (
                    (dx * 0.7071 - dy * turn * 0.7071),
                    (dx * turn * 0.7071 + dy * 0.7071),
                );
            }
        }
        all_verts.push(verts);
    }
    // draw the lines
    for (li, verts) in all_verts.iter().enumerate() {
        let color = if li == accent_line {
            pal.accent
        } else {
            lerp(pal.ink, pal.muted, (li as f64) / (nlines as f64))
        };
        let paint = solid(color);
        polyline(&mut pm, &sp(verts), s2(3.4), &paint);
    }
    // stations: knockout + dot
    for (li, verts) in all_verts.iter().enumerate() {
        let color = if li == accent_line {
            pal.accent
        } else {
            lerp(pal.ink, pal.muted, (li as f64) / (nlines as f64))
        };
        let paint = solid(color);
        for &v in verts.iter() {
            fill_circle(&mut pm, s2(v.0), s2(v.1), s2(2.8), &paper);
            fill_circle(&mut pm, s2(v.0), s2(v.1), s2(1.5), &paint);
        }
    }
    // interchanges: nearby vertices on different lines
    for a in 0..all_verts.len() {
        for b in (a + 1)..all_verts.len() {
            for &va in all_verts[a].iter() {
                for &vb in all_verts[b].iter() {
                    let d = ((va.0 - vb.0).powi(2) + (va.1 - vb.1).powi(2)).sqrt();
                    if d < 10.0 {
                        let mx = (va.0 + vb.0) / 2.0;
                        let my = (va.1 + vb.1) / 2.0;
                        fill_circle(&mut pm, s2(mx), s2(my), s2(6.2), &paper);
                        stroke_circle(&mut pm, s2(mx), s2(my), s2(4.8), s2(1.8), &ink);
                        fill_circle(&mut pm, s2(mx), s2(my), s2(1.8), &ink);
                    }
                }
            }
        }
    }
    // terminus markers: double ring at each line's ends
    for (li, verts) in all_verts.iter().enumerate() {
        let color = if li == accent_line {
            pal.accent
        } else {
            lerp(pal.ink, pal.muted, (li as f64) / (nlines as f64))
        };
        let paint = solid(color);
        for v in [verts.first().copied(), verts.last().copied()] {
            if let Some(v) = v {
                stroke_circle(&mut pm, s2(v.0), s2(v.1), s2(4.4), s2(1.4), &paint);
            }
        }
    }
    pm
}

// ===========================================================================
// 11. TERRITORY SHARDS — voronoi states with a disputed dashed seam
// ===========================================================================

fn borders(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 260usize;
    let ink = solid(pal.ink);
    let faint = solid_a(pal.muted, 0.22);
    graticule(&mut pm, 4, 4, &faint);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // state seeds on a jittered 4x3 grid (guaranteed spread)
    let mut seeds: Vec<(f32, f32)> = Vec::new();
    for gy in 0..3 {
        for gx in 0..4 {
            seeds.push((
                100.0 + gx as f32 * 133.0 + rng.uniform_f32(-30.0, 30.0),
                105.0 + gy as f32 * 195.0 + rng.uniform_f32(-38.0, 38.0),
            ));
        }
    }
    let ns = seeds.len();
    // owner raster
    let ks = 600.0 / (n - 1) as f32;
    let mut owner = vec![0usize; n * n];
    for j in 0..n {
        for i in 0..n {
            let x = i as f32 * ks;
            let y = j as f32 * ks;
            let mut bi = 0usize;
            let mut bd = 1e18f32;
            for (s, &(sx, sy)) in seeds.iter().enumerate() {
                let d = (x - sx) * (x - sx) + (y - sy) * (y - sy);
                if d < bd {
                    bd = d;
                    bi = s;
                }
            }
            owner[j * n + i] = bi;
        }
    }
    // per-state contour masks (smooth state outlines)
    for s in 0..ns {
        let mask: Vec<f32> = owner.iter().map(|&o| if o == s { 1.0 } else { 0.0 }).collect();
        let segs = contour_segments(&mask, n, n, 0.5);
        let mut path: Vec<(f32, f32)> = Vec::new();
        for sg in &segs {
            path.push((sg.0 * ks, sg.1 * ks));
            path.push((sg.2 * ks, sg.3 * ks));
        }
        for ch in path.chunks(2) {
            if ch.len() == 2 {
                line(&mut pm, s2(ch[0].0), s2(ch[0].1), s2(ch[1].0), s2(ch[1].1), s2(1.5), &ink);
            }
        }
    }
    // pick the disputed pair: the longest shared border
    let mut counts = std::collections::HashMap::<(usize, usize), i64>::new();
    for j in 0..n - 1 {
        for i in 0..n - 1 {
            let a = owner[j * n + i];
            let r = owner[j * n + i + 1];
            let d = owner[(j + 1) * n + i];
            if a != r {
                let key = (a.min(r), a.max(r));
                *counts.entry(key).or_insert(0) += 1;
            }
            if a != d {
                let key = (a.min(d), a.max(d));
                *counts.entry(key).or_insert(0) += 1;
            }
        }
    }
    let mut disputed: Option<(usize, usize)> = None;
    let mut bestc = 0i64;
    for (&k, &v) in &counts {
        if v > bestc {
            bestc = v;
            disputed = Some(k);
        }
    }
    if let Some((da, db)) = disputed {
        let accent = solid(pal.accent);
        let is_seam = |p: usize, q: usize| (p == da && q == db) || (p == db && q == da);
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                let a = owner[j * n + i];
                let r = owner[j * n + i + 1];
                let d = owner[(j + 1) * n + i];
                if is_seam(a, r) {
                    let x = (i + 1) as f32 * ks;
                    line(
                        &mut pm,
                        s2(x),
                        s2(j as f32 * ks),
                        s2(x),
                        s2((j + 1) as f32 * ks),
                        s2(2.0),
                        &accent,
                    );
                }
                if is_seam(a, d) {
                    let y = (j + 1) as f32 * ks;
                    line(
                        &mut pm,
                        s2(i as f32 * ks),
                        s2(y),
                        s2((i + 1) as f32 * ks),
                        s2(y),
                        s2(2.0),
                        &accent,
                    );
                }
            }
        }
    }
    // one state gets a tonal wash (stipple)
    let wash_state = rng.below(ns);
    let stip = solid_a(pal.ink, 0.18);
    for _ in 0..2200 {
        let x = rng.uniform_f32(46.0, 554.0);
        let y = rng.uniform_f32(46.0, 554.0);
        let ix = ((x / ks) as usize).min(n - 1);
        let iy = ((y / ks) as usize).min(n - 1);
        if owner[iy * n + ix] == wash_state {
            fill_circle(&mut pm, s2(x), s2(y), s2(1.0), &stip);
        }
    }
    // capitals
    for &(sx, sy) in &seeds {
        fill_circle(&mut pm, s2(sx), s2(sy), s2(2.2), &ink);
        stroke_circle(&mut pm, s2(sx), s2(sy), s2(4.6), s2(1.0), &ink);
    }
    pm
}

// ===========================================================================
// 12. TRAIL PROFILE — dashed trail over relief + elevation strip
// ===========================================================================

fn trail(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 170usize;
    let field = fbm(rng, n, 5, 3);
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // relief occupies the upper 2/3; field samples map onto that window
    let rx0 = 44.0;
    let rx1 = 556.0;
    let ry0 = 46.0;
    let ry1 = 392.0;
    let mapx = |gx: f32| rx0 + gx / (n - 1) as f32 * (rx1 - rx0);
    let mapy = |gy: f32| ry0 + gy / (n - 1) as f32 * (ry1 - ry0);
    let levels = contour_levels(&field, &[0.22, 0.36, 0.50, 0.64, 0.78]);
    for &lv in &levels {
        let segs = contour_segments(&field, n, n, lv);
        let paint = solid_a(pal.muted, 0.62);
        for s in &segs {
            line(
                &mut pm,
                s2(mapx(s.0)),
                s2(mapy(s.1)),
                s2(mapx(s.2)),
                s2(mapy(s.3)),
                s2(0.9),
                &paint,
            );
        }
    }

    // the trail: meandering left to right
    let ph1 = rng.f64() as f32 * TAU;
    let ph2 = rng.f64() as f32 * TAU;
    let amp1 = rng.uniform_f32(26.0, 48.0);
    let amp2 = rng.uniform_f32(8.0, 18.0);
    let k1 = rng.uniform_f32(0.010, 0.018);
    let k2 = rng.uniform_f32(0.03, 0.05);
    let ymid = rng.uniform_f32(180.0, 270.0);
    let npt = 46;
    let mut tp: Vec<(f32, f32)> = Vec::new();
    let mut te: Vec<f32> = Vec::new();
    for i in 0..=npt {
        let x = rx0 + (rx1 - rx0) * i as f32 / npt as f32;
        let y = (ymid + amp1 * (x * k1 + ph1).sin() + amp2 * (x * k2 + ph2).sin())
            .clamp(ry0 + 26.0, ry1 - 26.0);
        tp.push((x, y));
        // elevation sampled from the field at the mapped position
        let fx = (x - rx0) / (rx1 - rx0) * (n - 1) as f32;
        let fy = (y - ry0) / (ry1 - ry0) * (n - 1) as f32;
        te.push(sample_bilinear(&field, n, n, fx, fy).clamp(0.0, 1.0));
    }
    let accent = solid(pal.accent);
    dashed_polyline(&mut pm, &tp, 2.0, &accent, 7.0, 4.0);
    // waypoints
    for k in [4usize, 17, 30, 42] {
        if k < tp.len() {
            fill_circle(&mut pm, s2(tp[k].0), s2(tp[k].1), s2(1.8), &ink);
        }
    }

    // profile strip
    let base_y = 548.0;
    let prof_top = 446.0;
    let sep = solid_a(pal.muted, 0.8);
    line(&mut pm, s2(rx0), s2(420.0), s2(rx1), s2(420.0), s2(1.1), &sep);
    let mut emin = f32::MAX;
    let mut emax = f32::MIN;
    for &e in &te {
        emin = emin.min(e);
        emax = emax.max(e);
    }
    let span = (emax - emin).max(0.02);
    let mut prof: Vec<(f32, f32)> = Vec::new();
    for (i, &(x, _)) in tp.iter().enumerate() {
        let y = base_y - (base_y - prof_top) * ((te[i] - emin) / span) as f32;
        prof.push((x, y));
    }
    // engraving fill: vertical hairlines under the profile
    let fill = solid_a(pal.ink, 0.28);
    let mut fi = 0usize;
    while fi + 1 < prof.len() {
        let xa = prof[fi].0;
        let ya = prof[fi].1;
        let steps = ((prof[fi + 1].0 - xa).max(1.0) / 2.6) as usize;
        for s in 0..steps {
            let fx = xa + (prof[fi + 1].0 - xa) * s as f32 / steps.max(1) as f32;
            let fy = ya + (prof[fi + 1].1 - ya) * s as f32 / steps.max(1) as f32;
            line(&mut pm, s2(fx), s2(fy), s2(fx), s2(base_y), s2(0.7), &fill);
        }
        fi += 1;
    }
    polyline(&mut pm, &sp(&prof), s2(1.8), &ink);
    line(&mut pm, s2(rx0), s2(base_y), s2(rx1), s2(base_y), s2(1.2), &ink);
    // baseline ticks
    let tick = solid_a(pal.muted, 0.8);
    let mut tx = rx0;
    while tx <= rx1 {
        line(&mut pm, s2(tx), s2(base_y), s2(tx), s2(base_y + 5.0), s2(0.9), &tick);
        tx += 42.0;
    }
    // the summit (accent): highest profile point
    let mut best_i = 0usize;
    for (i, &e) in te.iter().enumerate() {
        if e > te[best_i] {
            best_i = i;
        }
    }
    fill_circle(&mut pm, s2(prof[best_i].0), s2(prof[best_i].1), s2(2.4), &accent);
    line(
        &mut pm,
        s2(prof[best_i].0),
        s2(prof[best_i].1 - 4.0),
        s2(prof[best_i].0),
        s2(prof[best_i].1 - 12.0),
        s2(1.0),
        &accent,
    );
    pm
}

// ===========================================================================
// 13. DUNE ATLAS — wavy dune ridges with migration arrows
// ===========================================================================

fn dune_map(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // the dune sea boundary (dashed)
    let field_edge = blob(rng, 300.0, 300.0, 252.0, 244.0, 0.12, 22);
    let div = solid_a(pal.muted, 0.6);
    let mut edge = field_edge.clone();
    edge.push(field_edge[0]);
    dashed_polyline(&mut pm, &edge, 1.1, &div, 5.0, 4.0);

    // ridges
    let nridge = 13 + rng.below(5);
    let ridge_strong = solid(pal.ink);
    let ridge_soft = solid_a(lerp(pal.ink, pal.muted, 0.35), 0.9);
    for i in 0..nridge {
        let y0 = 78.0 + 444.0 * (i as f32 + 0.5) / nridge as f32 + rng.uniform_f32(-8.0, 8.0);
        let a1 = rng.uniform_f32(5.0, 15.0);
        let a2 = rng.uniform_f32(3.0, 9.0);
        let k1 = rng.uniform_f32(0.008, 0.016);
        let k2 = rng.uniform_f32(0.025, 0.045);
        let p1 = rng.f64() as f32 * TAU;
        let p2 = rng.f64() as f32 * TAU;
        let mut pts = Vec::new();
        let mut x = 42.0;
        while x <= 558.0 {
            let y = y0 + a1 * (x * k1 + p1).sin() + a2 * (x * k2 + p2).sin();
            pts.push((x, y));
            x += 9.0;
        }
        let strong = i % 3 == 0;
        let (w, paint) = if strong {
            (1.4, &ridge_strong)
        } else {
            (0.9, &ridge_soft)
        };
        if i % 5 == 2 {
            dashed_polyline(&mut pm, &pts, w, &ridge_soft, 12.0, 6.0);
        } else {
            polyline(&mut pm, &sp(&pts), s2(w), paint);
            // slipface ticks on strong ridges (downwind side)
            if strong {
                let hach = solid_a(pal.ink, 0.5);
                hachure_ticks(&mut pm, &pts, -2000.0, y0, 26.0, 4.0, 0.7, &hach);
            }
        }
    }

    // migration arrows
    let theta = rng.uniform_f32(-0.5, 0.5); // dominant migration bearing
    let arrow = solid(pal.ink);
    let accent = solid(pal.accent);
    let narr = 16 + rng.below(9);
    for i in 0..narr {
        let ax = rng.uniform_f32(80.0, 520.0);
        let ay = rng.uniform_f32(80.0, 520.0);
        let a = theta + rng.uniform_f32(-0.3, 0.3);
        let (w, paint, len) = if i % 6 == 3 {
            (2.0, &accent, rng.uniform_f32(30.0, 40.0))
        } else {
            (1.3, &arrow, rng.uniform_f32(14.0, 24.0))
        };
        let tx = ax + a.cos() * len;
        let ty = ay + a.sin() * len;
        line(&mut pm, s2(ax), s2(ay), s2(tx), s2(ty), s2(w), paint);
        // arrowhead
        let hl = 5.0 + w;
        for sgn in [-1.0f32, 1.0] {
            let ha = a + std::f32::consts::PI + sgn * 0.5;
            line(
                &mut pm,
                s2(tx),
                s2(ty),
                s2(tx + ha.cos() * hl),
                s2(ty + ha.sin() * hl),
                s2(w),
                paint,
            );
        }
        // tail tick
        line(
            &mut pm,
            s2(ax),
            s2(ay),
            s2(ax + (a + std::f32::consts::FRAC_PI_2).cos() * 2.6),
            s2(ay + (a + std::f32::consts::FRAC_PI_2).sin() * 2.6),
            s2(0.8),
            paint,
        );
    }

    // scale bar
    let bar = solid(pal.ink);
    line(&mut pm, s2(70.0), s2(540.0), s2(190.0), s2(540.0), s2(1.2), &bar);
    for t in 0..3 {
        let bx = 70.0 + t as f32 * 60.0;
        line(&mut pm, s2(bx), s2(534.0), s2(bx), s2(540.0), s2(1.0), &bar);
    }
    pm
}

// ===========================================================================
// 14. GLACIER RETREAT — moraines, flowlines, snout arcs
// ===========================================================================

fn glacier_map(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // centerline of the ice stream
    let x0 = 300.0 + rng.uniform_f32(-42.0, 42.0);
    let snout_y = rng.uniform_f32(380.0, 430.0);
    let drift = rng.uniform_f32(-0.55, 0.55);
    let wob = rng.uniform_f32(-1.0, 1.0);
    let nt = 26;
    let mut center: Vec<(f32, f32)> = Vec::new();
    for i in 0..=nt {
        let t = i as f32 / nt as f32;
        let x = x0 + drift * 120.0 * t * t + 13.0 * (t * 7.0 + wob).sin();
        let y = 96.0 + t * (snout_y - 96.0);
        center.push((x, y));
    }
    let hw = |t: f32| 22.0 + 76.0 * (1.0 - t).powf(1.35);
    let tang = |i: usize| -> f32 {
        let a = center[i.max(1) - 1];
        let b = center[(i + 1).min(center.len() - 1)];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        dy.atan2(dx)
    };
    // outline: left flank, snout arc, right flank, basin arc
    let mut outline: Vec<(f32, f32)> = Vec::new();
    for i in 0..center.len() {
        let t = i as f32 / nt as f32;
        let th = tang(i);
        let nx = (th + std::f32::consts::FRAC_PI_2).cos();
        let ny = (th + std::f32::consts::FRAC_PI_2).sin();
        outline.push((center[i].0 + nx * hw(t), center[i].1 + ny * hw(t)));
    }
    let th_end = tang(center.len() - 1);
    let hw_end = hw(1.0);
    let snout_arc = arc_pts(
        center[center.len() - 1].0,
        center[center.len() - 1].1,
        hw_end,
        th_end + std::f32::consts::FRAC_PI_2,
        th_end - std::f32::consts::FRAC_PI_2,
        14,
    );
    outline.extend(snout_arc);
    for i in (0..center.len()).rev() {
        let t = i as f32 / nt as f32;
        let th = tang(i);
        let nx = (th - std::f32::consts::FRAC_PI_2).cos();
        let ny = (th - std::f32::consts::FRAC_PI_2).sin();
        outline.push((center[i].0 + nx * hw(t), center[i].1 + ny * hw(t)));
    }
    let th0 = tang(0);
    let hw0 = hw(0.0);
    let basin_arc = arc_pts(
        center[0].0,
        center[0].1,
        hw0,
        th0 - std::f32::consts::FRAC_PI_2,
        th0 - 3.0 * std::f32::consts::FRAC_PI_2,
        16,
    );
    outline.extend(basin_arc);
    closed(&mut pm, &outline, 2.4, &ink);

    // flowlines
    let flow = solid_a(pal.muted, 0.6);
    for &f in &[-0.65f32, -0.32, 0.0, 0.32, 0.65] {
        let mut path = Vec::new();
        for i in 0..center.len() {
            let t = i as f32 / nt as f32;
            let th = tang(i);
            let nx = (th + std::f32::consts::FRAC_PI_2).cos();
            let ny = (th + std::f32::consts::FRAC_PI_2).sin();
            path.push((center[i].0 + nx * hw(t) * f, center[i].1 + ny * hw(t) * f));
        }
        polyline(&mut pm, &sp(&path), s2(0.8), &flow);
    }
    // lateral moraines: dashed heavy lines along the flanks
    let moraine = solid(pal.ink);
    for sgn in [-1.0f32, 1.0] {
        let mut path = Vec::new();
        for i in 0..center.len() {
            let t = i as f32 / nt as f32;
            let th = tang(i);
            let nx = (th + sgn * std::f32::consts::FRAC_PI_2).cos();
            let ny = (th + sgn * std::f32::consts::FRAC_PI_2).sin();
            path.push((center[i].0 + nx * hw(t) * 0.9, center[i].1 + ny * hw(t) * 0.9));
        }
        dashed_polyline(&mut pm, &path, 1.7, &moraine, 11.0, 5.0);
    }
    // crevasse ticks near the snout
    let crev = solid_a(pal.ink, 0.7);
    for i in 0..center.len() {
        let t = i as f32 / nt as f32;
        if t < 0.74 {
            continue;
        }
        let th = tang(i);
        let nx = (th + std::f32::consts::FRAC_PI_2).cos();
        let ny = (th + std::f32::consts::FRAC_PI_2).sin();
        let l = hw(t) * 0.5;
        let cxi = center[i].0;
        let cyi = center[i].1;
        line(
            &mut pm,
            s2(cxi + nx * l),
            s2(cyi + ny * l),
            s2(cxi - nx * l),
            s2(cyi - ny * l),
            s2(0.8),
            &crev,
        );
    }
    // snout retreat arcs (accent = latest extent)
    let accent = solid(pal.accent);
    let scx = center[center.len() - 1].0;
    let scy = center[center.len() - 1].1;
    for (k, rr) in [18.0f32, 34.0, 50.0].iter().enumerate() {
        let arc = arc_pts(
            scx,
            scy,
            *rr,
            th_end - std::f32::consts::FRAC_PI_2,
            th_end + std::f32::consts::FRAC_PI_2,
            12,
        );
        if k == 0 {
            polyline(&mut pm, &sp(&arc), s2(2.0), &accent);
        } else {
            let paint = solid_a(pal.muted, if k == 1 { 0.75 } else { 0.45 });
            polyline(&mut pm, &sp(&arc), s2(1.0), &paint);
        }
    }
    // outwash plain below the terminus: braided short strokes
    let wash = solid_a(pal.muted, 0.45);
    for _ in 0..46 {
        let wx = rng.uniform_f32(150.0, 450.0);
        let wy = rng.uniform_f32((scy + 34.0).max(380.0), 548.0);
        if wy < scy + 26.0 {
            continue;
        }
        let len = rng.uniform_f32(8.0, 22.0);
        let a = rng.uniform_f32(-0.25, 0.25);
        line(
            &mut pm,
            s2(wx),
            s2(wy),
            s2(wx + len * a.cos()),
            s2(wy + len * a.sin()),
            s2(0.9),
            &wash,
        );
    }
    // tributary tongues feeding the trunk
    for sgn in [-1.0f32, 1.0] {
        let mut path = Vec::new();
        let startx = x0 + sgn * rng.uniform_f32(88.0, 118.0);
        let starty = rng.uniform_f32(120.0, 170.0);
        let joint = 3 + rng.below(5);
        let jx = center[joint.min(center.len() - 1)].0;
        let jy = center[joint.min(center.len() - 1)].1;
        path.push((startx, starty));
        path.push(((startx + jx) / 2.0 + sgn * 10.0, (starty + jy) / 2.0 + 18.0));
        path.push((jx, jy));
        polyline(&mut pm, &sp(&path), s2(2.6), &ink);
    }
    pm
}

// ===========================================================================
// 15. ANTIQUE PLATE — compass rose, rhumb web, hachured coast
// ===========================================================================

fn antique(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    let rcx = 300.0 + rng.uniform_f32(-26.0, 26.0);
    let rcy = 300.0 + rng.uniform_f32(-26.0, 26.0);

    // rhumb line web: 16 bearings to the plate edge
    let rhumb = solid_a(pal.muted, 0.5);
    let rhumb_strong = solid_a(pal.muted, 0.75);
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0;
        let dx = a.cos();
        let dy = a.sin();
        let mut t = 1e9f32;
        if dx > 1e-6 {
            t = t.min((566.0 - rcx) / dx);
        }
        if dx < -1e-6 {
            t = t.min((34.0 - rcx) / dx);
        }
        if dy > 1e-6 {
            t = t.min((566.0 - rcy) / dy);
        }
        if dy < -1e-6 {
            t = t.min((34.0 - rcy) / dy);
        }
        if !t.is_finite() || t <= 0.0 {
            t = 240.0;
        }
        let ex = rcx + dx * t;
        let ey = rcy + dy * t;
        let paint = if i % 4 == 0 { &rhumb_strong } else { &rhumb };
        line(&mut pm, s2(rcx), s2(rcy), s2(ex), s2(ey), s2(0.9), paint);
    }

    // the coastline, hachured on the sea side
    let ccx = 300.0 + rng.uniform_f32(70.0, 120.0);
    let ccy = 300.0 + rng.uniform_f32(60.0, 110.0);
    let crx = rng.uniform_f32(160.0, 190.0);
    let cry = rng.uniform_f32(130.0, 160.0);
    let coast = blob(rng, ccx, ccy, crx, cry, 0.16, 18);
    let coast_c: Vec<(f32, f32)> = coast
        .iter()
        .map(|&(x, y)| (x.clamp(42.0, 558.0), y.clamp(42.0, 558.0)))
        .collect();
    closed(&mut pm, &coast_c, 2.2, &ink);
    let hach = solid_a(pal.ink, 0.5);
    let mut hc = coast_c.clone();
    hc.push(coast_c[0]);
    hachure_ticks(&mut pm, &hc, ccx, ccy, 13.0, 6.0, 0.8, &hach);
    // land stipple
    let stip = solid_a(pal.ink, 0.22);
    let (mut bminx, mut bmaxx) = (600.0f32, 0.0f32);
    let (mut bminy, mut bmaxy) = (600.0f32, 0.0f32);
    for &(x, y) in &coast_c {
        bminx = bminx.min(x);
        bmaxx = bmaxx.max(x);
        bminy = bminy.min(y);
        bmaxy = bmaxy.max(y);
    }
    for _ in 0..700 {
        let x = rng.uniform_f32(bminx, bmaxx);
        let y = rng.uniform_f32(bminy, bmaxy);
        let dth = ((x - ccx) / ((bmaxx - bminx) / 2.0)).powi(2)
            + ((y - ccy) / ((bmaxy - bminy) / 2.0)).powi(2);
        if dth < 0.85 {
            fill_circle(&mut pm, s2(x), s2(y), s2(0.9), &stip);
        }
    }
    // small offshore islands
    for _k in 0..2 {
        let ang = rng.f64() as f32 * TAU;
        let d1 = rng.uniform_f32(210.0, 250.0);
        let d2 = rng.uniform_f32(190.0, 240.0);
        let ix = (ccx + ang.cos() * d1).clamp(60.0, 540.0);
        let iy = (ccy + ang.sin() * d2).clamp(60.0, 540.0);
        let irx = rng.uniform_f32(9.0, 16.0);
        let iry = rng.uniform_f32(7.0, 13.0);
        let isle = blob(rng, ix, iy, irx, iry, 0.25, 9);
        closed(&mut pm, &isle, 1.4, &ink);
    }

    // compass rose: tapered petals
    let r_major = [0.0f32, 20.0, 40.0, 58.0];
    let r_minor = [0.0f32, 12.0, 26.0, 38.0];
    let w_major = [8.0f32, 4.6, 2.4];
    let w_minor = [4.6f32, 2.8, 1.5];
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        let major = i % 2 == 0;
        let (rs, ws) = if major { (&r_major, &w_major) } else { (&r_minor, &w_minor) };
        let col = if major { solid(pal.ink) } else { solid(pal.muted) };
        for s in 0..3 {
            let a0x = rcx + rs[s] * a.cos();
            let a0y = rcy + rs[s] * a.sin();
            let a1x = rcx + rs[s + 1] * a.cos();
            let a1y = rcy + rs[s + 1] * a.sin();
            line(&mut pm, s2(a0x), s2(a0y), s2(a1x), s2(a1y), s2(ws[s]), &col);
        }
    }
    stroke_circle(&mut pm, s2(rcx), s2(rcy), s2(20.0), s2(0.9), &soft);
    stroke_circle(&mut pm, s2(rcx), s2(rcy), s2(40.0), s2(0.8), &soft);
    stroke_circle(&mut pm, s2(rcx), s2(rcy), s2(58.0), s2(1.1), &ink);
    fill_circle(&mut pm, s2(rcx), s2(rcy), s2(2.6), &ink);
    // rim ticks
    for i in 0..32 {
        let a = i as f32 * TAU / 32.0;
        let len = if i % 4 == 0 { 6.0 } else { 3.0 };
        line(
            &mut pm,
            s2(rcx + 58.0 * a.cos()),
            s2(rcy + 58.0 * a.sin()),
            s2(rcx + (58.0 + len) * a.cos()),
            s2(rcy + (58.0 + len) * a.sin()),
            s2(0.9),
            &soft,
        );
    }

    // cartouche (accent moment), bottom-left
    let accent = solid(pal.accent);
    stroke_rect(&mut pm, s2(58.0), s2(508.0), s2(118.0), s2(40.0), s2(1.6), &accent);
    stroke_rect(&mut pm, s2(63.0), s2(513.0), s2(108.0), s2(30.0), s2(0.8), &soft);
    for k in 0..3 {
        let yy = 517.0 + k as f32 * 10.0;
        line(&mut pm, s2(70.0), s2(yy), s2(164.0), s2(yy), s2(1.4), &accent);
    }
    pm
}

// ===========================================================================
// 16. URBAN HEAT — tone-stepped isothermal bands over the city core
// ===========================================================================

fn urban_heat(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 150usize;
    let noise = fbm(rng, n, 5, 3);
    let cx = 600.0 * rng.uniform_f32(0.42, 0.58);
    let cy = 600.0 * rng.uniform_f32(0.42, 0.58);
    let dome_r = rng.uniform_f32(150.0, 210.0);
    let mut field = vec![0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let gx = x as f32 * 600.0 / (n - 1) as f32;
            let gy = y as f32 * 600.0 / (n - 1) as f32;
            let dx = (gx - cx) / dome_r;
            let dy = (gy - cy) / dome_r;
            let dome = (-1.4 * (dx * dx + dy * dy)).exp();
            field[y * n + x] = 0.5 * noise[y * n + x] + 0.62 * dome;
        }
    }
    let qs = [0.52f64, 0.60, 0.68, 0.76, 0.83, 0.90, 0.96];
    let mut levels: Vec<f32> = qs.iter().map(|&q| quantile(&field, q)).collect();
    levels.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let zone_alphas: [f32; 8] = [0.0, 0.06, 0.12, 0.19, 0.27, 0.36, 0.46, 0.56];

    // zone index per output pixel (1200x1200)
    let mut zones: Vec<u8> = vec![0u8; 1200 * 1200];
    for py in 0..1200usize {
        let gy = py as f32 * 0.5;
        for px in 0..1200usize {
            let gx = px as f32 * 0.5;
            let v = sample_bilinear(&field, n, n, gx, gy);
            let mut z = 0u8;
            for (k, &lv) in levels.iter().enumerate() {
                if v > lv {
                    z = (k + 1) as u8;
                }
            }
            zones[py * 1200 + px] = z.min(7);
        }
    }
    // ink wash pass + hot-core accent pass
    let cov_ink: Vec<u8> = zones
        .iter()
        .map(|&z| (zone_alphas[z as usize] * 255.0).round() as u8)
        .collect();
    blit_coverage(&mut pm, &cov_ink, 1200, 1200, 0, 0, pal.ink);
    let cov_acc: Vec<u8> = zones
        .iter()
        .map(|&z| {
            if z >= 6 {
                ((zone_alphas[z as usize] - 0.30).max(0.0) * 255.0).round() as u8
            } else {
                0
            }
        })
        .collect();
    blit_coverage(&mut pm, &cov_acc, 1200, 1200, 0, 0, pal.accent);

    // iso lines over the wash
    let k = 600.0 / (n - 1) as f32;
    let ink = solid(pal.ink);
    let hot_from = levels.len().saturating_sub(2);
    for (zi, &lv) in levels.iter().enumerate() {
        let segs = contour_segments(&field, n, n, lv);
        if segs.is_empty() {
            continue;
        }
        let paint = if zi >= hot_from {
            solid(pal.accent)
        } else {
            solid(lerp(pal.ink, pal.muted, 0.45))
        };
        let w = if zi >= hot_from { 1.4 } else { 0.9 };
        for s in &segs {
            line(
                &mut pm,
                s2(s.0 * k),
                s2(s.1 * k),
                s2(s.2 * k),
                s2(s.3 * k),
                s2(w),
                &paint,
            );
        }
    }

    // the city skeleton: radial avenues + ring roads in the core
    let skel = solid_a(pal.muted, 0.5);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + 0.3;
        line(
            &mut pm,
            s2(cx + 18.0 * a.cos()),
            s2(cy + 18.0 * a.sin()),
            s2(cx + 112.0 * a.cos()),
            s2(cy + 112.0 * a.sin()),
            s2(0.9),
            &skel,
        );
    }
    for rr in [56.0f32, 96.0] {
        stroke_circle(&mut pm, s2(cx), s2(cy), s2(rr), s2(0.9), &skel);
    }

    // thermometer stations
    let st = solid(pal.ink);
    for _ in 0..4 {
        let a = rng.f64() as f32 * TAU;
        let d = rng.uniform_f32(150.0, 240.0);
        let sx = (cx + d * a.cos()).clamp(60.0, 540.0);
        let sy = (cy + d * a.sin()).clamp(60.0, 540.0);
        fill_circle(&mut pm, s2(sx), s2(sy), s2(1.8), &st);
        line(&mut pm, s2(sx - 4.0), s2(sy), s2(sx + 4.0), s2(sy), s2(0.9), &st);
        line(&mut pm, s2(sx), s2(sy - 4.0), s2(sx), s2(sy + 4.0), s2(0.9), &st);
    }

    // tone-scale legend, bottom-right
    let mut ly = 470.0;
    for zi in (1..8).rev() {
        let a = zone_alphas[zi];
        let paint = solid_a(pal.ink, a);
        fill_rect(&mut pm, s2(534.0), s2(ly), s2(15.0), s2(13.0), &paint);
        stroke_rect(&mut pm, s2(534.0), s2(ly), s2(15.0), s2(13.0), s2(0.7), &st);
        ly -= 16.0;
    }
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);
    pm
}

// ===========================================================================
// 17. LAND OFFICE — PLSS section grid with meander river
// ===========================================================================

fn cadastral_grid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    let x0 = 44.0f32;
    let x1 = 556.0f32;
    // divide the span evenly so the grid lands on both edges
    let nsec = (((x1 - x0) / 30.5f32).round() as usize).max(8);
    let sec = (x1 - x0) / nsec as f32;
    let minor = solid_a(lerp(pal.ink, pal.muted, 0.4), 0.6);
    // section lines
    for i in 0..=nsec {
        let x = x0 + i as f32 * sec;
        let township = i % 5 == 0;
        let (w, paint) = if township { (2.0, &ink) } else { (0.8, &minor) };
        line(&mut pm, s2(x), s2(x0), s2(x), s2(x1), s2(w), paint);
        line(&mut pm, s2(x0), s2(x), s2(x1), s2(x), s2(w), paint);
    }
    // principal meridian + baseline (heavier, doubled)
    let mid = 2 + rng.below(((nsec - 4) / 5).max(1));
    let pm_x = x0 + mid as f32 * sec;
    let bl_y = x0 + (mid + 5 - rng.below(3)) as f32 * sec;
    let dbl = solid_a(pal.muted, 0.6);
    line(&mut pm, s2(pm_x), s2(x0), s2(pm_x), s2(x1), s2(3.2), &ink);
    line(&mut pm, s2(pm_x + 4.0), s2(x0), s2(pm_x + 4.0), s2(x1), s2(0.8), &dbl);
    line(&mut pm, s2(x0), s2(bl_y), s2(x1), s2(bl_y), s2(3.2), &ink);
    line(&mut pm, s2(x0), s2(bl_y + 4.0), s2(x1), s2(bl_y + 4.0), s2(0.8), &dbl);

    // quarter-section subdivision in some sections
    let quarter = solid_a(pal.muted, 0.45);
    for i in 0..nsec {
        for j in 0..nsec {
            if !rng.bernoulli(0.22) {
                continue;
            }
            let sx = x0 + i as f32 * sec;
            let sy = x0 + j as f32 * sec;
            line(&mut pm, s2(sx + sec / 2.0), s2(sy), s2(sx + sec / 2.0), s2(sy + sec), s2(0.7), &quarter);
            line(&mut pm, s2(sx), s2(sy + sec / 2.0), s2(sx + sec), s2(sy + sec / 2.0), s2(0.7), &quarter);
        }
    }
    // a few sections are state land: stipple
    let stip = solid_a(pal.ink, 0.13);
    for _ in 0..3 {
        let i = rng.below(nsec);
        let j = rng.below(nsec);
        let sx = x0 + i as f32 * sec;
        let sy = x0 + j as f32 * sec;
        for _ in 0..34 {
            let px = rng.uniform_f32(sx + 2.0, sx + sec - 2.0);
            let py = rng.uniform_f32(sy + 2.0, sy + sec - 2.0);
            fill_circle(&mut pm, s2(px), s2(py), s2(1.0), &stip);
        }
    }
    // township corner monuments
    for i in (0..=nsec).step_by(5) {
        for j in (0..=nsec).step_by(5) {
            let x = x0 + i as f32 * sec;
            let y = x0 + j as f32 * sec;
            if x > x1 - 1.0 || y > x1 - 1.0 {
                continue;
            }
            stroke_circle(&mut pm, s2(x), s2(y), s2(2.6), s2(0.9), &ink);
            fill_circle(&mut pm, s2(x), s2(y), s2(0.7), &ink);
        }
    }

    // the meander line: a river crossing the survey (accent moment)
    let accent = solid(pal.accent);
    let ph = rng.f64() as f32 * TAU;
    let amp = rng.uniform_f32(26.0, 44.0);
    let kf = rng.uniform_f32(0.014, 0.024);
    let rise = rng.uniform_f32(0.45, 0.75);
    let rv0 = rng.uniform_f32(60.0, 140.0);
    let mut river: Vec<(f32, f32)> = Vec::new();
    let mut rx = 90.0;
    while rx <= 520.0 {
        let ry = (rv0 + (rx - 90.0) * rise + amp * (rx * kf + ph).sin()).min(540.0);
        river.push((rx, ry));
        rx += 8.0;
    }
    polyline(&mut pm, &sp(&river), s2(2.0), &accent);
    // meander posts
    let mut mi = 0usize;
    while mi < river.len() {
        line(
            &mut pm,
            s2(river[mi].0),
            s2(river[mi].1 - 4.0),
            s2(river[mi].0),
            s2(river[mi].1 + 4.0),
            s2(1.0),
            &accent,
        );
        mi += 3;
    }
    pm
}

// ===========================================================================
// 18. VOLCANO MAP — concentric hazard zones, lahars, bench ticks
// ===========================================================================

fn volcano(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    let cx = 600.0 * rng.uniform_f32(0.44, 0.56);
    let cy = 600.0 * rng.uniform_f32(0.44, 0.56);
    let rings = [34.0f32, 68.0, 104.0, 142.0, 182.0, 224.0];
    let band_alpha = [0.30f32, 0.24, 0.185, 0.14, 0.09, 0.05];

    // regional faint rings first (fill the corners)
    for rr in [262.0f32, 300.0] {
        let ring = blob(rng, cx, cy, rr, rr * 0.96, 0.05, 26);
        let paint = solid_a(pal.muted, 0.22);
        closed(&mut pm, &ring, 0.9, &paint);
    }

    // hazard zone washes (stipple bands)
    for k in 0..rings.len() {
        let outer = if k + 1 < rings.len() {
            rings[k + 1]
        } else {
            rings[rings.len() - 1] + 40.0
        };
        let paint = solid_a(pal.ink, band_alpha[k]);
        let nd = (260 - k as i32 * 28).max(60);
        for _ in 0..nd {
            let a = rng.f64() as f32 * TAU;
            let rr = rng.uniform_f32(rings[k], outer);
            let px = cx + rr * a.cos();
            let py = cy + rr * a.sin() * 0.97;
            if px > 44.0 && px < 556.0 && py > 44.0 && py < 556.0 {
                fill_circle(&mut pm, s2(px), s2(py), s2(1.1), &paint);
            }
        }
    }
    // hazard rings
    for (k, &rr) in rings.iter().enumerate() {
        let ring = blob(rng, cx, cy, rr, rr * 0.97, 0.06, 22);
        let paint = solid(lerp(pal.ink, pal.muted, 0.5 - (k as f64) * 0.07));
        closed(&mut pm, &ring, if k < 2 { 1.7 } else { 1.2 }, &paint);
    }
    // crater rim: double ring + radial ticks
    let rim = blob(rng, cx, cy, 30.0, 28.0, 0.14, 14);
    closed(&mut pm, &rim, 2.6, &ink);
    let rim2 = blob(rng, cx, cy, 21.0, 19.5, 0.14, 14);
    closed(&mut pm, &rim2, 1.1, &ink);
    let mut rimc = rim.clone();
    rimc.push(rim[0]);
    let hach = solid_a(pal.ink, 0.7);
    hachure_ticks(&mut pm, &rimc, cx, cy, 11.0, 5.0, 0.9, &hach);
    // crater floor dot
    fill_circle(&mut pm, s2(cx), s2(cy), s2(2.0), &ink);

    // radial lahar paths down to the plate edge
    let lahar_fill = solid_a(pal.ink, 0.16);
    let lahar_edge = solid_a(pal.muted, 0.8);
    let nlahar = 1 + rng.below(3);
    for _ in 0..nlahar {
        let a0 = std::f32::consts::FRAC_PI_2 + rng.uniform_f32(-0.9, 0.9);
        let mut p = (cx + 30.0 * a0.cos(), cy + 30.0 * a0.sin());
        let mut path = vec![p];
        let mut a = a0;
        for _ in 0..7 {
            a += rng.uniform_f32(-0.16, 0.16);
            let step = rng.uniform_f32(48.0, 74.0);
            let q = (p.0 + a.cos() * step, p.1 + a.sin() * step);
            path.push(q);
            p = q;
            if p.0 < 60.0 || p.0 > 540.0 || p.1 < 60.0 || p.1 > 540.0 {
                break;
            }
        }
        polyline(&mut pm, &sp(&path), s2(7.0), &lahar_fill);
        polyline(&mut pm, &sp(&path), s2(0.9), &lahar_edge);
        // chevron arrowhead at the terminus
        if path.len() >= 2 {
            let (tx, ty) = *path.last().unwrap();
            let (qx, qy) = path[path.len() - 2];
            let a = (ty - qy).atan2(tx - qx);
            for sgn in [-1.0f32, 1.0] {
                let ha = a + std::f32::consts::PI + sgn * 0.5;
                line(
                    &mut pm,
                    s2(tx),
                    s2(ty),
                    s2(tx + ha.cos() * 9.0),
                    s2(ty + ha.sin() * 9.0),
                    s2(1.3),
                    &lahar_edge,
                );
            }
        }
    }

    // secondary vents
    for _ in 0..2 + rng.below(2) {
        let a = rng.f64() as f32 * TAU;
        let d = rng.uniform_f32(70.0, 130.0);
        let vx = (cx + d * a.cos()).clamp(70.0, 530.0);
        let vy = (cy + d * a.sin()).clamp(70.0, 530.0);
        let tri = arc_pts(vx, vy, 7.0, 0.0, TAU, 3);
        let mut tp = sp(&tri);
        if let Some(f) = tp.first().copied() {
            tp.push(f);
        }
        polyline(&mut pm, &tp, s2(1.2), &ink);
        stroke_circle(&mut pm, s2(vx), s2(vy), s2(12.0), s2(0.8), &soft);
    }

    // sector gate: one arc in accent (the exclusion boundary)
    let accent = solid(pal.accent);
    let gate_r = rings[3];
    let a0 = rng.f64() as f32 * TAU;
    let gate = arc_pts(cx, cy, gate_r, a0, a0 + 0.75, 18);
    polyline(&mut pm, &sp(&gate), s2(2.4), &accent);
    for &aa in &[a0, a0 + 0.75] {
        line(
            &mut pm,
            s2(cx + (gate_r - 6.0) * aa.cos()),
            s2(cy + (gate_r - 6.0) * aa.sin()),
            s2(cx + (gate_r + 6.0) * aa.cos()),
            s2(cy + (gate_r + 6.0) * aa.sin()),
            s2(1.2),
            &accent,
        );
    }
    pm
}

// ===========================================================================
// 19. BATHYMETRY — contour field with a hatched trench
// ===========================================================================

fn ocean_floor(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 210usize;
    let mut field = fbm(rng, n, 5, 3);
    let ink = solid(pal.ink);
    let faint = solid_a(pal.muted, 0.22);
    graticule(&mut pm, 5, 5, &faint);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // the trench: a curve carved into the field
    let ty0 = rng.uniform_f32(200.0, 400.0);
    let ty1 = rng.uniform_f32(200.0, 400.0);
    let trad = rng.uniform_f32(-0.2, 0.2);
    let path = quad_edge_points(36.0, ty0, 564.0, ty1, trad, 90);
    let ks = 600.0 / (n - 1) as f32;
    for j in 0..n {
        for i in 0..n {
            let gx = i as f32 * ks;
            let gy = j as f32 * ks;
            let mut bd = 1e12f32;
            for p in &path {
                let d = (gx - p.0) * (gx - p.0) + (gy - p.1) * (gy - p.1);
                if d < bd {
                    bd = d;
                }
            }
            let bump = (-bd / (34.0 * 34.0)).exp();
            field[j * n + i] -= 0.55 * bump;
        }
    }
    // abyssal plain contours
    let levels = contour_levels(&field, &[0.08, 0.20, 0.32, 0.44, 0.56, 0.68, 0.80, 0.92]);
    for (zi, &lv) in levels.iter().enumerate() {
        let segs = contour_segments(&field, n, n, lv);
        let paint = solid_a(lerp(pal.ink, pal.muted, (zi as f64) * 0.08), 0.85);
        for s in &segs {
            line(
                &mut pm,
                s2(s.0 * ks),
                s2(s.1 * ks),
                s2(s.2 * ks),
                s2(s.3 * ks),
                s2(0.85),
                &paint,
            );
        }
    }

    // the trench hatch (accent moment): perpendicular strokes along the axis
    let accent = solid(pal.accent);
    let step = 6.0f32;
    let mut d_acc = 0.0f32;
    for w in path.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        let dx = x1 - x0;
        let dy = y1 - y0;
        let l = (dx * dx + dy * dy).sqrt();
        if l < 1e-6 {
            continue;
        }
        let ux = dx / l;
        let uy = dy / l;
        let mut pos = 0.0f32;
        while pos < l {
            let stepx = (step - d_acc).min(l - pos);
            pos += stepx;
            d_acc += stepx;
            if d_acc >= step - 0.25 {
                d_acc = 0.0;
                let px = x0 + ux * pos;
                let py = y0 + uy * pos;
                let hl = 17.0;
                line(
                    &mut pm,
                    s2(px - uy * hl),
                    s2(py + ux * hl),
                    s2(px + uy * hl),
                    s2(py - ux * hl),
                    s2(1.6),
                    &accent,
                );
            }
        }
    }
    // trench axis line
    let axis = solid_a(pal.accent, 0.7);
    polyline(&mut pm, &sp(&path), s2(1.1), &axis);

    // seamounts: small double circles on the plain
    let high = quantile(&field, 0.82);
    let mut placed = 0;
    let mut tries = 0;
    while placed < 5 && tries < 300 {
        tries += 1;
        let gx = rng.uniform_f32(70.0, 530.0);
        let gy = rng.uniform_f32(70.0, 530.0);
        if sample_bilinear(&field, n, n, gx, gy) > high {
            placed += 1;
            stroke_circle(&mut pm, s2(gx), s2(gy), s2(4.2), s2(0.9), &ink);
            stroke_circle(&mut pm, s2(gx), s2(gy), s2(7.4), s2(0.7), &soft);
            fill_circle(&mut pm, s2(gx), s2(gy), s2(1.0), &ink);
        }
    }
    // plain stipple
    let stip = solid_a(pal.muted, 0.30);
    for _ in 0..240 {
        let gx = rng.uniform_f32(50.0, 550.0);
        let gy = rng.uniform_f32(50.0, 550.0);
        fill_circle(&mut pm, s2(gx), s2(gy), s2(0.8), &stip);
    }
    pm
}

// ===========================================================================
// 20. FORTIFICATION PLAN — bastion trace with glacis rings
// ===========================================================================

fn border_fort(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    let cx = 300.0;
    let cy = 300.0 + rng.uniform_f32(-14.0, 14.0);
    let nb = 5 + rng.below(3); // 5..7 bastions
    let big_r = rng.uniform_f32(178.0, 200.0);
    let cur_r = big_r * rng.uniform_f32(0.66, 0.74);
    let rot0 = rng.f64() as f32 * TAU;
    let span = TAU / nb as f32;

    // trace: bastion tip (with shoulders) + recessed curtain midpoints
    let mut trace: Vec<(f32, f32)> = Vec::new();
    for i in 0..nb {
        let at = rot0 + i as f32 * span;
        let mid = at + span / 2.0;
        // shoulder points flanking the tip
        for s in [-1.0f32, 1.0] {
            let aa = at + s * span * 0.13;
            trace.push((cx + big_r * 0.90 * aa.cos(), cy + big_r * 0.90 * aa.sin()));
        }
        trace.push((cx + big_r * at.cos(), cy + big_r * at.sin()));
        for s in [-1.0f32, 1.0] {
            let aa = at + s * span * 0.13;
            trace.push((cx + big_r * 0.90 * aa.cos(), cy + big_r * 0.90 * aa.sin()));
        }
        trace.push((cx + cur_r * mid.cos(), cy + cur_r * mid.sin()));
    }
    closed(&mut pm, &trace, 3.0, &ink);

    // scale polygon about the centroid
    let scale_poly = |pts: &[(f32, f32)], f: f32| -> Vec<(f32, f32)> {
        let mut mx = 0.0;
        let mut my = 0.0;
        for p in pts {
            mx += p.0;
            my += p.1;
        }
        mx /= pts.len() as f32;
        my /= pts.len() as f32;
        pts.iter()
            .map(|&(x, y)| (mx + (x - mx) * f, my + (y - my) * f))
            .collect()
    };
    // glacis rings: dashed, then a solid counterscarp
    let div = solid_a(pal.muted, 0.7);
    for f in [1.24f32, 1.50] {
        let ring = scale_poly(&trace, f);
        let mut rc = ring.clone();
        rc.push(ring[0]);
        dashed_polyline(&mut pm, &rc, 1.0, &div, 7.0, 5.0);
    }
    let cs = scale_poly(&trace, 1.62);
    closed(&mut pm, &cs, 1.2, &soft);

    // moat stipple between trace and first glacis
    let stip = solid_a(pal.ink, 0.20);
    for _ in 0..620 {
        let a = rng.f64() as f32 * TAU;
        let rr = rng.uniform_f32(big_r * 1.02, big_r * 1.22);
        let px = cx + rr * a.cos();
        let py = cy + rr * a.sin();
        if px > 44.0 && px < 556.0 && py > 44.0 && py < 556.0 {
            fill_circle(&mut pm, s2(px), s2(py), s2(1.0), &stip);
        }
    }
    // ravelins at two curtains
    let nrav = 2 + rng.below(2);
    for k in 0..nrav {
        let i = (rng.below(nb) as usize + k) % nb;
        let mid = rot0 + i as f32 * span + span / 2.0;
        let apex = (cx + big_r * 1.18 * mid.cos(), cy + big_r * 1.18 * mid.sin());
        let b1 = (
            cx + cur_r * 1.06 * (mid - span * 0.09).cos(),
            cy + cur_r * 1.06 * (mid - span * 0.09).sin(),
        );
        let b2 = (
            cx + cur_r * 1.06 * (mid + span * 0.09).cos(),
            cy + cur_r * 1.06 * (mid + span * 0.09).sin(),
        );
        let rav = [b1, apex, b2];
        let mut rp = sp(&rav);
        if let Some(f) = rp.first().copied() {
            rp.push(f);
        }
        polyline(&mut pm, &rp, s2(1.6), &ink);
    }
    // inner citadel: rotated square + well
    let sq_r = rng.uniform_f32(52.0, 64.0);
    let sq_ang = rot0 * 0.5;
    let mut sq = Vec::new();
    for j in 0..4 {
        let a = sq_ang + j as f32 * TAU / 4.0;
        sq.push((cx + sq_r * a.cos(), cy + sq_r * a.sin()));
    }
    closed(&mut pm, &sq, 1.6, &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(15.0), s2(1.1), &ink);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(3.0), &ink);

    // one bastion highlighted (accent moment)
    let accent = solid(pal.accent);
    let at0 = rot0 + rng.below(nb) as f32 * span;
    let bx = cx + big_r * at0.cos();
    let by = cy + big_r * at0.sin();
    stroke_circle(&mut pm, s2(bx), s2(by), s2(9.0), s2(1.8), &accent);
    fill_circle(&mut pm, s2(bx), s2(by), s2(2.4), &accent);

    // covered-way ticks on the counterscarp
    let mut csc = cs.clone();
    csc.push(cs[0]);
    let hach = solid_a(pal.muted, 0.6);
    hachure_ticks(&mut pm, &csc, cx, cy, 26.0, 5.0, 0.8, &hach);
    pm
}

// ===========================================================================
// 21. TREASURE MAP — restrained: dashed route, X mark, hachured coast
// ===========================================================================

fn pirate(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(pal.muted, 0.2);
    graticule(&mut pm, 4, 4, &faint);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // the coast: a headland claiming the left of the plate
    let ccx = 130.0;
    let ccy = 300.0 + rng.uniform_f32(-40.0, 40.0);
    let cry = rng.uniform_f32(210.0, 250.0);
    let coast = blob(rng, ccx, ccy, 128.0, cry, 0.14, 18);
    let coast_c: Vec<(f32, f32)> = coast
        .iter()
        .map(|&(x, y)| (x.clamp(42.0, 558.0), y.clamp(42.0, 558.0)))
        .collect();
    closed(&mut pm, &coast_c, 2.4, &ink);
    let hach = solid_a(pal.ink, 0.55);
    let mut hc = coast_c.clone();
    hc.push(coast_c[0]);
    hachure_ticks(&mut pm, &hc, ccx, ccy, 14.0, 7.0, 0.9, &hach);
    // land stipple
    let stip = solid_a(pal.ink, 0.18);
    for _ in 0..420 {
        let a = rng.f64() as f32 * TAU;
        let rr = rng.uniform_f32(0.0, 1.0).sqrt();
        let px = ccx + 112.0 * rr * a.cos();
        let py = ccy + (cry - 8.0) * rr * a.sin();
        if px > 42.0 && px < 558.0 && py > 42.0 && py < 558.0 {
            fill_circle(&mut pm, s2(px), s2(py), s2(0.9), &stip);
        }
    }
    // small islands to the east
    for _ in 0..2 {
        let ix = rng.uniform_f32(300.0, 500.0);
        let iy = rng.uniform_f32(90.0, 480.0);
        let ir = rng.uniform_f32(8.0, 15.0);
        let isle = blob(rng, ix, iy, ir, ir * 0.8, 0.24, 9);
        closed(&mut pm, &isle, 1.4, &ink);
        for _ in 0..10 {
            let a = rng.f64() as f32 * TAU;
            let rr = ir * rng.uniform_f32(0.1, 0.6);
            fill_circle(
                &mut pm,
                s2(ix + rr * a.cos()),
                s2(iy + rr * a.sin()),
                s2(0.8),
                &stip,
            );
        }
    }

    // the route (accent moment): anchor -> three legs -> the X
    let start = (498.0, 486.0);
    let p1 = (438.0, 428.0);
    let p2 = (468.0, 344.0);
    let p3 = (396.0, 296.0);
    let xmark = (446.0, 214.0);
    let accent = solid(pal.accent);
    let mut route: Vec<(f32, f32)> = Vec::new();
    for (a, b) in [(start, p1), (p1, p2), (p2, p3), (p3, xmark)] {
        let rad = rng.uniform_f32(-0.22, 0.22);
        let leg = quad_edge_points(a.0, a.1, b.0, b.1, rad, 22);
        if let Some(first) = leg.first() {
            if route.is_empty() {
                route.push(*first);
            }
        }
        route.extend(leg.iter().skip(1).copied());
    }
    dashed_polyline(&mut pm, &route, 2.0, &accent, 9.0, 6.0);
    // waypoints
    for &p in &[p1, p2, p3] {
        fill_circle(&mut pm, s2(p.0), s2(p.1), s2(1.8), &ink);
    }
    // the anchor start
    stroke_circle(&mut pm, s2(start.0), s2(start.1), s2(6.0), s2(1.4), &ink);
    fill_circle(&mut pm, s2(start.0), s2(start.1), s2(1.6), &ink);
    line(&mut pm, s2(start.0), s2(start.1 - 6.0), s2(start.0), s2(start.1 + 6.0), s2(1.0), &soft);
    // X marks the spot
    let (xx, xy) = xmark;
    line(&mut pm, s2(xx - 13.0), s2(xy - 13.0), s2(xx + 13.0), s2(xy + 13.0), s2(3.2), &accent);
    line(&mut pm, s2(xx - 13.0), s2(xy + 13.0), s2(xx + 13.0), s2(xy - 13.0), s2(3.2), &accent);
    stroke_circle(&mut pm, s2(xx), s2(xy), s2(21.0), s2(0.9), &soft);

    // compass tick, top-right
    line(&mut pm, s2(528.0), s2(84.0), s2(528.0), s2(60.0), s2(1.4), &ink);
    stroke_circle(&mut pm, s2(528.0), s2(92.0), s2(5.0), s2(1.0), &soft);
    pm
}

// ===========================================================================
// 22. SHORELINE STUDY — successive erosion arcs of a retreating spit
// ===========================================================================

fn shore(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(pal.muted, 0.18);
    graticule(&mut pm, 4, 4, &faint);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // spit centreline
    let y0 = rng.uniform_f32(140.0, 220.0);
    let y1 = rng.uniform_f32(330.0, 400.0);
    let trad = rng.uniform_f32(0.12, 0.3);
    let path = quad_edge_points(38.0, y0, 512.0, y1, trad, 56);
    let np = path.len();
    // normals pointing to open water (lower-right)
    let mut normals: Vec<(f32, f32)> = Vec::with_capacity(np);
    for i in 0..np {
        let a = path[i.saturating_sub(1)];
        let b = path[(i + 1).min(np - 1)];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        let mut nx = -dy / l;
        let mut ny = dx / l;
        if nx + ny < 0.0 {
            nx = -nx;
            ny = -ny;
        }
        normals.push((nx, ny));
    }
    // tangent at the tip (for arc extensions)
    let (ta, tb) = (path[np - 2], path[np - 1]);
    let tdx = tb.0 - ta.0;
    let tdy = tb.1 - ta.1;
    let tl = (tdx * tdx + tdy * tdy).sqrt().max(1e-6);
    let (tux, tuy) = (tdx / tl, tdy / tl);

    let narc = 6 + rng.below(2);
    for k in 0..narc {
        let phase = rng.f64() as f32 * TAU;
        let wamp = rng.uniform_f32(3.0, 7.0);
        let wfreq = rng.uniform_f32(0.18, 0.3);
        let off = k as f32 * 17.0;
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(np + 4);
        for i in 0..np {
            let wob = wamp * (i as f32 * wfreq + phase).sin();
            pts.push((
                path[i].0 + normals[i].0 * off + tux * wob * 0.3,
                path[i].1 + normals[i].1 * off + tuy * wob * 0.3,
            ));
        }
        // older arcs extend beyond the current tip (the spit was longer)
        if k > 0 {
            for j in 1..=3 {
                let ext = k as f32 * 9.0 * j as f32 / 3.0;
                let last = *pts.last().unwrap();
                pts.push((last.0 + tux * ext, last.1 + tuy * ext));
            }
        }
        if k == 0 {
            polyline(&mut pm, &sp(&pts), s2(2.4), &ink);
        } else {
            let t = 1.0 - k as f32 / narc as f32;
            let paint = solid_a(pal.muted, (0.75 * t * t).max(0.12));
            polyline(&mut pm, &sp(&pts), s2(1.1), &paint);
        }
        // date tick at the arc tip
        let tip = *pts.last().unwrap();
        let nvec = normals[np - 1];
        let tickp = solid_a(pal.muted, 0.7);
        line(
            &mut pm,
            s2(tip.0 - nvec.0 * 5.0),
            s2(tip.1 - nvec.1 * 5.0),
            s2(tip.0 + nvec.0 * 5.0),
            s2(tip.1 + nvec.1 * 5.0),
            s2(0.9),
            &tickp,
        );
    }

    // retreat arrows at the tip (accent moment)
    let accent = solid(pal.accent);
    let tip = path[np - 1];
    let nv = normals[np - 1];
    for j in 0..2 {
        let sx = tip.0 - tux * j as f32 * 16.0;
        let sy = tip.1 - tuy * j as f32 * 16.0;
        let ex = sx + nv.0 * 26.0;
        let ey = sy + nv.1 * 26.0;
        line(&mut pm, s2(sx), s2(sy), s2(ex), s2(ey), s2(1.6), &accent);
        let aa = nv.1.atan2(-nv.0);
        for sgn in [-1.0f32, 1.0] {
            let ha = aa + std::f32::consts::PI + sgn * 0.5;
            line(
                &mut pm,
                s2(ex),
                s2(ey),
                s2(ex + ha.cos() * 6.0),
                s2(ey + ha.sin() * 6.0),
                s2(1.4),
                &accent,
            );
        }
    }

    // land stipple on the inner side
    let stip = solid_a(pal.ink, 0.14);
    for i in (0..np).step_by(2) {
        for _ in 0..3 {
            let d = -rng.uniform_f32(10.0, 40.0);
            let px = path[i].0 + normals[i].0 * d;
            let py = path[i].1 + normals[i].1 * d;
            if px > 40.0 && px < 558.0 && py > 40.0 && py < 558.0 {
                fill_circle(&mut pm, s2(px), s2(py), s2(0.9), &stip);
            }
        }
    }
    // depth contours further out
    for off in [narc as f32 * 17.0 + 26.0, narc as f32 * 17.0 + 60.0] {
        let mut pts = Vec::new();
        for i in 0..np {
            pts.push((path[i].0 + normals[i].0 * off, path[i].1 + normals[i].1 * off));
        }
        let paint = solid_a(pal.muted, 0.25);
        polyline(&mut pm, &sp(&pts), s2(0.8), &paint);
    }
    pm
}

// ===========================================================================
// 23. LIGHT SWEEP — lighthouse beam sectors with range arcs
// ===========================================================================

fn lighthouse(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    let lx = 300.0 + rng.uniform_f32(-40.0, 40.0);
    let ly = 508.0;
    let lan_y = ly - 42.0;

    // horizon + sea
    let sea = solid_a(pal.muted, 0.5);
    line(&mut pm, s2(34.0), s2(ly), s2(566.0), s2(ly), s2(1.1), &sea);
    let wave = solid_a(pal.muted, 0.35);
    for _ in 0..26 {
        let wx = rng.uniform_f32(50.0, 550.0);
        let wy = rng.uniform_f32(ly + 8.0, 560.0);
        let len = rng.uniform_f32(7.0, 18.0);
        line(&mut pm, s2(wx), s2(wy), s2(wx + len), s2(wy), s2(0.9), &wave);
    }

    // beam sectors: fans of rays with a glow ramp
    let nsec = 3;
    let c0 = -std::f32::consts::FRAC_PI_2;
    let spread = rng.uniform_f32(0.5, 0.72);
    for s in 0..nsec {
        let center = c0 + (s as f32 - 1.0) * spread * 1.7;
        let half = rng.uniform_f32(0.26, 0.4);
        let rays = 13;
        let len = rng.uniform_f32(390.0, 450.0);
        for r in 0..rays {
            let t = (r as f32 / (rays - 1) as f32) * 2.0 - 1.0; // -1..1
            let a = center + t * half;
            let glow = 1.0 - t.abs();
            let alpha = 0.05 + 0.26 * glow * glow;
            let paint = solid_a(pal.ink, alpha);
            let ex = (lx + len * a.cos()).clamp(36.0, 564.0);
            let ey = (lan_y + len * a.sin()).clamp(36.0, 564.0);
            line(&mut pm, s2(lx), s2(lan_y), s2(ex), s2(ey), s2(1.2), &paint);
        }
        // sector boundary rays, slightly stronger
        let edge = solid_a(pal.ink, 0.4);
        for sgn in [-1.0f32, 1.0] {
            let a = center + sgn * half;
            let ex = (lx + len * a.cos()).clamp(36.0, 564.0);
            let ey = (lan_y + len * a.sin()).clamp(36.0, 564.0);
            line(&mut pm, s2(lx), s2(lan_y), s2(ex), s2(ey), s2(0.9), &edge);
        }
    }

    // range arcs (one in accent)
    let accent = solid(pal.accent);
    for (k, rr) in [130.0f32, 210.0, 290.0].iter().enumerate() {
        let arc = arc_pts(lx, lan_y, *rr, c0 - 1.0, c0 + 1.0, 26);
        if k == 1 {
            dashed_polyline(&mut pm, &arc, 1.8, &accent, 10.0, 7.0);
        } else {
            let paint = solid_a(pal.muted, 0.6);
            dashed_polyline(&mut pm, &arc, 1.0, &paint, 6.0, 5.0);
        }
    }

    // the tower
    line(&mut pm, s2(lx), s2(ly - 6.0), s2(lx), s2(lan_y + 8.0), s2(5.0), &ink);
    for k in 0..2 {
        let yy = lan_y + 14.0 + k as f32 * 9.0;
        line(&mut pm, s2(lx - 4.0), s2(yy), s2(lx + 4.0), s2(yy), s2(1.2), &ink);
    }
    stroke_circle(&mut pm, s2(lx), s2(ly), s2(7.0), s2(1.2), &ink);
    // lantern room
    fill_circle(&mut pm, s2(lx), s2(lan_y), s2(4.4), &accent);
    stroke_circle(&mut pm, s2(lx), s2(lan_y), s2(8.0), s2(1.4), &ink);

    // rocks at the horizon
    for k in 0..2 {
        let rx = lx + if k == 0 { -70.0 } else { 88.0 } + rng.uniform_f32(-10.0, 10.0);
        let rock = blob(rng, rx, ly - 3.0, 9.0, 5.0, 0.25, 7);
        closed(&mut pm, &rock, 1.2, &ink);
    }
    pm
}

// ===========================================================================
// 24. TRIANGULATION NET — stations, rays, baseline
// ===========================================================================

fn survey(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // crosshair graticule (triangulation sheets carry small crosses)
    let cross = solid_a(pal.muted, 0.35);
    for gx in 1..7 {
        for gy in 1..7 {
            let x = 34.0 + 532.0 * gx as f32 / 7.0;
            let y = 34.0 + 532.0 * gy as f32 / 7.0;
            line(&mut pm, s2(x - 5.0), s2(y), s2(x + 5.0), s2(y), s2(0.8), &cross);
            line(&mut pm, s2(x), s2(y - 5.0), s2(x), s2(y + 5.0), s2(0.8), &cross);
        }
    }

    // stations: jittered 4x4
    let mut st: Vec<(f32, f32)> = Vec::new();
    let rows = [110.0f32, 205.0, 310.0, 462.0];
    for &ry in &rows {
        for c in 0..4 {
            st.push((
                110.0 + c as f32 * 127.0 + rng.uniform_f32(-24.0, 24.0),
                ry + rng.uniform_f32(-18.0, 18.0),
            ));
        }
    }
    // edges: each station to its 3 nearest (dedup)
    let mut seen = std::collections::HashSet::<(usize, usize)>::new();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for i in 0..st.len() {
        let mut cand: Vec<(f32, usize)> = (0..st.len())
            .filter(|&j| j != i)
            .map(|j| {
                let d = (st[i].0 - st[j].0).powi(2) + (st[i].1 - st[j].1).powi(2);
                (d, j)
            })
            .collect();
        cand.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for &(_, j) in cand.iter().take(3) {
            let key = (i.min(j), i.max(j));
            if seen.insert(key) {
                edges.push(key);
            }
        }
    }
    let ray = solid_a(pal.ink, 0.75);
    for &(i, j) in &edges {
        let d = ((st[i].0 - st[j].0).powi(2) + (st[i].1 - st[j].1).powi(2)).sqrt();
        let w = if d > 240.0 { 1.4 } else { 0.9 };
        line(&mut pm, s2(st[i].0), s2(st[i].1), s2(st[j].0), s2(st[j].1), s2(w), &ray);
    }

    // the baseline (accent moment): longest span among the bottom row
    let bottom: Vec<usize> = (0..st.len()).filter(|&i| st[i].1 > 420.0).collect();
    let (mut ba, mut bb) = (0usize, 1usize);
    if bottom.len() >= 2 {
        let mut bestd = -1.0f32;
        for a in 0..bottom.len() {
            for b in (a + 1)..bottom.len() {
                let d = (st[bottom[a]].0 - st[bottom[b]].0).abs();
                if d > bestd {
                    bestd = d;
                    ba = bottom[a];
                    bb = bottom[b];
                }
            }
        }
    }
    let accent = solid(pal.accent);
    let (ax, ay) = st[ba];
    let (bx, by) = st[bb];
    line(&mut pm, s2(ax), s2(ay), s2(bx), s2(by), s2(3.0), &accent);
    // baseline ticks and end perpendiculars
    let ux = (bx - ax) / ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt().max(1e-6);
    let uy = (by - ay) / ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt().max(1e-6);
    for t in 0..=4 {
        let tx = ax + (bx - ax) * t as f32 / 4.0;
        let ty = ay + (by - ay) * t as f32 / 4.0;
        line(
            &mut pm,
            s2(tx - uy * 6.0),
            s2(ty + ux * 6.0),
            s2(tx + uy * 6.0),
            s2(ty - ux * 6.0),
            s2(1.2),
            &accent,
        );
    }
    for &(px, py) in &[st[ba], st[bb]] {
        stroke_circle(&mut pm, s2(px), s2(py), s2(5.0), s2(1.4), &accent);
    }

    // trig points: triangles + centre dots; the primary station gets a ring
    let mut primary = 0usize;
    let mut bestd = 1e9f32;
    for (i, &(x, y)) in st.iter().enumerate() {
        let d = (x - 300.0).powi(2) + (y - 300.0).powi(2);
        if d < bestd {
            bestd = d;
            primary = i;
        }
    }
    for (i, &(x, y)) in st.iter().enumerate() {
        let r = if i == primary { 7.0 } else { 5.0 };
        let tri = arc_pts(x, y, r, -std::f32::consts::FRAC_PI_2, TAU - std::f32::consts::FRAC_PI_2, 3);
        let mut tp = sp(&tri);
        if let Some(f) = tp.first().copied() {
            tp.push(f);
        }
        polyline(&mut pm, &tp, s2(1.3), &ink);
        fill_circle(&mut pm, s2(x), s2(y), s2(1.1), &ink);
        if i == primary {
            stroke_circle(&mut pm, s2(x), s2(y), s2(11.0), s2(1.1), &soft);
        }
    }
    pm
}

// ===========================================================================
// 25. SELENOGRAPHY — crater field with ejecta rays and maria
// ===========================================================================

fn moon(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let faint = solid_a(pal.muted, 0.2);
    graticule(&mut pm, 4, 4, &faint);
    let soft = solid_a(pal.muted, 0.7);
    frame2(&mut pm, &ink, &soft);

    // maria: large irregular dark plains (stipple + wavy outline)
    let nmaria = 1 + rng.below(2);
    for _ in 0..nmaria {
        let mcx = rng.uniform_f32(170.0, 430.0);
        let mcy = rng.uniform_f32(170.0, 430.0);
        let mr = rng.uniform_f32(85.0, 125.0);
        let msquash = rng.uniform_f32(0.75, 0.95);
        let outline = blob(rng, mcx, mcy, mr, mr * msquash, 0.2, 20);
        let op = solid_a(pal.muted, 0.5);
        closed(&mut pm, &outline, 1.0, &op);
        let stip = solid_a(pal.muted, 0.35);
        for _ in 0..620 {
            let a = rng.f64() as f32 * TAU;
            let rr = mr * rng.uniform_f32(0.05, 0.92).sqrt();
            let px = mcx + rr * a.cos();
            let py = mcy + rr * a.sin() * 0.88;
            if px > 44.0 && px < 556.0 && py > 44.0 && py < 556.0 {
                fill_circle(&mut pm, s2(px), s2(py), s2(0.8), &stip);
            }
        }
    }

    // craters: power-law radii, NW light so SE inner arcs are shadow
    let ncrater = 44 + rng.below(24);
    let shadow_a0 = 0.1f32;
    let shadow_a1 = 1.9;
    for _ in 0..ncrater {
        let u = rng.f64() as f32;
        let r = 2.0 + 26.0 * u.powf(2.1);
        let cx = rng.uniform_f32(60.0, 540.0);
        let cy = rng.uniform_f32(60.0, 540.0);
        let tone = lerp(pal.ink, pal.muted, rng.uniform(0.0, 0.45));
        let paint = solid(tone);
        if r < 4.0 {
            fill_circle(&mut pm, s2(cx), s2(cy), s2(r * 0.8), &paint);
            continue;
        }
        stroke_circle(&mut pm, s2(cx), s2(cy), s2(r), s2(0.9 + r * 0.045), &paint);
        // inner shadow arc on the SE side
        let arc = arc_pts(cx, cy, r * 0.72, shadow_a0, shadow_a1, 14);
        let shade = solid_a(tone, 0.55);
        polyline(&mut pm, &sp(&arc), s2(1.1 + r * 0.05), &shade);
        // opposite highlight tick
        let hi = arc_pts(
            cx,
            cy,
            r * 0.8,
            shadow_a0 + std::f32::consts::PI,
            shadow_a1 + std::f32::consts::PI,
            8,
        );
        let hip = solid_a(pal.muted, 0.3);
        polyline(&mut pm, &sp(&hi), s2(0.8), &hip);
    }

    // rayed craters: two big ones with ejecta
    let ray = solid_a(pal.ink, 0.22);
    for _ in 0..2 {
        let rx = rng.uniform_f32(120.0, 480.0);
        let ry = rng.uniform_f32(120.0, 480.0);
        let rr = rng.uniform_f32(19.0, 26.0);
        stroke_circle(&mut pm, s2(rx), s2(ry), s2(rr), s2(1.8), &ink);
        let arc = arc_pts(rx, ry, rr * 0.7, shadow_a0, shadow_a1, 14);
        polyline(&mut pm, &sp(&arc), s2(1.8), &ink);
        let nrays = 11 + rng.below(7);
        for k in 0..nrays {
            let a = k as f32 * TAU / nrays as f32 + rng.uniform_f32(-0.1, 0.1);
            let d0 = rr + 3.0;
            let d1 = rr * rng.uniform_f32(1.6, 2.4);
            line(
                &mut pm,
                s2(rx + d0 * a.cos()),
                s2(ry + d0 * a.sin()),
                s2(rx + d1 * a.cos()),
                s2(ry + d1 * a.sin()),
                s2(0.8),
                &ray,
            );
        }
    }

    // the landing site (accent moment)
    let accent = solid(pal.accent);
    let lx = rng.uniform_f32(120.0, 480.0);
    let ly = rng.uniform_f32(120.0, 480.0);
    stroke_circle(&mut pm, s2(lx), s2(ly), s2(7.0), s2(1.6), &accent);
    line(&mut pm, s2(lx - 4.0), s2(ly), s2(lx + 4.0), s2(ly), s2(1.0), &accent);
    line(&mut pm, s2(lx), s2(ly - 4.0), s2(lx), s2(ly + 4.0), s2(1.0), &accent);
    pm
}


// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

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
        assert_eq!(DEFS.len(), 25, "must contribute exactly 25 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
