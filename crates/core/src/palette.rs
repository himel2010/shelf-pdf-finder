//! Palette families — ported verbatim from the approved round-3 reference.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Rgb { r, g, b }
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb { r, g, b }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub name: &'static str,
    pub paper: Rgb,
    pub ink: Rgb,
    pub accent: Rgb,
    pub muted: Rgb,
    pub label: Rgb,
}

pub static PALETTES: [Palette; 24] = [
    Palette { name: "bone", paper: rgb(243,238,226), ink: rgb(27,24,20), accent: rgb(122,33,28), muted: rgb(107,98,87), label: rgb(122,33,28) },
    Palette { name: "ivory", paper: rgb(246,241,228), ink: rgb(33,29,21), accent: rgb(138,107,34), muted: rgb(110,103,91), label: rgb(138,107,34) },
    Palette { name: "oxblood", paper: rgb(245,239,227), ink: rgb(58,16,13), accent: rgb(185,138,47), muted: rgb(138,123,108), label: rgb(138,106,32) },
    Palette { name: "indigo", paper: rgb(34,43,74), ink: rgb(234,227,204), accent: rgb(210,166,63), muted: rgb(154,160,184), label: rgb(210,166,63) },
    Palette { name: "forest", paper: rgb(241,239,227), ink: rgb(46,74,51), accent: rgb(147,165,127), muted: rgb(124,130,114), label: rgb(95,122,82) },
    Palette { name: "coldblue", paper: rgb(246,248,246), ink: rgb(51,85,110), accent: rgb(143,178,206), muted: rgb(123,138,148), label: rgb(74,110,140) },
    Palette { name: "ice", paper: rgb(244,247,249), ink: rgb(28,42,51), accent: rgb(157,191,208), muted: rgb(110,127,136), label: rgb(65,103,138) },
    Palette { name: "charcoal", paper: rgb(43,42,39), ink: rgb(233,186,85), accent: rgb(194,84,51), muted: rgb(154,145,127), label: rgb(233,186,85) },
    Palette { name: "warmgray", paper: rgb(237,234,226), ink: rgb(35,32,27), accent: rgb(138,106,59), muted: rgb(111,106,95), label: rgb(111,78,36) },
    Palette { name: "night", paper: rgb(22,19,15), ink: rgb(237,229,207), accent: rgb(201,107,51), muted: rgb(140,133,120), label: rgb(201,107,51) },
    Palette { name: "meadow", paper: rgb(238,238,220), ink: rgb(49,80,31), accent: rgb(110,143,65), muted: rgb(123,132,104), label: rgb(78,107,46) },
    Palette { name: "destijl", paper: rgb(239,233,220), ink: rgb(25,23,18), accent: rgb(176,52,43), muted: rgb(124,116,104), label: rgb(138,106,34) },
    // ---- v5 families: twelve more color stories (append-only; the first
    //      twelve are locked byte-for-byte by the golden engine tests) ----
    Palette { name: "sakura", paper: rgb(247,238,231), ink: rgb(84,38,54), accent: rgb(192,106,124), muted: rgb(150,129,131), label: rgb(140,62,86) },
    Palette { name: "verdigris", paper: rgb(233,240,232), ink: rgb(22,84,80), accent: rgb(168,124,66), muted: rgb(119,138,127), label: rgb(34,110,102) },
    Palette { name: "ultramarine", paper: rgb(240,240,238), ink: rgb(24,38,112), accent: rgb(212,120,50), muted: rgb(122,127,152), label: rgb(36,52,140) },
    Palette { name: "sepia", paper: rgb(243,233,215), ink: rgb(87,63,40), accent: rgb(146,94,44), muted: rgb(149,131,104), label: rgb(108,76,42) },
    Palette { name: "abyss", paper: rgb(13,18,28), ink: rgb(168,196,214), accent: rgb(216,168,72), muted: rgb(96,110,130), label: rgb(216,168,72) },
    Palette { name: "moss", paper: rgb(233,238,226), ink: rgb(45,62,40), accent: rgb(150,124,60), muted: rgb(120,131,111), label: rgb(92,110,66) },
    Palette { name: "carnelian", paper: rgb(245,235,225), ink: rgb(96,32,24), accent: rgb(186,92,52), muted: rgb(148,120,102), label: rgb(126,44,32) },
    Palette { name: "glacier", paper: rgb(238,244,246), ink: rgb(38,62,82), accent: rgb(66,140,150), muted: rgb(123,146,155), label: rgb(46,110,126) },
    Palette { name: "plum", paper: rgb(240,233,238), ink: rgb(63,38,72), accent: rgb(172,124,60), muted: rgb(133,118,134), label: rgb(94,58,104) },
    Palette { name: "salt", paper: rgb(242,244,242), ink: rgb(58,72,92), accent: rgb(120,148,168), muted: rgb(124,136,146), label: rgb(70,96,124) },
    Palette { name: "rye", paper: rgb(240,231,205), ink: rgb(74,58,30), accent: rgb(130,106,36), muted: rgb(139,124,92), label: rgb(100,82,38) },
    Palette { name: "noir", paper: rgb(250,250,248), ink: rgb(16,16,16), accent: rgb(16,16,16), muted: rgb(120,120,118), label: rgb(16,16,16) },
];

pub fn palette(name: &str) -> Option<&'static Palette> {
    PALETTES.iter().find(|p| p.name == name)
}

/// Linear interpolation between two colours, `t` in [0, 1].
pub fn lerp(c1: Rgb, c2: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    Rgb::new(
        (c1.r as f64 + (c2.r as f64 - c1.r as f64) * t).round() as u8,
        (c1.g as f64 + (c2.g as f64 - c1.g as f64) * t).round() as u8,
        (c1.b as f64 + (c2.b as f64 - c1.b as f64) * t).round() as u8,
    )
}

/// 3-stop gradient: c1 at t=0, mid at t=0.5, c2 at t=1.
pub fn gradient3(c1: Rgb, mid: Rgb, c2: Rgb, t: f64) -> Rgb {
    if t < 0.5 {
        lerp(c1, mid, t * 2.0)
    } else {
        lerp(mid, c2, (t - 0.5) * 2.0)
    }
}
