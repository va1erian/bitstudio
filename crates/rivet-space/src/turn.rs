//! How a mesh is turned, as `__turn_by` of the library (`prelude/space/meshes.rv`) does it.

use std::f64::consts::TAU;

/// What `x`, `y` and `z` add to each of the three, row by row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn([[f64; 3]; 3]);

impl Turn {
    /// The turn of what is rolled about its own `z`, then pitched about `x` and then yawed
    /// about `y`, 65536 being a full turn.
    pub fn new(turn: [u16; 3]) -> Turn {
        let [(ys, yc), (ps, pc), (rs, rc)] =
            turn.map(|angle| (f64::from(angle) / 65536.0 * TAU).sin_cos());
        Turn([
            [yc * rc + ys * ps * rs, ys * ps * rc - yc * rs, ys * pc],
            [pc * rs, pc * rc, -ps],
            [yc * ps * rs - ys * rc, ys * rs + yc * ps * rc, yc * pc],
        ])
    }

    /// Where a point goes.
    pub fn of(&self, point: [f64; 3]) -> [f64; 3] {
        let sum = |row: [f64; 3]| (0..3).map(|axis| row[axis] * point[axis]).sum();
        self.0.map(sum)
    }

    /// The turn that is this one after `first`.
    pub fn after(&self, first: &Turn) -> Turn {
        let column = |axis: usize| self.of(first.0.map(|row| row[axis]));
        let columns = [0, 1, 2].map(column);
        Turn([0, 1, 2].map(|row| [0, 1, 2].map(|axis| columns[axis][row])))
    }

    /// Where a point was that the turn brought here.
    pub fn back(&self, point: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|axis| (0..3).map(|row| self.0[row][axis] * point[row]).sum())
    }

    /// The rows in numbers of 4096 for 1, as the machines take them.
    pub fn rows(&self) -> [[i16; 3]; 3] {
        self.0
            .map(|row| row.map(|part| (part * 4096.0).round() as i16))
    }
}
