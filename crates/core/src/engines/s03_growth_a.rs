//! SCHOOL S03 — GROWTH (slice A): fifteen design species.
//!
//! Design language: the growth cabinet — branching systems a naturalist
//! could have pressed between plates.  A coral fan whose tips fuse and
//! bead; a delta feathering downstream as its weight fades; a
//! Lichtenberg discharge with one heavy accent channel; frost feathers
//! mirrored about a stem; hierarchical desiccation cracks; a root ball
//! with taproot, laterals and hairs; a foraging mycelium with swollen
//! fruiting bodies; pheromone trails dashed between food dots; ivy
//! stems with cordate leaves; a kelp forest swaying in phase; a fine
//! capillary tree tipped with droplets; orthogonal solidification
//! dendrites; one big leaf's closed venation loops; a fiddlehead
//! crozier with dwindling leaflets; a bronchial tree obeying da Vinci's
//! area law.  Every species grows from seed-derived parameters, fills
//! the plate with 2..50% ink, keeps its primary strokes at >= 1.2
//! logical px at alpha >= 0.5, and stays quiet: ink on paper, one
//! restrained accent, no glyphs anywhere.

use super::{art_pixmap, s2, EngineDef};
use crate::canvas;
use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

const PI_F: f32 = std::f32::consts::PI;
const TAU_F: f32 = std::f32::consts::TAU;

type Pt = (f32, f32);

// ---------------------------------------------------------------------------
// shared helpers — coordinates are LOGICAL 600x600 units; every wrapper
// scales by s2() before touching the canvas.  Nothing here can panic.
// ---------------------------------------------------------------------------

#[inline]
fn cn(v: f32, lo: f32, hi: f32) -> f32 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ((ax - bx) * (ax - bx) + (ay - by) * (ay - by)).sqrt()
}

/// Straight segment in logical units.
fn ln(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, p: &Paint<'static>) {
    canvas::line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), p);
}

/// Polyline in logical units.
fn pl(pm: &mut Pixmap, pts: &[Pt], w: f32, p: &Paint<'static>) {
    if pts.len() < 2 {
        return;
    }
    let dev: Vec<(f32, f32)> = pts.iter().map(|&q| (s2(q.0), s2(q.1))).collect();
    canvas::polyline(pm, &dev, s2(w), p);
}

/// Filled circle in logical units.
fn fc(pm: &mut Pixmap, x: f32, y: f32, r: f32, p: &Paint<'static>) {
    canvas::fill_circle(pm, s2(x), s2(y), s2(r.max(0.3)), p);
}

/// Outlined circle in logical units.
fn sc(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, p: &Paint<'static>) {
    canvas::stroke_circle(pm, s2(x), s2(y), s2(r.max(0.3)), s2(w), p);
}

/// Quadratic curve in logical units (rad = relative bulge).
fn qc(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, rad: f32, w: f32, p: &Paint<'static>) {
    canvas::stroke_quad_curve(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(rad), s2(w), p);
}

/// Filled polygon (winding) in logical units.
fn fill_poly(pm: &mut Pixmap, pts: &[Pt], p: &Paint<'static>) {
    if pts.len() < 3 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(s2(pts[0].0), s2(pts[0].1));
    for q in &pts[1..] {
        pb.line_to(s2(q.0), s2(q.1));
    }
    pb.close();
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, p, FillRule::Winding, Transform::identity(), None);
    }
}

/// Lens (pointed leaf) polygon: base at (x,y), axis along `ang`.
fn lens_pts(x: f32, y: f32, ang: f32, len: f32, wid: f32, n: usize) -> Vec<Pt> {
    let n = n.max(3);
    let dx = ang.cos();
    let dy = ang.sin();
    let px = -dy;
    let py = dx;
    let mut v = Vec::with_capacity(2 * n);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let bow = (PI_F * t).sin() * wid;
        v.push((x + dx * (len * t) + px * bow, y + dy * (len * t) + py * bow));
    }
    for i in (1..n).rev() {
        let t = i as f32 / n as f32;
        let bow = (PI_F * t).sin() * wid;
        v.push((x + dx * (len * t) - px * bow, y + dy * (len * t) - py * bow));
    }
    v
}

/// Cordate (heart) leaf outline, tip at the origin, lobes above.
fn heart_pts(scale: f32) -> Vec<Pt> {
    let n = 24;
    let mut v = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let t = i as f64 / n as f64 * std::f64::consts::TAU;
        let hx = 16.0 * t.sin().powi(3);
        let hy = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
        v.push((scale * hx as f32, -scale * hy as f32));
    }
    v
}

/// Sampled arc from a to b whose midpoint is pushed `out` along the
/// left perpendicular of the chord.
fn bulge_arc(a: Pt, b: Pt, out: f32, n: usize) -> Vec<Pt> {
    let n = n.max(2);
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let l = (dx * dx + dy * dy).sqrt().max(1e-6);
    let px = dy / l;
    let py = -dx / l;
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let s = (PI_F * t).sin();
            (lerp(a.0, b.0, t) + px * out * s, lerp(a.1, b.1, t) + py * out * s)
        })
        .collect()
}

/// Cumulative arc length of a polyline.
fn cum_of(pts: &[Pt]) -> Vec<f32> {
    let mut cum = vec![0.0f32];
    for i in 1..pts.len() {
        let d = dist(pts[i - 1].0, pts[i - 1].1, pts[i].0, pts[i].1);
        cum.push(cum[i - 1] + d);
    }
    cum
}

/// Point at arc length s along a polyline (clamped at the ends).
fn arc_at(cum: &[f32], pts: &[Pt], s: f32) -> Pt {
    let n = pts.len();
    if n == 0 {
        return (0.0, 0.0);
    }
    if n == 1 {
        return pts[0];
    }
    for i in 1..n {
        if s <= cum[i] || i == n - 1 {
            let seg = (cum[i] - cum[i - 1]).max(1e-6);
            let t = cn((s - cum[i - 1]) / seg, 0.0, 1.0);
            return (lerp(pts[i - 1].0, pts[i].0, t), lerp(pts[i - 1].1, pts[i].1, t));
        }
    }
    pts[n - 1]
}

/// Dashed polyline: `on` long marks separated by `off` long gaps.
fn dashed(pm: &mut Pixmap, pts: &[Pt], on: f32, off: f32, w: f32, p: &Paint<'static>) {
    if pts.len() < 2 {
        return;
    }
    let cum = cum_of(pts);
    let total = cum[cum.len() - 1];
    if total < 2.0 {
        return;
    }
    let mut s = 0.0f32;
    let mut pen = true;
    while s < total {
        let span = if pen { on } else { off };
        let s1 = (s + span).min(total);
        if pen && s1 - s > 0.8 {
            let n = (((s1 - s) / 6.0).ceil() as usize).clamp(1, 12);
            let run: Vec<Pt> = (0..=n)
                .map(|i| arc_at(&cum, pts, s + (s1 - s) * i as f32 / n as f32))
                .collect();
            pl(pm, &run, w, p);
        }
        s = s1;
        pen = !pen;
    }
}

/// Irregular closed ring of radius ~r (for island contours).
fn wobbly_ring(rng: &mut Pcg64, x: f32, y: f32, r: f32, n: usize, jag: f32) -> Vec<Pt> {
    let n = n.max(6);
    let mut v = Vec::with_capacity(n + 1);
    let phase = rng.uniform_f32(0.0, TAU_F);
    for i in 0..=n {
        let a = phase + i as f32 / n as f32 * TAU_F;
        let j = 1.0 + rng.uniform_f32(-jag, jag);
        v.push((x + r * j * a.cos(), y + r * j * a.sin()));
    }
    v
}

/// Stroke budget so recursive species can never run away.
struct Budget {
    left: i32,
}

impl Budget {
    fn new(n: i32) -> Self {
        Budget { left: n }
    }
    #[inline]
    fn ok(&mut self) -> bool {
        if self.left > 0 {
            self.left -= 1;
            true
        } else {
            false
        }
    }
}

// ---------------------------------------------------------------------------
// species 01 — coral fan
// ---------------------------------------------------------------------------

