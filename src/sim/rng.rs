//! Small deterministic random number generator (xorshift64).

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        // The all-zero state would only ever produce zeros.
        Rng { state: seed.max(1) }
    }

    pub fn state(&self) -> u64 {
        self.state
    }

    /// Uniform integer in `0..limit`.
    pub fn below(&mut self, limit: u32) -> u32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state >> 24) as u32 % limit
    }
}
