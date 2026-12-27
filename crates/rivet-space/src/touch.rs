//! What one can touch in a level: the floors and walls that its meshes are.
//!
//! Programs do not work with faces when something moves, which would cost a console too much.
//! A face that one can stand on is a [`Floor`], a steeper one a [`Wall`] that is upright, and
//! one that is seen from below is neither. A [`Grid`] says which of them are near a place.

use rivet_mir::space::{Mesh, UNIT};

use crate::level::{PARTS, Place};
use crate::turn::Turn;

/// How upright a face looks that is still a floor: one that rises by 45 degrees, and a little
/// more, as its corners are rounded.
const LEVEL: f64 = 0.7;

/// The farthest that a wall holds something off, in units. A cell knows all walls so near.
pub const REACH: f64 = 2.0;

/// The most cells of a grid from side to side.
const MOST_CELLS: i32 = 32;

/// The parts of a unit that the corners of floors are counted in.
pub const STEPS: i32 = 64;

/// 1.0 in a `fix`.
const ONE: f64 = 65536.0;

/// A mesh in its place, which one cannot walk through.
#[derive(Clone, Copy, Debug)]
pub struct Solid<'a> {
    /// Its shape.
    pub mesh: &'a Mesh,
    /// Its yaw, pitch and roll, 65536 being a full turn.
    pub turn: [u16; 3],
    /// Where its middle is, in [`PARTS`].
    pub at: Place,
}

/// A face that one stands on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Floor {
    /// The `x` and `z` of its corners, in [`STEPS`], clockwise from above. The last two of a
    /// triangle are the same.
    pub corners: [[i16; 2]; 4],
    /// How much it rises for each unit along `x` and `z`, as `fix`.
    pub rise: [i32; 2],
    /// How high it is, or would be, where `x` and `z` are 0, as a `fix`.
    pub high: i32,
}

/// A face that one cannot walk through from where it is seen. All numbers are `fix`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wall {
    /// The `x` and `z` of its left end, seen from its front.
    pub from: [i32; 2],
    /// The way from there to its right end, with a length of 1.
    pub along: [i32; 2],
    /// How long it is.
    pub long: i32,
    /// The lowest and the highest place that it reaches.
    pub tall: [i32; 2],
}

/// Squares over a level, seen from above, and what is in each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    /// The least `x` and `z`, in units.
    pub corner: [i32; 2],
    /// The side of a square is 1 shifted left by this, in units.
    pub shift: u32,
    /// How many squares there are along `x` and `z`.
    pub size: [i32; 2],
    /// The squares, along `x` and then along `z`.
    pub cells: Vec<Cell>,
}

/// The numbers of the floors in a square of a [`Grid`], and of the walls that are not
/// farther than [`REACH`] from it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    /// Which of [`Touch::floors`].
    pub floors: Vec<u16>,
    /// Which of [`Touch::walls`].
    pub walls: Vec<u16>,
}

/// All that one can touch in a level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Touch {
    /// Where one stands.
    pub floors: Vec<Floor>,
    /// What stops one.
    pub walls: Vec<Wall>,
    /// Where they are.
    pub grid: Grid,
}

type Point = [f64; 3];

impl Touch {
    /// Adds the faces of a mesh. [`Touch::sort`] is needed after the last one.
    ///
    /// # Errors
    ///
    /// The mesh reaches farther from the middle than programs count.
    pub fn add(&mut self, solid: &Solid<'_>) -> Result<(), String> {
        let turn = Turn::new(solid.turn);
        let middle = solid.at.map(|part| f64::from(part) / f64::from(PARTS));
        // Rounded here, so that faces that share an edge still do.
        let place = |point: &[i16; 3]| {
            let turned = turn.of(point.map(|part| f64::from(part) / f64::from(UNIT)));
            let steps = f64::from(STEPS);
            [0, 1, 2].map(|axis| ((turned[axis] + middle[axis]) * steps).round() / steps)
        };
        let points: Vec<Point> = solid.mesh.points.iter().map(place).collect();
        let most = f64::from(i16::MAX / STEPS as i16);
        if points.iter().flatten().any(|part| part.abs() > most) {
            return Err(format!(
                "it reaches farther than {most} units from the middle; what is so far away can \
                 only be a `ghost`"
            ));
        }
        for face in &solid.mesh.faces {
            let corners = face.corners.iter();
            let corners: Vec<Point> = corners.map(|c| points[usize::from(c.point)]).collect();
            match corners.as_slice() {
                // The halves that a machine draws, of one that is not flat.
                [a, b, c, d] if !is_even(&corners) => {
                    self.face(&[*a, *b, *d]);
                    self.face(&[*b, *c, *d]);
                }
                all => self.face(all),
            }
        }
        Ok(())
    }