/// CORAL FAN — recursive fan, rounded beaded tips, occasional fusion
/// bridges between neighbouring tips, one accent tip ringed.
pub fn coral_fan(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let faint = canvas::solid_a(pal.ink, 0.55);
    let bridging = canvas::solid_a(pal.muted, 0.6);
    let acc = canvas::solid(pal.accent);

    let bx = rng.uniform_f32(250.0, 350.0);
    let by = rng.uniform_f32(535.0, 560.0);
    let lean = rng.uniform_f32(-0.22, 0.22);
    let spread = rng.uniform_f32(0.30, 0.48);
    let base_len = rng.uniform_f32(52.0, 68.0);
    let len_decay = rng.uniform_f32(0.86, 0.93);
    let fuse_d = rng.uniform_f32(55.0, 90.0);
    let depth_max = rng.int(7, 9) as i32; // 7..8 recursive levels
    let base_w = rng.uniform_f32(7.5, 9.5);

    let mut tips: Vec<Pt> = Vec::new();
    let mut bud = Budget::new(900);

    fn branch(
        pm: &mut Pixmap,
        rng: &mut Pcg64,
        x: f32,
        y: f32,
        ang: f32,
        w: f32,
        depth: i32,
        spread: f32,
        seg_len: f32,
        len_decay: f32,
        bud: &mut Budget,
        tips: &mut Vec<Pt>,
        ink: &Paint<'static>,
        faint: &Paint<'static>,
    ) {
        if depth <= 0 || w < 1.25 {
            tips.push((x, y));
            return;
        }
        if !bud.ok() {
            tips.push((x, y));
            return;
        }
        let jit = rng.uniform_f32(0.88, 1.12);
        let len = seg_len * jit;
        let turn = rng.uniform_f32(-0.18, 0.18);
        let a2 = ang + turn;
        let nx = cn(x + len * a2.cos(), 40.0, 560.0);
        let ny = cn(y + len * a2.sin(), 45.0, 565.0);
        let rad = rng.uniform_f32(0.04, 0.16);
        let paint: &Paint<'static> = if w > 2.2 { ink } else { faint };
        qc(pm, x, y, nx, ny, rad, w, paint);
        let cw = w * 0.76;
        if depth <= 1 || cw < 1.25 {
            tips.push((nx, ny));
            fc(pm, nx, ny, w * 0.55 + 0.5, paint); // rounded, beaded tip
            return;
        }
        let triple = rng.bernoulli(0.18);
        let n_kids = if triple { 3 } else { 2 };
        for k in 0..n_kids {
            let t = if n_kids == 2 {
                (k as f32 - 0.5) * 2.0
            } else {
                k as f32 - 1.0
            };
            let spread_j = rng.uniform_f32(0.8, 1.25);
            let mut ca = a2 + t * spread * spread_j;
            ca = lerp(ca, -PI_F * 0.5, 0.06); // slight upward bias
            branch(
                pm,
                rng,
                nx,
                ny,
                ca,
                cw,
                depth - 1,
                spread,
                len * len_decay,
                len_decay,
                bud,
                tips,
                ink,
                faint,
            );
        }
    }

    branch(
        &mut pm,
        rng,
        bx,
        by,
        -PI_F * 0.5 + lean,
        base_w,
        depth_max,
        spread,
        base_len,
        len_decay,
        &mut bud,
        &mut tips,
        &ink,
        &faint,
    );

    // fusion bridges: thin arcs joining nearby tips (branches anastomose)
    let n = tips.len();
    for i in 0..n {
        let lim = (i + 7).min(n);
        for j in (i + 1)..lim {
            let d = dist(tips[i].0, tips[i].1, tips[j].0, tips[j].1);
            if d < fuse_d && d > 12.0 && rng.bernoulli(0.4) {
                let bulge = rng.uniform_f32(-0.3, 0.3) * d;
                let pts = bulge_arc(tips[i], tips[j], bulge, 6);
                pl(&mut pm, &pts, 1.4, &bridging);
            }
        }
    }

    // one accent tip
    if !tips.is_empty() {
        let pick = rng.below(tips.len());
        let t = tips[pick];
        sc(&mut pm, t.0, t.1, 5.0, 1.6, &acc);
        fc(&mut pm, t.0, t.1, 2.2, &acc);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 02 — river delta
// ---------------------------------------------------------------------------

/// RIVER DELTA — one source, repeated distributary splits, line weight
/// and alpha fading downstream, occasional island contours.
pub fn river_delta(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let thin = canvas::solid_a(pal.ink, 0.6);
    let mutd = canvas::solid_a(pal.muted, 0.55);

    let sx = rng.uniform_f32(255.0, 345.0);
    let levels = rng.int(6, 8) as i32; // 6..7 split generations
    let spread = rng.uniform_f32(0.24, 0.40);
    let wander = rng.uniform_f32(0.06, 0.16);
    let seg0 = rng.uniform_f32(72.0, 88.0);
    let base_w = rng.uniform_f32(6.5, 8.5);
    let n_islands = rng.int(4, 9) as i32; // 4..8 island contours

    let mut bud = Budget::new(400);

    fn chan(
        pm: &mut Pixmap,
        rng: &mut Pcg64,
        x: f32,
        y: f32,
        ang: f32,
        w: f32,
        level: i32,
        seg: f32,
        spread: f32,
        wander: f32,
        bud: &mut Budget,
        ink: &Paint<'static>,
        thin: &Paint<'static>,
    ) {
        if level <= 0 || w < 1.3 {
            return;
        }
        if !bud.ok() {
            return;
        }
        let mut pts: Vec<Pt> = vec![(x, y)];
        let mut cx = x;
        let mut cy = y;
        let mut ca = ang;
        let sub = 3;
        for _ in 0..sub {
            let dw = rng.uniform_f32(-wander, wander);
            ca = lerp(ca + dw, PI_F * 0.5, 0.22); // downstream pull
            let l = seg / sub as f32;
            cx = cn(cx + l * ca.cos(), 38.0, 562.0);
            cy = cn(cy + l * ca.sin(), 42.0, 562.0);
            pts.push((cx, cy));
        }
        let paint: &Paint<'static> = if w > 2.6 { ink } else { thin };
        pl(pm, &pts, w, paint);
        // mouth bar tick where the channel dies out
        if level == 1 {
            let pp = ca + PI_F * 0.5;
            let l = w * 2.4;
            ln(
                pm,
                cx - l * pp.cos(),
                cy - l * pp.sin(),
                cx + l * pp.cos(),
                cy + l * pp.sin(),
                (w * 0.7).max(1.2),
                paint,
            );
            return;
        }
        let kids = if rng.bernoulli(0.22) { 3 } else { 2 };
        let last = pts[pts.len() - 1];
        for k in 0..kids {
            let t = if kids == 2 {
                (k as f32 - 0.5) * 2.0
            } else {
                k as f32 - 1.0
            };
            let spread_j = rng.uniform_f32(0.85, 1.3);
            let ka = ca + t * spread * spread_j;
            chan(
                pm,
                rng,
                last.0,
                last.1,
                ka,
                w * 0.76,
                level - 1,
                seg * 0.92,
                spread,
                wander,
                bud,
                ink,
                thin,
            );
        }
    }

    chan(&mut pm, rng, sx, 48.0, PI_F * 0.5, base_w, levels, seg0, spread, wander, &mut bud, &ink, &thin);

    // island contours: small irregular rings stranded between channels
    for _ in 0..n_islands {
        let ix = rng.uniform_f32(95.0, 505.0);
        let iy = rng.uniform_f32(130.0, 470.0);
        let ir = rng.uniform_f32(9.0, 22.0);
        let ring = wobbly_ring(rng, ix, iy, ir, 10, 0.22);
        pl(&mut pm, &ring, 1.3, &mutd);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 03 — lichtenberg figure
// ---------------------------------------------------------------------------

/// LICHTENBERG FIGURE — one heavy accent channel walking across the
/// plate from an edge point, hairline side trees thinning with depth.
pub fn lichtenberg(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let _ink = canvas::solid(pal.ink);
    let hair = canvas::solid_a(pal.ink, 0.7);
    let ghost = canvas::solid_a(pal.ink, 0.45);
    let acc = canvas::solid(pal.accent);

    let side = rng.int(0, 4);
    let (mx, my, mdir) = match side {
        0 => {
            let y = rng.uniform_f32(210.0, 390.0);
            (34.0, y, 0.0f32)
        }
        1 => {
            let y = rng.uniform_f32(210.0, 390.0);
            (566.0, y, PI_F)
        }
        2 => {
            let x = rng.uniform_f32(210.0, 390.0);
            (x, 34.0, PI_F * 0.5)
        }
        _ => {
            let x = rng.uniform_f32(210.0, 390.0);
            (x, 566.0, -PI_F * 0.5)
        }
    };
    let steps = rng.int(28, 39) as i32; // 28..38 walk steps
    let step_len = rng.uniform_f32(18.0, 23.0);
    let _wob = rng.uniform_f32(0.22, 0.38);
    let branch_p = rng.uniform_f32(0.68, 0.90);
    let crackle_n = rng.int(40, 70) as i32; // 40..69 micro-ticks

    let mut bud = Budget::new(5000);

    fn twig(
        pm: &mut Pixmap,
        rng: &mut Pcg64,
        x: f32,
        y: f32,
        ang: f32,
        w: f32,
        depth: i32,
        bud: &mut Budget,
        hair: &Paint<'static>,
    ) {
        if depth <= 0 || w < 1.2 {
            return;
        }
        if !bud.ok() {
            return;
        }
        let len = rng.uniform_f32(14.0, 34.0);
        let turn = rng.uniform_f32(-0.3, 0.3);
        let na = ang + turn;
        let nx = x + len * na.cos();
        let ny = y + len * na.sin();
        if nx < 38.0 || nx > 562.0 || ny < 38.0 || ny > 562.0 {
            return;
        }
        let rad = rng.uniform_f32(0.03, 0.12);
        qc(pm, x, y, nx, ny, rad, w, hair);
        if depth <= 1 {
            return;
        }
        if rng.bernoulli(0.68) {
            let sgn = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
            let off = rng.uniform_f32(0.25, 0.7);
            twig(pm, rng, nx, ny, na + sgn * off, w * 0.82, depth - 1, bud, hair);
        }
        if rng.bernoulli(0.68) {
            let sgn = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
            let off = rng.uniform_f32(0.25, 0.7);
            twig(pm, rng, nx, ny, na + sgn * off, w * 0.82, depth - 1, bud, hair);
        }
    }

    // channels: N discharge channels from edge entries, each meandering
    // toward its own interior target, each seeding its own twig trees.
    // Channel 0 is the heavy accent main; the rest are hairline siblings.
    let n_ch = rng.int(3, 5) as usize; // 3..4 channels
    let mut channels: Vec<(Vec<Pt>, f32)> = Vec::with_capacity(n_ch); // (pts, end_angle)
    for ch in 0..n_ch {
        // entry: channel 0 keeps the seed-picked side; others pick fresh
        let (ex, ey, edir) = if ch == 0 {
            (mx, my, mdir)
        } else {
            let s2 = rng.int(0, 4);
            match s2 {
                0 => (34.0, rng.uniform_f32(120.0, 480.0), 0.0f32),
                1 => (566.0, rng.uniform_f32(120.0, 480.0), PI_F),
                2 => (rng.uniform_f32(120.0, 480.0), 34.0, PI_F * 0.5),
                _ => (rng.uniform_f32(120.0, 480.0), 566.0, -PI_F * 0.5),
            }
        };
        // target: interior point biased to the half opposite the entry
        let (tx, ty) = match side_for(ex, ey) {
            0 => (rng.uniform_f32(330.0, 510.0), rng.uniform_f32(130.0, 470.0)),
            1 => (rng.uniform_f32(90.0, 270.0), rng.uniform_f32(130.0, 470.0)),
            2 => (rng.uniform_f32(130.0, 470.0), rng.uniform_f32(330.0, 510.0)),
            _ => (rng.uniform_f32(130.0, 470.0), rng.uniform_f32(90.0, 270.0)),
        };
        let ch_steps = if ch == 0 {
            steps
        } else {
            rng.int(16, 27) as i32
        };
        let ch_wob = rng.uniform_f32(0.20, 0.34);
        let mut pts: Vec<Pt> = vec![(ex, ey)];
        let mut a = edir;
        let mut px = ex;
        let mut py = ey;
        for _ in 0..ch_steps {
            let to_c = (ty - py).atan2(tx - px);
            let dw = rng.uniform_f32(-ch_wob, ch_wob);
            a = lerp(a, to_c, 0.14) + dw;
            // wall repulsion: steer back toward the interior near margins
            let inward = |p: f32| {
                if p < 110.0 {
                    0.10
                } else if p > 490.0 {
                    -0.10
                } else {
                    0.0
                }
            };
            let a_adj = a + inward(px) * a.sin().signum() + -inward(py) * a.cos().signum();
            px = cn(px + step_len * a_adj.cos(), 36.0, 564.0);
            py = cn(py + step_len * a_adj.sin(), 36.0, 564.0);
            pts.push((px, py));
            let bp = if ch == 0 { branch_p } else { 0.55 };
            if rng.bernoulli(bp as f64) {
                let sgn = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
                let off = rng.uniform_f32(0.55, 1.25);
                let bw = rng.uniform_f32(2.0, 3.0);
                let bd = rng.int(3, 8) as i32; // 3..7 hairline levels
                let bang = a_adj + sgn * off;
                twig(&mut pm, rng, px, py, bang, bw, bd, &mut bud, &hair);
            }
        }
        // terminal burst where this channel dies
        let burst = rng.int(3, 7) as i32;
        for _ in 0..burst {
            let sgn = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
            let off = rng.uniform_f32(0.4, 1.6);
            let bw = rng.uniform_f32(1.8, 2.8);
            let bd = rng.int(3, 8) as i32;
            let bang = a + sgn * off;
            twig(&mut pm, rng, px, py, bang, bw, bd, &mut bud, &hair);
        }
        channels.push((pts, a));
    }

    // draw the channels: siblings first (hairline), the accent main last
    let main_w = rng.uniform_f32(5.0, 6.2);
    for ci in (0..channels.len()).rev() {
        let (pts, a) = &channels[ci];
        if ci == 0 {
            pl(&mut pm, pts, main_w, &acc);
            // ghost echo just off the channel — ink bleed, both sides
            let echo: Vec<Pt> = pts.iter().map(|q| (q.0 + 1.8, q.1 + 1.8)).collect();
            pl(&mut pm, &echo, 1.3, &ghost);
            let echo2: Vec<Pt> = pts.iter().map(|q| (q.0 - 1.8, q.1 - 1.8)).collect();
            pl(&mut pm, &echo2, 1.3, &ghost);
        } else {
            pl(&mut pm, pts, 2.2, &hair);
            // return stroke: a parallel hairline sibling of this channel
            let perp = *a + PI_F * 0.5;
            let ret_off = rng.uniform_f32(5.0, 9.0);
            let ret: Vec<Pt> = pts
                .iter()
                .map(|q| (q.0 + perp.cos() * ret_off, q.1 + perp.sin() * ret_off))
                .collect();
            pl(&mut pm, &ret, 1.6, &hair);
        }
    }

    // crackle: micro-ticks hanging off every channel
    let mut crackle_left = crackle_n;
    for (pts, _) in &channels {
        let per_ch = (crackle_left / channels.len() as i32).max(4);
        for _ in 0..per_ch {
            let idx = rng.below(pts.len());
            let base = pts[idx];
            let ta = rng.uniform_f32(0.0, TAU_F);
            let tl = rng.uniform_f32(5.0, 14.0);
            ln(
                &mut pm,
                base.0,
                base.1,
                base.0 + tl * ta.cos(),
                base.1 + tl * ta.sin(),
                1.3,
                &ghost,
            );
        }
        crackle_left -= per_ch;
        if crackle_left <= 0 {
            break;
        }
    }
    pm
}

/// Which edge a point entered from (for target placement).
fn side_for(x: f32, y: f32) -> u32 {
    let dl = x;
    let dr = 600.0 - x;
    let dt = y;
    let db = 600.0 - y;
    let m = dl.min(dr).min(dt).min(db);
    if (m - dl).abs() < 1e-3 {
        0
    } else if (m - dr).abs() < 1e-3 {
        1
    } else if (m - dt).abs() < 1e-3 {
        2
    } else {
        3
    }
}
// ---------------------------------------------------------------------------
// species 04 — frost fern
// ---------------------------------------------------------------------------

/// FERN FROST — one central stem with alternating pinnae that taper to
/// the top, mirrored pairs every few steps, delicate barbs, many rows.
pub fn frost_fern(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let hair = canvas::solid_a(pal.ink, 0.6);
    let barbs = canvas::solid_a(pal.ink, 0.5);
    let acc = canvas::solid(pal.accent);

    let sx = rng.uniform_f32(272.0, 328.0);
    let bow1 = rng.uniform_f32(-26.0, 26.0);
    let bow2 = rng.uniform_f32(-16.0, 16.0);
    let n_pin = rng.int(70, 101) as usize; // 70..100 pinnae — MANY
    let lmax = rng.uniform_f32(215.0, 250.0);
    let up_a = rng.uniform_f32(0.55, 0.85); // pinnae rise from horizontal
    let curl = rng.uniform_f32(0.08, 0.20);
    let n_barbs = rng.int(2, 6) as i32; // 2..5 barbs per pinna
    let acc_pair = rng.int(2, 24) as usize; // which mirrored pair is accented

    // the stem, bottom to top, with a gentle S
    let stem_pts: Vec<Pt> = (0..=20)
        .map(|i| {
            let t = i as f32 / 20.0;
            let y = lerp(550.0, 55.0, t);
            let x = sx + bow1 * (PI_F * t).sin() + bow2 * (2.0 * PI_F * t + 1.7).sin();
            (x, y)
        })
        .collect();
    for b in 0..3 {
        let i0 = b * 20 / 3;
        let i1 = (b + 1) * 20 / 3;
        let w = 3.2 - b as f32 * 0.6;
        let band: Vec<Pt> = stem_pts[i0..=i1].to_vec();
        pl(&mut pm, &band, w, &ink);
    }

    let stem_at = |t: f32| -> Pt {
        let f = cn(t, 0.0, 1.0) * 20.0;
        let i = (f as usize).min(19);
        let u = f - i as f32;
        (
            lerp(stem_pts[i].0, stem_pts[i + 1].0, u),
            lerp(stem_pts[i].1, stem_pts[i + 1].1, u),
        )
    };

    // pinnae: alternate sides, taper with height, mirrored every 4th
    for i in 0..n_pin {
        let t = (i as f32 + 0.5) / n_pin as f32;
        let base = stem_at(t);
        let profile = (PI_F * t).sin().powf(0.55);
        let lj = rng.uniform_f32(0.72, 1.05);
        let len = lmax * profile * lj;
        if len < 12.0 {
            continue;
        }
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let mut draw_pinna = |side_sgn: f32, paint: &Paint<'static>| {
            let dx = side_sgn * up_a.cos();
            let dy = -up_a.sin();
            let ex = base.0 + dx * len;
            let ey = base.1 + dy * len;
            qc(&mut pm, base.0, base.1, ex, ey, curl, 1.35, paint);
            // barbs sweeping toward the pinna tip
            for b in 0..n_barbs {
                let s = 0.3 + 0.6 * (b as f32 + 0.5) / n_barbs as f32;
                let bpx = base.0 + dx * len * s;
                let bpy = base.1 + dy * len * s;
                let bl = (3.0 + 9.0 * s) * rng.uniform_f32(0.6, 1.3);
                let bang = (dy).atan2(dx) - side_sgn * rng.uniform_f32(0.5, 0.9);
                ln(&mut pm, bpx, bpy, bpx + bl * bang.cos(), bpy + bl * bang.sin(), 1.2, &barbs);
            }
        };
        draw_pinna(side, &hair);
        if i % 4 == 0 {
            draw_pinna(-side, &hair); // mirrored twin on the other side
            if i / 4 == acc_pair {
                draw_pinna(side, &acc);
            }
        }
    }

    // ice seed cluster at the foot of the stem
    let seed_n = rng.int(6, 11) as i32;
    for _ in 0..seed_n {
        let a = -PI_F * 0.5 + rng.uniform_f32(-1.2, 1.2);
        let l = rng.uniform_f32(10.0, 26.0);
        let start = stem_pts[0];
        let e = (start.0 + l * a.cos(), start.1 + l * a.sin());
        ln(&mut pm, start.0, start.1, e.0, e.1, 1.3, &hair);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 05 — desiccation cracks
// ---------------------------------------------------------------------------

/// MUD POLYGONS — hierarchical wavy cracks from recursive cell splits
/// with T-junction gaps, corner diagonals, and a few accent cracks.
pub fn mud_crack(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let soft = canvas::solid_a(pal.ink, 0.85);
    let acc = canvas::solid(pal.accent);

    let depth_max = rng.int(4, 6) as i32; // 4..5 split generations
    let wav = rng.uniform_f32(0.05, 0.11); // crack waviness
    let acc_p = rng.uniform_f32(0.08, 0.2);
    let diag_p = rng.uniform_f32(0.35, 0.6);

    #[derive(Clone, Copy)]
    struct R {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
    }

    fn crack(
        pm: &mut Pixmap,
        rng: &mut Pcg64,
        r: R,
        depth: i32,
        depth_max: i32,
        wav: f32,
        acc_p: f32,
        diag_p: f32,
        ink: &Paint<'static>,
        soft: &Paint<'static>,
        acc: &Paint<'static>,
    ) {
        let w = r.x1 - r.x0;
        let h = r.y1 - r.y0;
        if depth <= 0 || w < 46.0 || h < 46.0 {
            // small cell: maybe a diagonal crack cutting a corner off
            if w > 34.0 && h > 34.0 && rng.bernoulli(diag_p as f64) {
                let u1 = rng.uniform_f32(0.25, 0.75);
                let u2 = rng.uniform_f32(0.25, 0.75);
                let corner = rng.int(0, 4);
                let (p0, p1) = match corner {
                    0 => ((r.x0, lerp(r.y0, r.y1, u1)), (lerp(r.x0, r.x1, u2), r.y0)),
                    1 => ((lerp(r.x0, r.x1, u2), r.y0), (r.x1, lerp(r.y0, r.y1, u1))),
                    2 => ((r.x1, lerp(r.y0, r.y1, u1)), (lerp(r.x0, r.x1, u2), r.y1)),
                    _ => ((lerp(r.x0, r.x1, u2), r.y1), (r.x0, lerp(r.y0, r.y1, u1))),
                };
                let cl = dist(p0.0, p0.1, p1.0, p1.1);
                let bulge = rng.uniform_f32(-0.18, 0.18) * cl;
                let arc = bulge_arc(p0, p1, bulge, 5);
                let dw = rng.uniform_f32(1.4, 2.4);
                pl(pm, &arc, dw, ink);
            }
            return;
        }
        // choose the split orientation (with jitter so it is not a grid)
        let jw = rng.uniform_f32(0.85, 1.18);
        let vertical = w * jw > h;
        let f = rng.uniform_f32(0.34, 0.66);
        let gen = depth_max - depth;
        let wbase = cn(3.6 - 0.45 * gen as f32, 1.7, 3.6);
        let wjit = rng.uniform_f32(0.85, 1.2);
        let cw = wbase * wjit;
        let is_acc = rng.bernoulli(acc_p as f64);
        let paint: &Paint<'static> = if is_acc { acc } else if cw > 2.0 { ink } else { soft };
        let amp = wav * w.min(h);
        // wavy crack across the cell, stopping short of the walls
        let mut pts: Vec<Pt> = Vec::new();
        let n = 5;
        for i in 0..=n {
            let t = 0.04 + 0.92 * i as f32 / n as f32;
            if vertical {
                let xs = lerp(r.x0, r.x1, f);
                let yo = lerp(r.y0, r.y1, t) + rng.uniform_f32(-amp, amp);
                pts.push((xs + rng.uniform_f32(-amp, amp) * 0.5, cn(yo, r.y0 + 1.0, r.y1 - 1.0)));
            } else {
                let ys = lerp(r.y0, r.y1, f);
                let xo = lerp(r.x0, r.x1, t) + rng.uniform_f32(-amp, amp);
                pts.push((cn(xo, r.x0 + 1.0, r.x1 - 1.0), ys + rng.uniform_f32(-amp, amp) * 0.5));
            }
        }
        pl(pm, &pts, cw, paint);
        // recurse into the two children
        if vertical {
            let xs = lerp(r.x0, r.x1, f);
            crack(pm, rng, R { x0: r.x0, y0: r.y0, x1: xs, y1: r.y1 }, depth - 1, depth_max, wav, acc_p, diag_p, ink, soft, acc);
            crack(pm, rng, R { x0: xs, y0: r.y0, x1: r.x1, y1: r.y1 }, depth - 1, depth_max, wav, acc_p, diag_p, ink, soft, acc);
        } else {
            let ys = lerp(r.y0, r.y1, f);
            crack(pm, rng, R { x0: r.x0, y0: r.y0, x1: r.x1, y1: ys }, depth - 1, depth_max, wav, acc_p, diag_p, ink, soft, acc);
            crack(pm, rng, R { x0: r.x0, y0: ys, x1: r.x1, y1: r.y1 }, depth - 1, depth_max, wav, acc_p, diag_p, ink, soft, acc);
        }
    }

    let root = R {
        x0: 32.0,
        y0: 40.0,
        x1: 568.0,
        y1: 565.0,
    };
    crack(&mut pm, rng, root, depth_max, depth_max, wav, acc_p, diag_p, &ink, &soft, &acc);
    pm
}

// ---------------------------------------------------------------------------
// species 06 — root ball
// ---------------------------------------------------------------------------

/// ROOT BALL — a wandering heavy taproot, alternating laterals that
/// taper and fork, and root hairs as tiny strokes at the tips.
pub fn roots(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mid = canvas::solid_a(pal.ink, 0.8);
    let hair = canvas::solid_a(pal.ink, 0.6);
    let acc = canvas::solid(pal.accent);

    let cx0 = rng.uniform_f32(265.0, 335.0);
    let tap_w = rng.uniform_f32(7.0, 9.5);
    let wander = rng.uniform_f32(0.05, 0.14);
    let lat_gap = rng.uniform_f32(40.0, 58.0);
    let spread_a = rng.uniform_f32(0.5, 0.85); // lateral angle off vertical
    let lat_len0 = rng.uniform_f32(34.0, 52.0);
    let hair_n = rng.int(3, 7) as i32; // 3..6 hairs per tip

    let mut bud = Budget::new(1200);

    // taproot: wandering polyline down the centre
    let mut tx = cx0;
    let mut tap: Vec<Pt> = vec![(tx, 48.0)];
    for i in 0..14 {
        let step = rng.uniform_f32(-wander, wander) * 40.0;
        tx = cn(tx + step, 60.0, 540.0);
        tap.push((tx, lerp(48.0, 552.0, (i + 1) as f32 / 14.0)));
    }
    for b in 0..4 {
        let i0 = b * 14 / 4;
        let i1 = (b + 1) * 14 / 4;
        let w = lerp(tap_w, 3.0, b as f32 / 3.0);
        let band: Vec<Pt> = tap[i0..=i1].to_vec();
        pl(&mut pm, &band, w, &ink);
    }

    let tap_at = |t: f32| -> Pt {
        let f = cn(t, 0.0, 1.0) * 14.0;
        let i = (f as usize).min(13);
        let u = f - i as f32;
        (lerp(tap[i].0, tap[i + 1].0, u), lerp(tap[i].1, tap[i + 1].1, u))
    };

    fn root_seg(
        pm: &mut Pixmap,
        rng: &mut Pcg64,
        x: f32,
        y: f32,
        ang: f32,
        w: f32,
        len: f32,
        depth: i32,
        bud: &mut Budget,
        mid: &Paint<'static>,
        hair: &Paint<'static>,
        hair_n: i32,
    ) {
        if !bud.ok() {
            return;
        }
        let turn = rng.uniform_f32(-0.22, 0.22);
        let na = ang + turn;
        let l = len * rng.uniform_f32(0.8, 1.15);
        let ex = x + l * na.cos();
        let ey = y + l * na.sin();
        if ex < 36.0 || ex > 564.0 || ey > 566.0 {
            return;
        }
        let rad = rng.uniform_f32(0.05, 0.14);
        let paint: &Paint<'static> = if w > 2.0 { mid } else { hair };
        qc(pm, x, y, ex, ey, rad, w, paint);
        let cw = w * 0.66;
        if depth <= 0 || cw < 1.25 {
            // root hairs: tiny strokes fanned around the tip
            for _ in 0..hair_n {
                let ha = na + rng.uniform_f32(-1.2, 1.2);
                let hl = rng.uniform_f32(4.0, 9.0);
                ln(pm, ex, ey, ex + hl * ha.cos(), ey + hl * ha.sin(), 1.2, hair);
            }
            return;
        }
        for k in 0..2 {
            let sgn = if k == 0 { 1.0 } else { -1.0 };
            let dv = rng.uniform_f32(0.18, 0.42);
            let ka = na + sgn * dv;
            root_seg(pm, rng, ex, ey, ka, cw, len * 0.82, depth - 1, bud, mid, hair, hair_n);
        }
    }

    // laterals step down the taproot, alternating sides
    let mut y_lat = 92.0;
    let mut idx = 0;
    while y_lat < 505.0 {
        let t = (y_lat - 48.0) / 504.0;
        let base = tap_at(t);
        let both = rng.bernoulli(0.3);
        let sides: Vec<f32> = if both {
            vec![1.0, -1.0]
        } else if idx % 2 == 0 {
            vec![1.0]
        } else {
            vec![-1.0]
        };
        for side in sides {
            let sgn = side;
            let ang = PI_F * 0.5 + sgn * rng.uniform_f32(spread_a * 0.7, spread_a * 1.3);
            let lscale = 1.35 - 0.6 * t; // upper laterals reach wider
            let d = rng.int(3, 5) as i32; // 3..4 fork levels
            let w0 = rng.uniform_f32(3.0, 3.8);
            root_seg(
                &mut pm,
                rng,
                base.0,
                base.1,
                ang,
                w0,
                lat_len0 * lscale,
                d,
                &mut bud,
                &mid,
                &hair,
                hair_n,
            );
        }
        y_lat += lat_gap;
        idx += 1;
    }

    // root collar: short strokes marking the crown
    let collar = rng.int(5, 9) as i32;
    for _ in 0..collar {
        let a = -PI_F * 0.5 + rng.uniform_f32(-1.1, 1.1);
        let l = rng.uniform_f32(10.0, 22.0);
        let s = tap[0];
        ln(&mut pm, s.0, s.1, s.0 + l * a.cos(), s.1 + l * a.sin(), 1.4, &mid);
    }
    // one accent: a single lateral tip hair cluster highlighted
    let ax = rng.uniform_f32(120.0, 480.0);
    let ay = rng.uniform_f32(120.0, 480.0);
    sc(&mut pm, ax, ay, 4.5, 1.6, &acc);
    pm
}

// ---------------------------------------------------------------------------
// species 07 — mycelium network
// ---------------------------------------------------------------------------

/// MYCELIUM — wandering threads between jittered-grid nodes across the
/// whole plate, a few nodes swelling into accent fruiting bodies.
pub fn mycelium(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let thread = canvas::solid_a(pal.ink, 0.7);
    let heavy = canvas::solid_a(pal.muted, 0.75);
    let node_p = canvas::solid_a(pal.ink, 0.65);
    let acc = canvas::solid(pal.accent);
    let ring_p = canvas::solid_a(pal.ink, 0.6);

    let cols = rng.int(6, 9) as usize; // 6..8 columns of nodes
    let rows = rng.int(6, 9) as usize; // 6..8 rows
    let jag = rng.uniform_f32(0.24, 0.4); // grid jitter
    let p_link = rng.uniform_f32(0.74, 0.9);
    let p_diag = rng.uniform_f32(0.22, 0.4);
    let n_fruit = rng.int(3, 7) as usize; // 3..6 fruiting bodies
    let n_spore = rng.int(18, 41) as i32; // 18..40 spore dots

    // node lattice
    let span_x = 500.0 / (cols as f32 - 1.0).max(1.0);
    let span_y = 500.0 / (rows as f32 - 1.0).max(1.0);
    let mut nodes: Vec<Pt> = Vec::with_capacity(cols * rows);
    for gy in 0..rows {
        for gx in 0..cols {
            let jx = rng.uniform_f32(-jag, jag) * span_x;
            let jy = rng.uniform_f32(-jag, jag) * span_y;
            nodes.push((cn(50.0 + gx as f32 * span_x + jx, 46.0, 554.0),
                        cn(50.0 + gy as f32 * span_y + jy, 46.0, 554.0)));
        }
    }
    let idx = |gx: usize, gy: usize| -> usize { gy * cols + gx };

    // threads: straight neighbours plus some diagonals
    let link = |pm: &mut Pixmap, rng: &mut Pcg64, a: Pt, b: Pt| {
        let rad = rng.uniform_f32(0.04, 0.16);
        let w = rng.uniform_f32(1.4, 2.2);
        let is_heavy = rng.bernoulli(0.18);
        let paint: &Paint<'static> = if is_heavy { &heavy } else { &thread };
        let wid = if is_heavy { rng.uniform_f32(2.2, 2.9) } else { w };
        qc(pm, a.0, a.1, b.0, b.1, rad, wid, paint);
    };
    for gy in 0..rows {
        for gx in 0..cols {
            let a = nodes[idx(gx, gy)];
            if gx + 1 < cols && rng.bernoulli(p_link as f64) {
                let b = nodes[idx(gx + 1, gy)];
                link(&mut pm, rng, a, b);
            }
            if gy + 1 < rows && rng.bernoulli(p_link as f64) {
                let b = nodes[idx(gx, gy + 1)];
                link(&mut pm, rng, a, b);
            }
            if gx + 1 < cols && gy + 1 < rows && rng.bernoulli(p_diag as f64) {
                let b = nodes[idx(gx + 1, gy + 1)];
                link(&mut pm, rng, a, b);
            }
            if gx > 0 && gy + 1 < rows && rng.bernoulli(p_diag as f64) {
                let b = nodes[idx(gx - 1, gy + 1)];
                link(&mut pm, rng, a, b);
            }
        }
    }

    // node dots
    for &n in &nodes {
        let r = rng.uniform_f32(1.3, 1.9);
        fc(&mut pm, n.0, n.1, r, &node_p);
    }

    // fruiting bodies: swollen accent nodes with a hairline collar
    if !nodes.is_empty() && n_fruit <= nodes.len() {
        let picks = rng.sample_indices(nodes.len(), n_fruit);
        for p in picks {
            let n = nodes[p];
            let fr = rng.uniform_f32(4.0, 6.5);
            fc(&mut pm, n.0, n.1, fr, &acc);
            let rr = rng.uniform_f32(7.5, 10.5);
            sc(&mut pm, n.0, n.1, rr, 1.3, &ring_p);
        }
    }

    // spore drift
    for _ in 0..n_spore {
        let x = rng.uniform_f32(55.0, 545.0);
        let y = rng.uniform_f32(55.0, 545.0);
        let r = rng.uniform_f32(0.8, 1.6);
        fc(&mut pm, x, y, r, &node_p);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 08 — pheromone trails
// ---------------------------------------------------------------------------

/// ANT PATHS — wavy trails between food dots; strong ones heavy and
/// dark with ant ticks, weak ones faint dashes.  Dense field.
pub fn ant_trail(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let strong_p = canvas::solid(pal.ink);
    let medium_p = canvas::solid_a(pal.ink, 0.75);
    let faint_p = canvas::solid_a(pal.ink, 0.42);
    let ant_p = canvas::solid_a(pal.ink, 0.55);
    let ring_p = canvas::solid_a(pal.ink, 0.5);
    let acc = canvas::solid(pal.accent);

    let n_dots = rng.int(6, 11) as usize; // 6..10 food dots
    let n_paths = rng.int(14, 23) as i32; // 14..22 trails — DENSE
    let amp_j = rng.uniform_f32(9.0, 26.0); // path waviness
    let freq_j = rng.uniform_f32(0.9, 2.6); // wavy frequency
    let p_strong = rng.uniform(0.24, 0.36);

    // place food dots with min separation (bounded retries)
    let mut dots: Vec<Pt> = Vec::new();
    let mut tries = 0;
    while dots.len() < n_dots && tries < 240 {
        tries += 1;
        let x = rng.uniform_f32(75.0, 525.0);
        let y = rng.uniform_f32(75.0, 525.0);
        if dots.iter().all(|d| dist(d.0, d.1, x, y) > 95.0) {
            dots.push((x, y));
        }
    }
    if dots.len() < 2 {
        dots.push((200.0, 210.0));
        dots.push((400.0, 390.0));
    }
    let n = dots.len();

    // the trails
    for _ in 0..n_paths {
        let i = rng.below(n);
        let mut j = rng.below(n);
        if j == i {
            j = (j + 1) % n;
        }
        let a = dots[i];
        let b = dots[j];
        let amp = rng.uniform_f32(0.5, 1.3) * amp_j;
        let freq = rng.uniform_f32(0.7, 1.4) * freq_j;
        let phase = rng.uniform_f32(0.0, TAU_F);
        let n_s = rng.int(12, 19) as usize; // 12..18 samples
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let l = (dx * dx + dy * dy).sqrt().max(1.0);
        let px = -dy / l;
        let py = dx / l;
        let pts: Vec<Pt> = (0..=n_s)
            .map(|k| {
                let t = k as f32 / n_s as f32;
                let off = amp * (TAU_F * freq * t + phase).sin() * (PI_F * t).sin();
                (a.0 + dx * t + px * off, a.1 + dy * t + py * off)
            })
            .collect();
        let roll = rng.f64();
        if roll < p_strong {
            let w = rng.uniform_f32(3.3, 4.2);
            pl(&mut pm, &pts, w, &strong_p);
            // ant ticks marching along the strong trail
            let cum = cum_of(&pts);
            let total = cum[cum.len() - 1];
            let step = rng.uniform_f32(22.0, 34.0);
            let mut s = rng.uniform_f32(0.0, step);
            while s < total {
                let q = arc_at(&cum, &pts, s);
                let r = rng.uniform_f32(1.0, 1.6);
                fc(&mut pm, q.0, q.1, r, &ant_p);
                s += step;
            }
        } else if roll < p_strong + 0.32 {
            let w = rng.uniform_f32(2.1, 2.6);
            pl(&mut pm, &pts, w, &medium_p);
        } else {
            let on = rng.uniform_f32(8.0, 13.0);
            let off = rng.uniform_f32(6.0, 10.0);
            dashed(&mut pm, &pts, on, off, 1.35, &faint_p);
        }
    }

    // food dots: accent morsels ringed in ink
    for &d in &dots {
        let r = rng.uniform_f32(3.4, 5.2);
        fc(&mut pm, d.0, d.1, r, &acc);
        let rr = rng.uniform_f32(6.5, 8.5);
        sc(&mut pm, d.0, d.1, rr, 1.2, &ring_p);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 09 — ivy climb
// ---------------------------------------------------------------------------

/// IVY — 2-4 swaying stems climbing the plate, cordate leaves at
/// intervals with gaps, curling tendrils, one stem in accent.
pub fn ivy(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let leaf_fill = canvas::solid_a(pal.ink, 0.16);
    let leaf_line = canvas::solid_a(pal.ink, 0.8);
    let tendril_p = canvas::solid_a(pal.ink, 0.6);
    let acc = canvas::solid(pal.accent);

    let n_stems = rng.int(2, 5) as usize; // 2..4 stems
    let sway_amp = rng.uniform_f32(14.0, 34.0);
    let sway_len = rng.uniform_f32(190.0, 330.0);
    let leaf_gap = rng.uniform_f32(56.0, 78.0);
    let gap_p = rng.uniform_f32(0.12, 0.24); // leaf gaps
    let n_tendrils = rng.int(3, 7) as i32; // 3..6 tendrils
    let acc_stem = rng.below(n_stems);

    for s in 0..n_stems {
        let bx = lerp(105.0, 495.0, s as f32 / (n_stems - 1) as f32)
            + rng.uniform_f32(-30.0, 30.0);
        let top_y = rng.uniform_f32(55.0, 115.0);
        let amp = rng.uniform_f32(0.6, 1.3) * sway_amp;
        let lambda = rng.uniform_f32(0.8, 1.3) * sway_len;
        let phase = rng.uniform_f32(0.0, TAU_F);
        let drift = rng.uniform_f32(-34.0, 34.0);
        let is_acc = s == acc_stem;
        let stem_w = if is_acc { 3.4 } else { rng.uniform_f32(2.8, 3.6) };
        let stem_paint: &Paint<'static> = if is_acc { &acc } else { &ink };

        let x_at = |y: f32| -> f32 {
            let t = (556.0 - y) / lambda;
            bx + drift * t + amp * (TAU_F * t + phase).sin()
        };

        // stem polyline
        let n_pts = 26;
        let stem: Vec<Pt> = (0..=n_pts)
            .map(|i| {
                let y = lerp(556.0, top_y, i as f32 / n_pts as f32);
                (x_at(y), y)
            })
            .collect();
        pl(&mut pm, &stem, stem_w, stem_paint);

        // leaves alternating along the stem, with gaps
        let mut y_l = 528.0;
        let mut li = 0usize;
        while y_l > top_y + 34.0 {
            if !rng.bernoulli(gap_p as f64) {
                let attach = (x_at(y_l), y_l);
                let side = if li % 2 == 0 { 1.0 } else { -1.0 };
                let size = rng.uniform_f32(15.0, 24.0); // half-width of the heart
                let scale = size / 16.0;
                let tilt = side * rng.uniform_f32(0.18, 0.5);
                let ca = tilt.cos();
                let sa = tilt.sin();
                let mut leaf: Vec<Pt> = Vec::with_capacity(26);
                for hp in heart_pts(scale) {
                    // tip of the heart sits on the stem; rotate about the tip
                    let tipy = 17.0 * scale;
                    let rx = hp.0;
                    let ry = hp.1 - tipy;
                    let gx = rx * ca - ry * sa;
                    let gy = rx * sa + ry * ca;
                    leaf.push((attach.0 + gx, attach.1 + gy));
                }
                let mut outline = leaf.clone();
                outline.push(leaf[0]);
                fill_poly(&mut pm, &leaf, &leaf_fill);
                pl(&mut pm, &outline, 1.4, &leaf_line);
                // a tiny midvein in the leaf
                let vx = attach.0 + side * 6.0;
                let vy = attach.1 - size * 0.7;
                ln(&mut pm, attach.0, attach.1, vx, vy, 1.2, &tendril_p);
            }
            y_l -= leaf_gap;
            li += 1;
        }
    }

    // curling tendrils near the plate edges
    for _ in 0..n_tendrils {
        let tx0 = rng.uniform_f32(60.0, 540.0);
        let ty0 = rng.uniform_f32(80.0, 530.0);
        let side = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        let base_a = rng.uniform_f32(-PI_F * 0.5 - 0.4, -PI_F * 0.5 + 0.4);
        let n_c = 9;
        let mut pts: Vec<Pt> = vec![(tx0, ty0)];
        let mut a = base_a;
        let mut r = rng.uniform_f32(11.0, 16.0);
        let mut cx = tx0;
        let mut cy = ty0;
        for _ in 0..n_c {
            a += side * rng.uniform_f32(0.5, 0.8);
            cx += r * a.cos();
            cy += r * a.sin();
            pts.push((cx, cy));
            r = (r * 0.82).max(2.0);
        }
        pl(&mut pm, &pts, 1.2, &tendril_p);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 10 — kelp forest
// ---------------------------------------------------------------------------

/// KELP — many vertical ribbons swaying with individual phase and
/// height, side blades alternating along each ribbon, one accent ribbon.
pub fn kelp(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let soft = canvas::solid_a(pal.ink, 0.65);
    let blade_fill = canvas::solid_a(pal.ink, 0.2);
    let blade_line = canvas::solid_a(pal.ink, 0.65);
    let holdfast = canvas::solid_a(pal.ink, 0.7);
    let acc = canvas::solid(pal.accent);

    let n_rib = rng.int(16, 23) as usize; // 16..22 ribbons — MANY
    let sway_amp = rng.uniform_f32(7.0, 20.0);
    let sway_len = rng.uniform_f32(240.0, 420.0);
    let blade_gap = rng.uniform_f32(34.0, 50.0);
    let acc_rib = rng.below(n_rib);

    for k in 0..n_rib {
        let bx = lerp(55.0, 545.0, k as f32 / (n_rib - 1) as f32)
            + rng.uniform_f32(-14.0, 14.0);
        let h = rng.uniform_f32(290.0, 500.0); // ribbons vary height
        let top_y = 560.0 - h;
        let amp = rng.uniform_f32(0.5, 1.3) * sway_amp;
        let lambda = rng.uniform_f32(0.8, 1.3) * sway_len;
        let phase = rng.uniform_f32(0.0, TAU_F);
        let is_acc = k == acc_rib;
        let is_soft = !is_acc && rng.bernoulli(0.3);
        let w = rng.uniform_f32(2.2, 3.2);
        let paint: &Paint<'static> = if is_acc {
            &acc
        } else if is_soft {
            &soft
        } else {
            &ink
        };

        let x_at = |y: f32| -> f32 {
            let t = (560.0 - y) / lambda;
            bx + amp * (TAU_F * t + phase).sin()
        };

        // holdfast
        fc(&mut pm, bx, 562.0, 2.4, &holdfast);
        sc(&mut pm, bx, 562.0, 5.0, 1.2, &holdfast);

        // ribbon
        let n_pts = (h / 20.0).ceil() as usize;
        let rib: Vec<Pt> = (0..=n_pts.max(2))
            .map(|i| {
                let y = lerp(560.0, top_y, i as f32 / n_pts.max(2) as f32);
                (x_at(y), y)
            })
            .collect();
        pl(&mut pm, &rib, w, paint);

        // side blades alternating up the ribbon
        let mut y_b = 536.0;
        let mut bi = 0usize;
        while y_b > top_y + 22.0 {
            let bp = (x_at(y_b), y_b);
            let side = if bi % 2 == 0 { 1.0 } else { -1.0 };
            let bang = -PI_F * 0.5 + side * rng.uniform_f32(0.55, 0.95);
            let blen = rng.uniform_f32(13.0, 26.0);
            let bwid = rng.uniform_f32(3.4, 6.0);
            let lens = lens_pts(bp.0, bp.1, bang, blen, bwid, 7);
            let mut outline = lens.clone();
            outline.push(lens[0]);
            fill_poly(&mut pm, &lens, &blade_fill);
            pl(&mut pm, &outline, 1.3, &blade_line);
            y_b -= blade_gap;
            bi += 1;
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 11 — capillary tree
// ---------------------------------------------------------------------------

/// CAPILLARY — very fine upward branching from the floor, hairline
/// strokes, hundreds of tips finished with tiny end dots.
pub fn capillary(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let trunk_p = canvas::solid(pal.ink);
    let mid = canvas::solid_a(pal.ink, 0.8);
    let hair = canvas::solid_a(pal.ink, 0.65);
    let dot_p = canvas::solid_a(pal.ink, 0.7);
    let acc = canvas::solid(pal.accent);

    let bx = rng.uniform_f32(255.0, 345.0);
    let depth_max = rng.int(9, 11) as i32; // 9..10 levels — MANY branches
    let len0 = rng.uniform_f32(56.0, 66.0);
    let len_decay = rng.uniform_f32(0.93, 0.97);
    let spread_j = rng.uniform_f32(0.20, 0.38);
    let w0 = rng.uniform_f32(2.8, 3.4);
    let n_comp = rng.int(1, 3) as i32; // 1..2 companion trunks

    let mut bud = Budget::new(1600);
    let mut tips: Vec<Pt> = Vec::new();

    fn cap(
        pm: &mut Pixmap,
        rng: &mut Pcg64,
        x: f32,
        y: f32,
        ang: f32,
        w: f32,
        len: f32,
        depth: i32,
        spread_j: f32,
        len_decay: f32,
        bud: &mut Budget,
        tips: &mut Vec<Pt>,
        trunk_p: &Paint<'static>,
        mid: &Paint<'static>,
        hair: &Paint<'static>,
    ) {
        if depth <= 0 {
            tips.push((x, y));
            return;
        }
        if !bud.ok() {
            tips.push((x, y));
            return;
        }
        let turn = rng.uniform_f32(-0.16, 0.16);
        let mut na = ang + turn;
        let mut ex = x + len * na.cos();
        if ex < 44.0 || ex > 556.0 {
            na = PI_F - na; // reflect off the side wall
            ex = x + len * na.cos();
        }
        let ey = y + len * na.sin();
        if ey < 48.0 || ey > 568.0 {
            tips.push((x, y));
            return;
        }
        ex = cn(ex, 44.0, 556.0);
        let paint: &Paint<'static> = if w > 2.6 {
            trunk_p
        } else if w > 1.7 {
            mid
        } else {
            hair
        };
        ln(pm, x, y, ex, ey, w, paint);
        let cw = (w * 0.9).max(1.2);
        let spread_l = rng.uniform_f32(0.8, 1.25);
        let spread_r = rng.uniform_f32(0.8, 1.25);
        let nl = len * len_decay;
        let al = lerp(na - spread_j * spread_l, -PI_F * 0.5, 0.05);
        let ar = lerp(na + spread_j * spread_r, -PI_F * 0.5, 0.05);
        cap(pm, rng, ex, ey, al, cw, nl, depth - 1, spread_j, len_decay, bud, tips, trunk_p, mid, hair);
        cap(pm, rng, ex, ey, ar, cw, nl, depth - 1, spread_j, len_decay, bud, tips, trunk_p, mid, hair);
    }

    cap(
        &mut pm,
        rng,
        bx,
        558.0,
        -PI_F * 0.5,
        w0,
        len0,
        depth_max,
        spread_j,
        len_decay,
        &mut bud,
        &mut tips,
        &trunk_p,
        &mid,
        &hair,
    );

    // one or two shorter companion trees at the sides for full-plate spread
    for c in 0..n_comp {
        let cx = if c % 2 == 0 {
            rng.uniform_f32(95.0, 185.0)
        } else {
            rng.uniform_f32(415.0, 505.0)
        };
        let cd = rng.int(5, 8) as i32; // 5..7 levels
        let cl = rng.uniform_f32(40.0, 54.0);
        let cw0 = rng.uniform_f32(2.0, 2.8);
        let cang = -PI_F * 0.5 + rng.uniform_f32(-0.18, 0.18);
        cap(
            &mut pm,
            rng,
            cx,
            560.0,
            cang,
            cw0,
            cl,
            cd,
            spread_j,
            len_decay,
            &mut bud,
            &mut tips,
            &trunk_p,
            &mid,
            &hair,
        );
    }

    // tiny end dots at every tip
    if !tips.is_empty() {
        let acc_k = rng.below(tips.len());
        let n_acc = rng.int(3, 7) as usize; // 3..6 accent droplets
        let accs = rng.sample_indices(tips.len(), n_acc.min(tips.len()));
        for (i, &t) in tips.iter().enumerate() {
            if accs.contains(&i) {
                fc(&mut pm, t.0, t.1, 2.0, &acc);
            } else {
                fc(&mut pm, t.0, t.1, 1.4, &dot_p);
            }
        }
        let t0 = tips[acc_k];
        sc(&mut pm, t0.0, t0.1, 4.5, 1.4, &acc);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 12 — solidification dendrites
// ---------------------------------------------------------------------------

/// SOLIDIFICATION DENDRITES — orthogonal 90-degree crystal arms from a
/// seed, stubby secondary arms at intervals, sharp right angles only.
pub fn dendrite_solid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mid = canvas::solid_a(pal.ink, 0.8);
    let nub_p = canvas::solid_a(pal.ink, 0.55);
    let acc = canvas::solid(pal.accent);

    let cx = rng.uniform_f32(272.0, 328.0);
    let cy = rng.uniform_f32(272.0, 328.0);
    let span = rng.uniform_f32(235.0, 262.0);
    let stub_gap = rng.uniform_f32(20.0, 28.0);
    let nub_p_ = rng.uniform_f32(0.6, 0.85);
    let dirs: [(f32, f32); 4] = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
    let acc_arm = rng.below(4);

    let mut bud = Budget::new(2600);

    for (ai, &(di, dj)) in dirs.iter().enumerate() {
        let is_acc = ai == acc_arm;
        // perp = (dj, -di)
        let ppx = dj;
        let ppy = -di;
        let mut p = (cx, cy);
        let mut pts: Vec<Pt> = vec![p];
        let mut along = 0.0f32;
        let mut stub_at = stub_gap * 0.6;
        let mut turn_sign = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        while along < span && pts.len() < 42 && bud.ok() {
            // step along the main axis
            let l1 = rng.uniform_f32(26.0, 44.0);
            let s0 = p;
            p.0 += di * l1;
            p.1 += dj * l1;
            along += l1;
            if p.0 < 44.0 || p.0 > 556.0 || p.1 < 44.0 || p.1 > 556.0 {
                break;
            }
            pts.push(p);
            // secondary arm at the midpoint of the main step
            stub_at -= l1;
            if stub_at <= 0.0 {
                stub_at = stub_gap;
                let sgn = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
                let midp = ((s0.0 + p.0) * 0.5, (s0.1 + p.1) * 0.5);
                let sl = rng.uniform_f32(24.0, 64.0);
                let sx = midp.0 + ppx * sgn * sl;
                let sy = midp.1 + ppy * sgn * sl;
                let mut stub: Vec<Pt> = vec![midp];
                stub.push((sx, sy));
                let mut stub_end = (sx, sy);
                if rng.bernoulli(0.5) {
                    // elbow: a sharp right angle off the stub
                    let el = rng.uniform_f32(8.0, 20.0);
                    let esgn = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
                    let ex = sx + di * el * esgn;
                    let ey = sy + dj * el * esgn;
                    stub_end = (ex, ey);
                    stub.push(stub_end);
                }
                let sw = rng.uniform_f32(1.8, 2.6);
                let paint: &Paint<'static> = if is_acc && sl > 34.0 { &acc } else { &mid };
                pl(&mut pm, &stub, sw, paint);
                // tertiary nubs off the longer stubs
                if sl > 30.0 && rng.bernoulli(nub_p_ as f64) {
                    let nub = rng.int(2, 4) as i32;
                    for _ in 0..nub {
                        let t = rng.uniform_f32(0.3, 0.9);
                        let q = (
                            lerp(midp.0, stub_end.0, t),
                            lerp(midp.1, stub_end.1, t),
                        );
                        let nl_ = rng.uniform_f32(8.0, 18.0);
                        let nsgn = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
                        let along_x = stub_end.0 - midp.0;
                        let along_y = stub_end.1 - midp.1;
                        let alen = (along_x * along_x + along_y * along_y).sqrt().max(1e-6);
                        // nub perpendicular to the stub (stays orthogonal)
                        let nxp = along_y / alen;
                        let nyp = -along_x / alen;
                        ln(
                            &mut pm,
                            q.0,
                            q.1,
                            q.0 + nxp * nl_ * nsgn,
                            q.1 + nyp * nl_ * nsgn,
                            1.2,
                            &nub_p,
                        );
                    }
                }
            }
            // cross-axis jitter step (the arm zig-zags at right angles)
            let l2 = rng.uniform_f32(8.0, 24.0);
            p.0 += ppx * l2 * turn_sign;
            p.1 += ppy * l2 * turn_sign;
            if p.0 < 44.0 || p.0 > 556.0 || p.1 < 44.0 || p.1 > 556.0 {
                break;
            }
            pts.push(p);
            if rng.bernoulli(0.75) {
                turn_sign = -turn_sign;
            }
        }
        // draw the arm, tapering outward
        let m = pts.len() / 2;
        pl(&mut pm, &pts[..=m.min(pts.len() - 1)], 3.6, &ink);
        if m < pts.len() - 1 {
            pl(&mut pm, &pts[m..], 2.4, &ink);
        }
        // tip cross at the arm end
        let tip = pts[pts.len() - 1];
        let tc = rng.uniform_f32(7.0, 13.0);
        let tpaint: &Paint<'static> = if is_acc { &acc } else { &ink };
        ln(&mut pm, tip.0 - tc, tip.1, tip.0 + tc, tip.1, 1.8, tpaint);
        ln(&mut pm, tip.0, tip.1 - tc, tip.0, tip.1 + tc, 1.8, tpaint);
    }

    // the seed
    fc(&mut pm, cx, cy, 3.0, &ink);
    sc(&mut pm, cx, cy, 6.5, 1.4, &mid);
    pm
}

// ---------------------------------------------------------------------------
// species 13 — leaf venation
// ---------------------------------------------------------------------------

/// LEAF VENATION — one big leaf silhouette across the plate: heavy
/// midrib, tapering secondaries loop-connected near the margin.
pub fn vein_morpho(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mid = canvas::solid_a(pal.ink, 0.85);
    let fine = canvas::solid_a(pal.ink, 0.7);
    let veinlet = canvas::solid_a(pal.ink, 0.4);
    let wash = canvas::solid_a(pal.ink, 0.055);
    let acc = canvas::solid(pal.accent);

    let bx = rng.uniform_f32(275.0, 325.0);
    let by = rng.uniform_f32(538.0, 552.0);
    let tx = bx + rng.uniform_f32(-55.0, 55.0);
    let ty = rng.uniform_f32(42.0, 58.0);
    let wmax = rng.uniform_f32(195.0, 235.0);
    let n_sec = rng.int(9, 14) as i32; // 9..13 secondaries per side
    let bow = rng.uniform_f32(-12.0, 12.0); // midrib bow
    let acc_side = rng.below(2);
    let acc_idx = rng.below(n_sec as usize);

    let dx = tx - bx;
    let dy = ty - by;
    let l = (dx * dx + dy * dy).sqrt().max(1.0);
    let dirx = dx / l;
    let diry = dy / l;
    let nx = -diry; // left normal
    let ny = dirx;

    let center = |t: f32| -> Pt {
        let w = bow * (PI_F * t).sin();
        (bx + dx * t + nx * w, by + dy * t + ny * w)
    };
    let half_w = |t: f32| -> f32 { wmax * (PI_F * cn(t, 0.0, 1.0)).sin().powf(0.72) };

    // silhouette
    let mut outline: Vec<Pt> = Vec::new();
    for i in 0..=26 {
        let t = i as f32 / 26.0;
        let c = center(t);
        let hw = half_w(t);
        outline.push((c.0 + nx * hw, c.1 + ny * hw));
    }
    for i in (1..26).rev() {
        let t = i as f32 / 26.0;
        let c = center(t);
        let hw = half_w(t);
        outline.push((c.0 - nx * hw, c.1 - ny * hw));
    }
    outline.push(outline[0]);
    fill_poly(&mut pm, &outline, &wash);
    pl(&mut pm, &outline, 2.3, &ink);

    // petiole below the base
    ln(&mut pm, bx, by, bx + rng.uniform_f32(-30.0, 30.0), 568.0, 2.6, &ink);

    // midrib, tapering
    let rib: Vec<Pt> = (0..=12)
        .map(|i| center(i as f32 / 12.0))
        .collect();
    for b in 0..3 {
        let i0 = b * 12 / 3;
        let i1 = (b + 1) * 12 / 3;
        let w = 4.4 - b as f32 * 0.9;
        let band: Vec<Pt> = rib[i0..=i1].to_vec();
        pl(&mut pm, &band, w, &ink);
    }

    // secondaries + marginal loops, both sides
    for side in 0..2usize {
        let sgn = if side == 0 { 1.0 } else { -1.0 };
        let mut ends: Vec<Pt> = Vec::new();
        for i in 0..n_sec {
            let t = (i as f32 + 0.55) / n_sec as f32;
            let m0 = center(t);
            let t2 = t + 0.045;
            let c2 = center(t2);
            let hw = half_w(t2) * rng.uniform_f32(0.84, 0.93);
            let e = (c2.0 + nx * hw * sgn, c2.1 + ny * hw * sgn);
            let rad = rng.uniform_f32(0.08, 0.16);
            let is_acc = side == acc_side && i as usize == acc_idx;
            let paint: &Paint<'static> = if is_acc { &acc } else { &fine };
            let w = rng.uniform_f32(1.8, 2.3);
            qc(&mut pm, m0.0, m0.1, e.0, e.1, rad, w, paint);
            ends.push(e);
            // faint tertiary veinlets between this vein and the margin
            if rng.bernoulli(0.7) {
                let nv = rng.int(1, 4) as i32;
                for _ in 0..nv {
                    let tv = rng.uniform_f32(0.15, 0.45);
                    let vv = (m0.0 + (e.0 - m0.0) * tv, m0.1 + (e.1 - m0.1) * tv);
                    let vl = hw * rng.uniform_f32(0.3, 0.5);
                    ln(
                        &mut pm,
                        vv.0,
                        vv.1,
                        vv.0 + (e.0 - m0.0) * vl / 180.0 + nx * sgn * vl,
                        vv.1 + (e.1 - m0.1) * vl / 180.0 + ny * sgn * vl,
                        1.2,
                        &veinlet,
                    );
                }
            }
        }
        // closed loops near the margin: arc joining adjacent vein tips
        for i in 0..ends.len().saturating_sub(1) {
            let a = ends[i];
            let b = ends[i + 1];
            let outw = rng.uniform_f32(9.0, 16.0);
            let bulge = rng.uniform_f32(-3.0, 3.0);
            let arc = bulge_arc(a, b, -outw * sgn + bulge, 6);
            pl(&mut pm, &arc, 1.4, &mid);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 14 — fiddlehead spiral
// ---------------------------------------------------------------------------

/// FIDDLEHEAD — one logarithmic crozier coil, stroke heavy outside and
/// hairline inside, leaflets dwindling inward, a heavy stem below.
pub fn fiddlehead(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let soft = canvas::solid_a(pal.ink, 0.85);
    let hair = canvas::solid_a(pal.ink, 0.7);
    let echo_p = canvas::solid_a(pal.ink, 0.35);
    let acc = canvas::solid(pal.accent);

    let cx = rng.uniform_f32(278.0, 322.0);
    let cy = rng.uniform_f32(282.0, 322.0);
    let turns = rng.uniform_f32(2.7, 3.6);
    let r0 = rng.uniform_f32(7.0, 10.0);
    let rmax = rng.uniform_f32(205.0, 235.0);
    let hand = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
    let phase = rng.uniform_f32(0.0, TAU_F);
    let w_out = rng.uniform_f32(5.2, 6.6);
    let n_leaf = rng.int(22, 33) as i32; // 22..32 leaflets
    let stem_bow = rng.uniform_f32(-38.0, 38.0);

    let total = turns * TAU_F;
    let k = (r0 / rmax).ln() / total; // exponential rate
    let r_of = |th: f32| -> f32 { rmax * (k * th).exp() };
    let pt_of = |th: f32| -> Pt {
        let r = r_of(th);
        let a = phase + hand * th;
        (cx + r * a.cos(), cy + r * a.sin())
    };

    // stem from the outer end of the spiral down to the ground
    let outer = pt_of(0.0);
    let near = pt_of(total * 0.02);
    let tdx = outer.0 - near.0;
    let tdy = outer.1 - near.1;
    let tl = (tdx * tdx + tdy * tdy).max(1e-6).sqrt();
    let stem_dir = (tdx / tl, tdy / tl);
    let sx = cn(outer.0 - stem_dir.0 * 60.0 + stem_bow, 44.0, 556.0);
    let sy = cn(outer.1 - stem_dir.1 * 60.0 + 170.0, 44.0, 566.0);
    qc(&mut pm, outer.0, outer.1, sx, sy, 0.14, 4.8, &ink);
    qc(&mut pm, sx, sy, cn(sx + stem_bow * 0.5, 44.0, 556.0), 566.0, 0.12, 4.2, &ink);

    // the coil, drawn in bands so the stroke tapers inward
    let n_s = 140;
    let bands = 10;
    for b in 0..bands {
        let i0 = b * n_s / bands;
        let i1 = (b + 1) * n_s / bands;
        let w = lerp(w_out, 1.2, (b as f32 + 0.5) / bands as f32);
        let pts: Vec<Pt> = (i0..=i1)
            .map(|i| pt_of(total * i as f32 / n_s as f32))
            .collect();
        pl(&mut pm, &pts, w, &soft);
    }

    // echo hairline just outside the outer half of the coil
    let echo: Vec<Pt> = (0..=n_s / 2)
        .map(|i| {
            let th = total * i as f32 / n_s as f32;
            let p = pt_of(th);
            let r = r_of(th);
            let s = (r + 4.5) / r.max(1e-6);
            (cx + (p.0 - cx) * s, cy + (p.1 - cy) * s)
        })
        .collect();
    pl(&mut pm, &echo, 1.2, &echo_p);

    // leaflets on the outer whorls, shrinking inward
    let mut leaflets = 0;
    for i in 0..n_leaf {
        let th = total * i as f32 / n_leaf as f32;
        let r = r_of(th);
        if r < 0.42 * rmax {
            continue;
        }
        let p = pt_of(th);
        let frac = (r / rmax - 0.42) / 0.58;
        let l = (5.0 + 16.0 * frac) * rng.uniform_f32(0.75, 1.25);
        let rad_a = (p.1 - cy).atan2(p.0 - cx);
        let la = rad_a + hand * rng.uniform_f32(0.2, 0.7);
        let e = (p.0 + l * la.cos(), p.1 + l * la.sin());
        ln(&mut pm, p.0, p.1, e.0, e.1, 1.35, &hair);
        leaflets += 1;
    }
    let _ = leaflets;

    // one accent leaflet near the rim
    let th_a = total * rng.uniform_f32(0.02, 0.12);
    let pa = pt_of(th_a);
    let ra = (pa.1 - cy).atan2(pa.0 - cx);
    let la = ra + hand * 0.4;
    ln(&mut pm, pa.0, pa.1, pa.0 + 22.0 * la.cos(), pa.1 + 22.0 * la.sin(), 1.8, &acc);
    // the coil's hidden heart, accented once
    let heart = pt_of(total * 0.985);
    sc(&mut pm, heart.0, heart.1, 4.0, 1.4, &acc);
    pm
}

// ---------------------------------------------------------------------------
// species 15 — bronchial tree
// ---------------------------------------------------------------------------

/// BRONCHIAL TREE — dichotomous bifurcation from the trachea, tube
/// width following da Vinci's area law, round terminals, ~6-7 generations.
pub fn bronchi(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let fine = canvas::solid_a(pal.ink, 0.8);
    let term_p = canvas::solid_a(pal.ink, 0.9);
    let acc = canvas::solid(pal.accent);

    let tx = rng.uniform_f32(285.0, 315.0);
    let car_y = rng.uniform_f32(150.0, 185.0);
    let w0 = rng.uniform_f32(8.5, 11.0);
    let gens = rng.int(6, 8) as i32; // 6..7 generations
    let d_ang = rng.uniform_f32(0.34, 0.52);
    let len0 = rng.uniform_f32(88.0, 108.0);
    let len_decay = rng.uniform_f32(0.78, 0.86);
    let w_decay = rng.uniform_f32(0.70, 0.76);
    let acc_quad = rng.below(4);

    let mut bud = Budget::new(600);
    let mut terminals: Vec<(Pt, f32)> = Vec::new();

    // trachea down to the carina
    let midx = tx + rng.uniform_f32(-8.0, 8.0);
    pl(&mut pm, &[(tx, 42.0), (midx, car_y)], w0, &ink);
    // carina tick
    let ct = rng.uniform_f32(4.0, 7.0);
    ln(&mut pm, midx - ct, car_y + ct * 0.4, midx + ct, car_y + ct * 0.4, w0 * 0.5, &ink);

    fn bronch(
        pm: &mut Pixmap,
        rng: &mut Pcg64,
        x: f32,
        y: f32,
        ang: f32,
        w: f32,
        len: f32,
        gen: i32,
        d_ang: f32,
        len_decay: f32,
        w_decay: f32,
        bud: &mut Budget,
        terminals: &mut Vec<(Pt, f32)>,
        ink: &Paint<'static>,
        fine: &Paint<'static>,
    ) {
        if gen <= 0 {
            terminals.push(((x, y), w));
            return;
        }
        if !bud.ok() {
            terminals.push(((x, y), w));
            return;
        }
        let na = ang + rng.uniform_f32(-0.08, 0.08);
        let ex = x + len * na.cos();
        let ey = y + len * na.sin();
        if ex < 45.0 || ex > 555.0 || ey > 552.0 {
            terminals.push(((x, y), w));
            return;
        }
        let rad = rng.uniform_f32(0.02, 0.10);
        let paint: &Paint<'static> = if w > 2.2 { ink } else { fine };
        qc(pm, x, y, ex, ey, rad, w, paint);
        let cw = (w * w_decay).max(1.2);
        let cl = len * len_decay;
        let dl = d_ang * rng.uniform_f32(0.8, 1.25);
        let dr = d_ang * rng.uniform_f32(0.8, 1.25);
        let al = lerp(na - dl, PI_F * 0.5, 0.06); // slight gravity pull
        let ar = lerp(na + dr, PI_F * 0.5, 0.06);
        bronch(pm, rng, ex, ey, al, cw, cl, gen - 1, d_ang, len_decay, w_decay, bud, terminals, ink, fine);
        bronch(pm, rng, ex, ey, ar, cw, cl, gen - 1, d_ang, len_decay, w_decay, bud, terminals, ink, fine);
    }

    bronch(
        &mut pm,
        rng,
        midx,
        car_y,
        PI_F * 0.5,
        w0 * w_decay,
        len0,
        gens,
        d_ang,
        len_decay,
        w_decay,
        &mut bud,
        &mut terminals,
        &ink,
        &fine,
    );

    // round terminals — alveolar buds, one quadrant accented
    for &(t, w) in &terminals {
        let r = (w * 0.72).max(1.4);
        let quad = match (t.0 < 300.0, t.1 < 300.0) {
            (true, true) => 0usize,
            (false, true) => 1,
            (false, false) => 2,
            (true, false) => 3,
        };
        if quad == acc_quad {
            fc(&mut pm, t.0, t.1, r * 1.15, &acc);
        } else {
            fc(&mut pm, t.0, t.1, r, &term_p);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// registry
// ---------------------------------------------------------------------------

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "coral_fan",
        label: "CORAL FAN - ACROPORA BRANCHING",
        families: &["oxblood", "abyss", "salt"],
        draw: coral_fan,
    },
    EngineDef {
        name: "river_delta",
        label: "RIVER DELTA - DISTRIBUTARY NETWORK",
        families: &["sepia", "glacier"],
        draw: river_delta,
    },
    EngineDef {
        name: "lichtenberg",
        label: "LICHTENBERG FIGURE - ELECTRICAL DISCHARGE",
        families: &["charcoal", "abyss"],
        draw: lichtenberg,
    },
    EngineDef {
        name: "frost_fern",
        label: "FERN FROST - CRYSTAL FEATHERS",
        families: &["ice", "salt", "glacier"],
        draw: frost_fern,
    },
    EngineDef {
        name: "mud_crack",
        label: "DESICCATION CRACKS - MUD POLYGONS",
        families: &["rye", "sepia", "bone"],
        draw: mud_crack,
    },
    EngineDef {
        name: "roots",
        label: "ROOT BALL - RHIZOSPHERE",
        families: &["forest", "moss", "sepia"],
        draw: roots,
    },
    EngineDef {
        name: "mycelium",
        label: "MYCELIUM NETWORK - FUNGAL FORAGING",
        families: &["bone", "verdigris", "night"],
        draw: mycelium,
    },
    EngineDef {
        name: "ant_trail",
        label: "PHEROMONE TRAILS - ANT PATHS",
        families: &["sepia", "carnelian"],
        draw: ant_trail,
    },
    EngineDef {
        name: "ivy",
        label: "IVY CLIMB - SCANDENT LATTICE",
        families: &["forest", "moss"],
        draw: ivy,
    },
    EngineDef {
        name: "kelp",
        label: "KELP FOREST - LAMINARIA SWAY",
        families: &["glacier", "moss", "night"],
        draw: kelp,
    },
    EngineDef {
        name: "capillary",
        label: "CAPILLARY TREE - FLUID CLIMBING",
        families: &["bone", "ice"],
        draw: capillary,
    },
    EngineDef {
        name: "dendrite_solid",
        label: "SOLIDIFICATION DENDRITES - CRYSTAL BRANCHING",
        families: &["ice", "salt"],
        draw: dendrite_solid,
    },
    EngineDef {
        name: "vein_morpho",
        label: "LEAF VENATION - AUXIN CANALIZATION",
        families: &["forest", "verdigris", "bone"],
        draw: vein_morpho,
    },
    EngineDef {
        name: "fiddlehead",
        label: "FIDDLEHEAD SPIRAL - CROZIER COIL",
        families: &["moss", "sakura"],
        draw: fiddlehead,
    },
    EngineDef {
        name: "bronchi",
        label: "BRONCHIAL TREE - DA VINCI BIFURCATION",
        families: &["salt", "oxblood", "bone"],
        draw: bronchi,
    },
];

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
        assert_eq!(DEFS.len(), 15, "must contribute exactly 15 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
