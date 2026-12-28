//! The light of lamps on the corners of a mesh, with the numbers of the PlayStation's GTE
//! (psx-spx `geometrytransformationenginegte.md`, "MVMVA" and "GPL").
//!
//! At a distance of `d`, a lamp has `1 - (d / reach)²` of its light. For a point `p` and a
//! lamp at `l`, `d²` is `l² - 2 l p + p²`. So for each lamp there is a number to begin with,
//! three to multiply the point with, and one for `p²`, which is in the mesh. The second
//! processor does that for three lamps at once. `rivet-ps1/runtime/lamps.s` does the same.

use rivet_mir::space::Mesh;

/// How many lamps are worked on at once.
const AT_ONCE: usize = 3;

/// A lamp as the mesh sees it, in 64ths of a unit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lamp {
    pub at: [i16; 3],
    pub reach: u16,
    pub color: u16,
}

/// The numbers of a lamp for one mesh. How much light there is has as many bits as fit.
struct Fall {
    begin: i32,
    along: [i32; 3],
    square: i32,
    color: [i32; 3],
}

impl Lamp {
    /// `bits` are those that the squares of the points lack, and the tint has 4096 for 1.
    fn fall(&self, bits: u32, tint: [i32; 3]) -> Fall {
        let reach = u32::from(self.reach.clamp(128, 4096));
        let share = (1 << 31) / (reach * reach);
        let most = self.at.iter().fold(0, |all, at| all | at.unsigned_abs());
        // As few as possible, so that all numbers fit in 16 bits.
        let fits = |shift: &u32| {
            let most = u32::from(most).wrapping_mul(share) >> shift;
            (most | (share << 14) >> (shift + 17 - bits)) >> 15 == 0
        };
        let shift = (8..17).find(fits).unwrap_or(17);
        let at = self.at.map(i32::from);
        let along = at.map(|at| at.wrapping_mul(share as i32) >> shift);
        let far = at.iter().zip(along).map(|(at, along)| at * along);
        Fall {
            begin: (1 << (20 - shift)) - (far.fold(0, i32::wrapping_add) >> 11),
            along,
            square: ((share << 14) >> (shift + 17 - bits)) as i32,
            color: [0, 1, 2].map(|part| {
                let color = (crate::light::parts(self.color)[part] * tint[part]) >> 12;
                ((color << (shift - 6)) >> 8).min(0x7FFF)
            }),
        }
    }
}

/// How much light falls on each point of a mesh: red, green and blue, with 4096 for 1.
pub(crate) fn on_points(lamps: &[Lamp], mesh: &Mesh, tint: [i32; 3]) -> Vec<[i32; 3]> {
    let (squares, bits) = mesh.squares();
    let falls: Vec<Fall> = lamps.iter().map(|lamp| lamp.fall(bits, tint)).collect();
    let on = |(point, square): (&[i16; 3], &i16)| {
        let mut light = [0; 3];
        for falls in falls.chunks(AT_ONCE) {
            let much = falls.iter().map(|fall| fall.at(*point, *square));
            let much: Vec<i64> = much.collect();
            for (part, light) in light.iter_mut().enumerate() {
                let colors = falls.iter().map(|fall| i64::from(fall.color[part]));
                let sum: i64 = colors.zip(&much).map(|(color, much)| color * much).sum();
                *light += (sum >> 6) as i32;
            }
        }
        light
    };
    mesh.points.iter().zip(&squares).map(on).collect()
}

impl Fall {
    /// How much of its light is at a point.
    fn at(&self, point: [i16; 3], square: i16) -> i64 {
        let along = point.iter().zip(self.along);
        let along: i64 = along.map(|(n, by)| i64::from(*n) * i64::from(by)).sum();
        let much = i64::from(self.begin) + (along >> 12);
        let less = (i64::from(-self.square) * i64::from(square)) >> 12;
        (much + less).clamp(0, 0x7FFF)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [i32; 3] = [4096; 3];

    fn mesh(points: Vec<[i16; 3]>) -> Mesh {
        Mesh {
            points,
            ..Mesh::default()
        }
    }

    /// The most that the light of a lamp is off at the points of a floor, of 4096.
    fn error(half: i16, step: usize, lamp: Lamp) -> f64 {
        let along = || (-half..=half).step_by(step);
        let points = along().flat_map(|x| along().map(move |z| [x * 256, 0, z * 256]));
        let mesh = mesh(points.collect());
        let found = on_points(&[lamp], &mesh, WHITE);
        let off = mesh.points.iter().zip(found).map(|(point, [red, ..])| {
            let far = (0..3).map(|axis| f64::from(point[axis]) / 4.0 - f64::from(lamp.at[axis]));
            let share = far.map(|n| n * n).sum::<f64>() / f64::from(lamp.reach).powi(2);
            ((1.0 - share).max(0.0) * 4096.0 - f64::from(red)).abs()
        });
        off.fold(0.0, f64::max)
    }

    #[test]
    fn light_falls_with_the_square_of_the_distance() {
        let lamp = Lamp {
            at: [64, 128, 0],
            reach: 640,
            color: 0x7FFF,
        };
        let points = vec![
            [256, 512, 0],
            [256, 512, 1280],
            [256, 512, 2560],
            [-2560, 0, 0],
        ];
        let found = on_points(&[lamp], &mesh(points), WHITE);
        // What is cut off can leave a trace of it where it ends.
        let red = found.iter().map(|light| light[0] & !3);
        assert_eq!(red.collect::<Vec<_>>(), [4096, 3072, 0, 0]);
    }

    #[test]
    fn light_is_right_in_large_rooms() {
        for (half, reach, most) in [(34, 20, 12.0), (34, 5, 180.0), (12, 3, 180.0), (2, 8, 8.0)] {
            for at in [[0, 1, 0], [half, 2, -half], [half + reach / 2, 1, 7]] {
                let lamp = Lamp {
                    at: at.map(|n: i16| n * 64 + 9),
                    reach: reach as u16 * 64,
                    color: 0x7FFF,
                };
                let error = error(half, 2, lamp);
                assert!(error < most, "{half} {reach} {at:?}: {error}");
            }
        }
    }

    #[test]
    fn four_lamps_add_their_colours() {
        let lamp = |color| Lamp {
            at: [0; 3],
            reach: 640,
            color,
        };
        let lamps = [0x001F, 0x03E0, 0x7C00, 0x7FFF].map(lamp);
        assert_eq!(on_points(&lamps, &mesh(vec![[0; 3]]), WHITE), [[8192; 3]]);
        let tint = [4096, 2048, 0];
        let found = on_points(&lamps, &mesh(vec![[0; 3]]), tint);
        assert_eq!(found, [[8192, 4096, 0]]);
    }

    #[test]
    fn no_lamp_is_too_far_or_too_small() {
        let corner = [i16::MIN, i16::MAX, i16::MIN];
        let mesh = mesh(vec![corner, [0; 3], [i16::MAX; 3]]);
        for at in [i16::MIN, -0x3FFF, 0, 0x3FFF, i16::MAX] {
            for reach in [0, 128, 4096, u16::MAX] {
                let lamp = Lamp {
                    at: [at; 3],
                    reach,
                    color: 0x7FFF,
                };
                let found = on_points(&[lamp; 4], &mesh, WHITE);
                let most = found.into_iter().flatten().max().unwrap_or_default();
                // Four that are as bright as they can be leave room for two lights.
                assert!(
                    at.unsigned_abs() > 0x3FFF || most < 0x6000,
                    "{lamp:?} {most}"
                );
            }
        }
    }
}