    fn face(&mut self, corners: &[Point]) {
        // Rounding may have left it without an area.
        let Some(normal) = normal(corners) else {
            return;
        };
        if normal[1] >= LEVEL {
            self.floors.push(floor(corners, normal));
        } else if normal[1] > -LEVEL {
            self.walls.push(wall(corners, normal));
        }
    }

    /// Makes the grid.
    pub fn sort(&mut self) {
        let floors: Vec<Bounds> = self.floors.iter().map(Floor::bounds).collect();
        let walls: Vec<Bounds> = self.walls.iter().map(Wall::bounds).collect();
        let all = floors.iter().chain(&walls).copied().reduce(Bounds::with);
        self.grid = all.map(Grid::over).unwrap_or_default();
        for (number, bounds) in floors.iter().enumerate() {
            self.grid
                .put(bounds, |cell| cell.floors.push(number as u16));
        }
        for (number, bounds) in walls.iter().enumerate() {
            self.grid.put(bounds, |cell| cell.walls.push(number as u16));
        }
    }
}

/// Whether four corners are in one plane and form no hollow.
fn is_even(corners: &[Point]) -> bool {
    let normals = [0, 1, 2, 3].map(|n| {
        let corner = |n: usize| corners[n % 4];
        normal(&[corner(n), corner(n + 1), corner(n + 2)])
    });
    let [Some(first), others @ ..] = normals else {
        return false;
    };
    let dot = |other: &Point| (0..3).map(|axis| first[axis] * other[axis]).sum::<f64>();
    let same = |other: &Option<Point>| other.as_ref().is_some_and(|other| dot(other) > 0.9999);
    others.iter().all(same)
}

/// Where a face looks, with a length of 1.
fn normal(corners: &[Point]) -> Option<Point> {
    let way =
        |from: usize, to: usize| [0, 1, 2].map(|axis| corners[to][axis] - corners[from][axis]);
    let (a, b) = match corners.len() {
        3 => (way(0, 1), way(0, 2)),
        _ => (way(0, 2), way(1, 3)),
    };
    let cross = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let length = cross.iter().map(|part| part * part).sum::<f64>().sqrt();
    (length > 0.0).then(|| cross.map(|part| part / length))
}

fn fix(value: f64) -> i32 {
    (value * ONE).round() as i32
}

fn floor(corners: &[Point], normal: Point) -> Floor {
    let corner = |n: usize| {
        let [x, _, z] = corners[n.min(corners.len() - 1)];
        [x, z].map(|part| (part * f64::from(STEPS)) as i16)
    };
    let rise = [normal[0], normal[2]].map(|part| -part / normal[1]);
    let [x, y, z] = corners[0];
    Floor {
        corners: [0, 1, 2, 3].map(corner),
        rise: rise.map(fix),
        high: fix(y - x * rise[0] - z * rise[1]),
    }
}

