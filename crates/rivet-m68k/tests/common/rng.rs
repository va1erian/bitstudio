//! Random numbers for random programs.

use rivet_mir::Ty;

/// xorshift64*.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// A number from 0 to `n - 1`.
    pub fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) % n
    }

    /// One of `items`.
    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u64) as usize]
    }

    /// A value of `ty`, often an edge case.
    pub fn value(&mut self, ty: Ty) -> i32 {
        let value: i64 = match self.below(4) {
            0 => self.pick(&[
                0, 1, -1, 2, 3, 4, 7, 8, 9, 16, 100, 127, 128, 255, 256, -2, -128, 1000,
            ]),
            1 => self.pick(&[
                0x7FFF,
                0x8000,
                0xFFFF,
                0x1_0000,
                -0x8000,
                -0x8001,
                0x7FFF_FFFF,
                -0x8000_0000,
                0x8000_0001,
                0x2_0000,
                -0x1_0000,
                0x1_8000,
                0x4000_0000,
            ]),
            2 => self.below(512) as i64 - 256,
            _ => self.below(1 << 32) as i64,
        };
        ty.wrap(value)
    }
}
