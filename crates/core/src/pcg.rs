//! PCG64 — self-contained deterministic PRNG (XSL-RR 128/64).
//!
//! The ONLY randomness source in the entire cover system. Implemented here
//! (instead of via a crate) so that "same text -> same cover, forever" can
//! never be broken by a dependency upgrade.

const MULTIPLIER: u128 = 0x2360_ED05_1FC6_5DA4_4385_DF64_9FCC_F645;

pub struct Pcg64 {
    state: u128,
    inc: u128,
}

impl Pcg64 {
    /// `seed_lo` drives the initial state, `seed_hi` picks the stream.
    pub fn new(seed_lo: u64, seed_hi: u64) -> Self {
        let mut r = Pcg64 {
            state: 0,
            inc: ((seed_hi as u128) << 1) | 1,
        };
        r.step();
        r.state = r.state.wrapping_add(seed_lo as u128);
        r.state = r.state.wrapping_add(seed_hi as u128);
        r.step();
        r
    }

    #[inline]
    fn step(&mut self) {
        self.state = self
            .state
            .wrapping_mul(MULTIPLIER)
            .wrapping_add(self.inc);
    }

    /// Core generator: 64 bits per call.
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.step();
        let lo = self.state as u64;
        let hi = (self.state >> 64) as u64;
        let xorshifted = hi ^ lo; // XSL
        let rot = (hi >> 58) as u32; // RR
        xorshifted.rotate_right(rot)
    }

    /// Uniform f64 in [0, 1).
    #[inline]
    pub fn f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
    }

    /// Uniform f64 in [a, b).
    #[inline]
    pub fn uniform(&mut self, a: f64, b: f64) -> f64 {
        a + self.f64() * (b - a)
    }

    /// Uniform f32 in [a, b) — for engines that run on f32 grids.
    #[inline]
    pub fn uniform_f32(&mut self, a: f32, b: f32) -> f32 {
        self.uniform(a as f64, b as f64) as f32
    }

    /// Random integer in [lo, hi) — mirrors numpy `integers(lo, hi)`.
    #[inline]
    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next_u64() % (hi - lo).max(1) as u64) as i64
    }

    /// Random index into a slice of length `n`.
    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n.max(1) as u64) as usize
    }

    /// Pick a random element.
    #[inline]
    pub fn choose<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    /// Pick a random boolean with probability `p` of true.
    #[inline]
    pub fn bernoulli(&mut self, p: f64) -> bool {
        self.f64() < p
    }

    /// Pick `k` distinct indices from `0..n` (like numpy choice, no replace).
    pub fn sample_indices(&mut self, n: usize, k: usize) -> Vec<usize> {
        let n = n.max(1);
        let mut idx: Vec<usize> = (0..n).collect();
        let k = k.min(n);
        for i in 0..k {
            let j = i + self.below(n - i);
            idx.swap(i, j);
        }
        idx.truncate(k);
        idx
    }

    /// Choose an index from a cumulative weight table.
    pub fn weighted(&mut self, cum: &[f64]) -> usize {
        let total = cum.last().copied().unwrap_or(0.0);
        if total <= 0.0 {
            return 0;
        }
        let t = self.f64() * total;
        for (i, c) in cum.iter().enumerate() {
            if t < *c {
                return i;
            }
        }
        cum.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let mut a = Pcg64::new(12345, 67890);
        let mut b = Pcg64::new(12345, 67890);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let mut c = Pcg64::new(12346, 67890);
        assert_ne!(a.next_u64(), c.next_u64());
    }

    #[test]
    fn ranges() {
        let mut r = Pcg64::new(1, 2);
        for _ in 0..1000 {
            let v = r.f64();
            assert!((0.0..1.0).contains(&v));
            let i = r.int(3, 7);
            assert!((3..7).contains(&i));
        }
    }
}