/// The wall that a steep face is. One that leans stands where it comes out farthest, so that
/// nobody gets into it.
fn wall(corners: &[Point], normal: Point) -> Wall {
    let length = normal[0].hypot(normal[2]);
    let out = [normal[0] / length, normal[2] / length];
    let along = [out[1], -out[0]];
    let most = |way: [f64; 2]| {
        let far = corners.iter().map(|[x, _, z]| x * way[0] + z * way[1]);
        far.fold(f64::NEG_INFINITY, f64::max)
    };
    let (front, right) = (most(out), most(along));
    let left = -most(along.map(|part| -part));
    let high = |a: f64, corner: &Point| a.max(corner[1]);
    let low = |a: f64, corner: &Point| a.min(corner[1]);
    Wall {
        from: [0, 1].map(|axis| fix(out[axis] * front + along[axis] * left)),
        along: along.map(fix),
        long: fix(right - left),
        tall: [
            fix(corners.iter().fold(f64::INFINITY, low)),
            fix(corners.iter().fold(f64::NEG_INFINITY, high)),
        ],
    }
}

/// A part of a level seen from above, in units: its least and its greatest `x` and `z`.
#[derive(Clone, Copy)]
struct Bounds {
    least: [f64; 2],
    most: [f64; 2],
}

impl Bounds {
    fn of(points: &[[f64; 2]]) -> Bounds {
        let first = Bounds {
            least: [f64::INFINITY; 2],
            most: [f64::NEG_INFINITY; 2],
        };
        let add = |bounds: Bounds, point: &[f64; 2]| {
            bounds.with(Bounds {
                least: *point,
                most: *point,
            })
        };
        points.iter().fold(first, add)
    }

    fn with(self, other: Bounds) -> Bounds {
        Bounds {
            least: [0, 1].map(|axis| self.least[axis].min(other.least[axis])),
            most: [0, 1].map(|axis| self.most[axis].max(other.most[axis])),
        }
    }

    fn wider(self, by: f64) -> Bounds {
        Bounds {
            least: self.least.map(|part| part - by),
            most: self.most.map(|part| part + by),
        }
    }
}

impl Floor {
    fn bounds(&self) -> Bounds {
        let steps = f64::from(STEPS);
        let corners = self.corners;
        Bounds::of(&corners.map(|corner| corner.map(|part| f64::from(part) / steps)))
    }
}

impl Wall {
    /// Those of all that it holds off.
    fn bounds(&self) -> Bounds {
        let from = self.from.map(|part| f64::from(part) / ONE);
        let long = f64::from(self.long) / ONE;
        let to = [0, 1].map(|axis| from[axis] + f64::from(self.along[axis]) / ONE * long);
        Bounds::of(&[from, to]).wider(REACH)
    }
}

impl Grid {
    /// An empty one with the smallest squares that are not too many.
    fn over(bounds: Bounds) -> Grid {
        let squares = |shift: u32| {
            let square = |place: f64| (place.floor() as i32) >> shift;
            let first = bounds.least.map(square);
            let last = bounds.most.map(square);
            (first, [0, 1].map(|axis| last[axis] - first[axis] + 1))
        };
        // From 4 units on. With squares of 64, all that floors reach is no more than 17.
        let fits = |shift: &u32| squares(*shift).1.iter().all(|count| *count <= MOST_CELLS);
        let shift = (2..=6).find(fits).unwrap_or(6);
        let (first, size) = squares(shift);
        Grid {
            corner: first.map(|square| square << shift),
            shift,
            size,
            cells: vec![Cell::default(); (size[0] * size[1]) as usize],
        }
    }

    /// Adds something to all squares that it is in.
    fn put(&mut self, bounds: &Bounds, mut add: impl FnMut(&mut Cell)) {
        let square = |place: f64, axis: usize| {
            ((place.floor() as i32 - self.corner[axis]) >> self.shift).clamp(0, self.size[axis] - 1)
        };
        let [left, near] = [0, 1].map(|axis| square(bounds.least[axis], axis));
        let [right, far] = [0, 1].map(|axis| square(bounds.most[axis], axis));
        let across = self.size[0];
        for z in near..=far {
            for x in left..=right {
                add(&mut self.cells[(z * across + x) as usize]);
            }
        }
    }
}

#[cfg(test)]
mod tests;
