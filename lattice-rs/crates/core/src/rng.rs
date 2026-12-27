//! Deterministic seeded RNG (SplitMix64 + FNV-1a string hash). No external crates.

pub fn hash_seed(input: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in input.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    if h == 0 {
        0x9e37_79b9_7f4a_7c15
    } else {
        h
    }
}

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9e37_79b9_7f4a_7c15
            } else {
                seed
            },
        }
    }
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(seed: &str) -> Self {
        Self::new(hash_seed(seed))
    }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }
    /// Inclusive integer range [lo, hi].
    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
        if hi <= lo {
            return lo;
        }
        let span = (hi - lo + 1) as u64;
        lo + (self.next_u64() % span) as i64
    }
    pub fn int_step(&mut self, lo: i64, hi: i64, step: i64) -> i64 {
        let step = step.max(1);
        if hi <= lo {
            return lo;
        }
        let count = ((hi - lo) / step) + 1;
        lo + ((self.next_u64() % count as u64) as i64) * step
    }
    pub fn f64_range(&mut self, lo: f64, hi: f64) -> f64 {
        if hi <= lo {
            lo
        } else {
            lo + self.next_f64() * (hi - lo)
        }
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.next_f64() < p
    }
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            items.swap(i, j);
        }
    }
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            Some(&items[(self.next_u64() as usize) % items.len()])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_sequence() {
        let mut a = Rng::from_str("seed-1");
        let mut b = Rng::from_str("seed-1");
        for _ in 0..20 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let mut c = Rng::from_str("seed-2");
        assert_ne!(a.next_u64(), c.next_u64());
    }
}
