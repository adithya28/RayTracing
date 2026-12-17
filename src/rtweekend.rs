//! Common constants and helpers.
//!
//! Instead of pulling in the `rand` crate (the book uses a global C++ RNG),
//! we use a tiny, dependency-free xorshift64* generator that is handed
//! around explicitly. That keeps rendering deterministic per seed and makes
//! the multi-threaded renderer trivially race-free.

pub const PI: f64 = std::f64::consts::PI;

#[inline]
pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

/// A small, fast pseudo-random number generator (xorshift64*).
///
/// Good enough for Monte-Carlo sampling in this project; not
/// cryptographically secure.
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        // Avoid the fixed point at 0.
        Rng { state: seed.wrapping_mul(0x9E3779B97F4A7C15) | 1 }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    /// Uniform random f64 in `[0, 1)`.
    #[inline]
    pub fn random_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// Uniform random f64 in `[min, max)`.
    #[inline]
    pub fn random_range(&mut self, min: f64, max: f64) -> f64 {
        min + (max - min) * self.random_f64()
    }
}
