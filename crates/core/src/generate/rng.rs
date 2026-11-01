//! Seeded pseudo-random generator (same seed → same sequence).

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Simple LCG — deterministic, no external `rand` dependency.
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn from_seed_string(s: &str) -> Self {
        if s.trim().is_empty() {
            return Self::from_u64(1);
        }
        if let Ok(n) = s.trim().parse::<u64>() {
            return Self::from_u64(n);
        }
        let mut h = DefaultHasher::new();
        s.trim().hash(&mut h);
        Self::from_u64(h.finish())
    }

    pub fn from_u64(n: u64) -> Self {
        Self {
            state: n.max(1),
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        // LCG parameters (Numerical Recipes)
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.state
    }

    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn gen_bool(&mut self, probability: f32) -> bool {
        self.next_f32() < probability.clamp(0.0, 1.0)
    }

    pub fn gen_range_i32(&mut self, range: std::ops::RangeInclusive<i32>) -> i32 {
        let lo = *range.start();
        let hi = *range.end();
        if lo >= hi {
            return lo;
        }
        let span = (hi - lo + 1) as u64;
        lo + (self.next_u64() % span) as i32
    }

    pub fn gen_range_usize(&mut self, range: std::ops::RangeInclusive<usize>) -> usize {
        let lo = *range.start();
        let hi = *range.end();
        if lo >= hi {
            return lo;
        }
        let span = (hi - lo + 1) as u64;
        lo + (self.next_u64() % span) as usize
    }

    pub fn pick<'a, T>(&mut self, slice: &'a [T]) -> Option<&'a T> {
        if slice.is_empty() {
            None
        } else {
            Some(&slice[self.gen_range_usize(0..=slice.len() - 1)])
        }
    }

    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = self.gen_range_usize(0..=i);
            slice.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = Rng::from_seed_string("battlemap-test");
        let mut b = Rng::from_seed_string("battlemap-test");
        for _ in 0..20 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }
}
