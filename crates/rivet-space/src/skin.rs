//! What is wrong with the skin of a mesh. Machines sort whole faces, and that goes well for a
//! closed skin whose faces only meet at their edges: through an open edge one sees inside,
//! and of two faces that go through each other one hides all of the other
//! (`docs/undergrounds/engine.md`, "Faces in the right order").

use std::collections::HashMap;

use crate::{Error, Face, Mesh};

/// How far something has to reach through a face to count, in parts of a
/// [`UNIT`](rivet_mir::space::UNIT). Corners were moved to whole parts when they were saved.
const THROUGH: f64 = 1.5;

type Place = [i16; 3];

/// What is wrong with a skin.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Flaws {
    /// Edges at which no other face goes on, with the line of a face that has it.
    pub open: Vec<Error>,
    /// Pairs of faces that go through each other, with the line of the first.
    pub crossing: Vec<Error>,
}

impl Mesh {
    /// Looks for holes, and for faces that go through each other. Faces that are mixed with
    /// what is behind them are no skin, and are left out.
    pub fn flaws(&self) -> Flaws {
        let line = |face: usize| self.faces[face].line;
        let name = |[face, corner]: [usize; 2]| {
            let corners = &self.faces[face].corners;
            &self.points[corners[corner % corners.len()].point].name
        };
        let open = |[face, corner]: [usize; 2]| {
            let ends = [name([face, corner]), name([face, corner + 1])];
            Error {
                line: line(face),
                message: format!(
                    "no face goes on at the edge from `{}` to `{}`",
                    ends[0], ends[1]
                ),
            }
        };
        let crossing = |[one, other]: [usize; 2]| Error {
            line: line(one),
            message: format!("the face goes through that of line {}", line(other)),
        };
        Flaws {
            open: self.open_edges().into_iter().map(open).collect(),
            crossing: self.crossings().into_iter().map(crossing).collect(),
        }
    }

    /// The faces that are a skin, with their numbers.
    fn skin(&self) -> Vec<(usize, &Face)> {
        let faces = self.faces.iter().enumerate();
        faces.filter(|(_, face)| face.mix.is_none()).collect()
    }

    fn at(&self, face: &Face, corner: usize) -> Place {
        self.points[face.corners[corner % face.corners.len()].point].at
    }

    /// Edges at which no other face goes on, as [`Flaws::open`] has them: the number of a face
    /// and that of its corner where the edge begins.
    ///
    /// In a closed skin, each edge has one face for either way along it. Places count and not
    /// points, as two of these may be at one place.
    pub fn open_edges(&self) -> Vec<[usize; 2]> {
        let faces = self.skin();
        let edges = |face: &Face| -> Vec<[Place; 2]> {
            (0..face.corners.len())
                .map(|corner| [self.at(face, corner), self.at(face, corner + 1)])
                .collect()
        };
        let mut ways: HashMap<[Place; 2], usize> = HashMap::new();
        for edge in faces.iter().flat_map(|(_, face)| edges(face)) {
            *ways.entry(edge).or_default() += 1;
        }
        let mut open = Vec::new();
        for (number, face) in faces {
            for (corner, [from, to]) in edges(face).into_iter().enumerate() {
                let back = ways.get(&[to, from]).copied().unwrap_or(0);
                if from != to && ways[&[from, to]] > back {
                    open.push([number, corner]);
                }
            }
        }
        open
    }

    /// The numbers of each two faces that go through each other, as [`Flaws::crossing`] has
    /// them.
    pub fn crossings(&self) -> Vec<[usize; 2]> {
        let flats = self.skin().into_iter();
        let flats: Vec<_> = flats.map(|(n, face)| (n, self.flats(face))).collect();
        let mut crossing = Vec::new();
        for (place, (number, one)) in flats.iter().enumerate() {
            for (other_number, other) in &flats[place + 1..] {
                let cross = |a: &Flat| other.iter().any(|b| a.crosses(b));
                if one.iter().any(cross) {
                    crossing.push([*number, *other_number]);
                }
            }
        }
        crossing
    }

    /// The triangles that a face is drawn as. One with four corners may be bent, along the way
    /// from its second to its last (`rivet-raster/src/scene.rs`, `draw`).
    fn flats(&self, face: &Face) -> Vec<Flat> {
        let at = |corner: usize| self.at(face, corner).map(f64::from);
        match face.corners.len() {
            4 => vec![
                Flat::new([0, 1, 3].map(at), Some(1)),
                Flat::new([1, 2, 3].map(at), Some(2)),
            ],
            _ => vec![Flat::new([0, 1, 2].map(at), None)],
        }
    }
}

/// A triangle in space.
struct Flat {
    corners: [[f64; 3]; 3],
    /// The corner where the edge begins at which the other half of its face goes on.
    inner: Option<usize>,
    /// Upright on it, with a length of 1, or 0 without an area.
    up: [f64; 3],
    least: [f64; 3],
    most: [f64; 3],
}

impl Flat {
    fn new(corners: [[f64; 3]; 3], inner: Option<usize>) -> Flat {
        let [a, b, c] = corners;
        let up = product(way(a, b), way(a, c));
        let length = dot(up, up).sqrt();
        let end = |end: fn(f64, f64) -> f64| {
            [0, 1, 2].map(|axis| corners.iter().map(|c| c[axis]).reduce(end).unwrap_or(0.0))
        };
        Flat {
            up: up.map(|part| if length > 0.0 { part / length } else { 0.0 }),
            least: end(f64::min),
            most: end(f64::max),
            corners,
            inner,
        }
    }

    fn crosses(&self, other: &Flat) -> bool {
        self.is_near(other) && (self.goes_through(other) || other.goes_through(self))
    }

    fn is_near(&self, other: &Flat) -> bool {
        (0..3).all(|axis| {
            self.least[axis] <= other.most[axis] && other.least[axis] <= self.most[axis]
        })
    }

    /// Whether an edge of this one goes through the inside of the other.
    fn goes_through(&self, other: &Flat) -> bool {
        let next = |corner: usize| self.corners[(corner + 1) % self.corners.len()];
        self.corners
            .iter()
            .enumerate()
            .any(|(corner, from)| other.is_hit(*from, next(corner)))
    }

    /// Whether the way between two places goes through the inside, and is on both sides.
    fn is_hit(&self, from: [f64; 3], to: [f64; 3]) -> bool {
        let above = |place: [f64; 3]| dot(self.up, way(self.corners[0], place));
        let (first, last) = (above(from), above(to));
        if first.abs() < THROUGH || last.abs() < THROUGH || (first > 0.0) == (last > 0.0) {
            return false;
        }
        let along = first / (first - last);
        let hit = [0, 1, 2].map(|axis| from[axis] + (to[axis] - from[axis]) * along);
        self.has_inside(hit)
    }

    /// Whether a place in its plane is not only at its edge. Corners go clockwise, so that
    /// the inside is on the same side of all edges. What is at the inner edge is inside of the
    /// whole face, so it counts for both halves and neither leaves it to the other.
    fn has_inside(&self, place: [f64; 3]) -> bool {
        let count = self.corners.len();
        (0..count).all(|corner| {
            let from = self.corners[corner];
            let edge = way(from, self.corners[(corner + 1) % count]);
            let length = dot(edge, edge).sqrt();
            let inwards = product(self.up, edge);
            let least = if self.inner == Some(corner) {
                -THROUGH
            } else {
                THROUGH
            };
            dot(inwards, way(from, place)) > least * length
        })
    }
}

fn way(from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|axis| to[axis] - from[axis])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn product(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cube of two units, with one face a line.
    const CUBE: &str = "point a -1 -1 -1\npoint b 1 -1 -1\npoint c 1 1 -1\npoint d -1 1 -1
point e -1 -1 1\npoint f 1 -1 1\npoint g 1 1 1\npoint h -1 1 1
face d c b a\nface g h e f\nface h d a e\nface c g f b\nface h g c d\nface a b f e\n";

    fn flaws(text: &str) -> [Vec<String>; 2] {
        let flaws = Mesh::parse(text).expect("it is right").flaws();
        [flaws.open, flaws.crossing].map(|all| all.iter().map(ToString::to_string).collect())
    }

    fn none() -> Vec<String> {
        Vec::new()
    }

    #[test]
    fn a_cube_is_closed() {
        assert_eq!(flaws(CUBE), [none(), none()]);
        // Also if its corners are points of their own at the same places.
        let apart = CUBE.replace("face c g f b", "point i 1 1 -1\nface i g f b");
        assert_eq!(flaws(&apart), [none(), none()]);
    }

    #[test]
    fn a_hole_has_open_edges() {
        let [open, crossing] = flaws(&CUBE.replace("face a b f e\n", ""));
        assert_eq!(open.len(), 4, "{open:?}");
        assert_eq!(
            open[0],
            "line 9: no face goes on at the edge from `b` to `a`"
        );
        assert_eq!(crossing, none());
        // A face that looks the wrong way is one, too.
        let [open, _] = flaws(&CUBE.replace("face a b f e", "face e f b a"));
        assert_eq!(open.len(), 8, "{open:?}");
        // Something flat is closed if one sees it from both sides.
        let flat = "point a 0 0 0\npoint b 0 1 0\npoint c 1 0 0\nface a b c\n";
        assert_eq!(flaws(flat)[0].len(), 3);
        assert_eq!(flaws(&format!("{flat}face c b a")), [none(), none()]);
    }

    #[test]
    fn faces_that_go_through_each_other_are_found() {
        // A spike that is closed itself, from the inside of the cube to its outside.
        let spike = "point p 0.2 0 0.5\npoint q -0.2 0 0.5\npoint r 0 0.4 0.5\npoint s 0 0 -2
face p q r\nface s q p\nface s r q\nface s p r\n";
        let [open, crossing] = flaws(&format!("{CUBE}{spike}"));
        assert_eq!(open, none());
        let through = |line| format!("line 9: the face goes through that of line {line}");
        assert_eq!(crossing, [20, 21, 22].map(through));
        // One that only touches it from outside does not go through.
        let beside = spike.replace("0.5\n", "-1\n");
        assert_eq!(flaws(&format!("{CUBE}{beside}"))[1], none());
    }

    #[test]
    fn a_bent_face_does_not_go_through_its_neighbours() {
        // Narrow below, and two corners of the lid are a little higher.
        let bent = CUBE.replace("point d -1 1 -1", "point d -1 1.05 -1");
        let bent = bent.replace("point g 1 1 1", "point g 1 1.05 1");
        let bent = ["a", "b", "e", "f"].iter().fold(bent, |text, name| {
            let narrow = |line: &str| line.replace('1', "0.5");
            let lines = text.lines().map(|line| {
                if line.starts_with(&format!("point {name} ")) {
                    narrow(line)
                } else {
                    line.to_owned()
                }
            });
            lines.collect::<Vec<_>>().join("\n")
        });
        assert_eq!(flaws(&bent), [none(), none()]);
        // Whichever corner comes first.
        let other = bent.replace("face h g c d", "face g c d h");
        assert_eq!(flaws(&other), [none(), none()]);
    }

    #[test]
    fn nothing_is_lost_between_the_halves_of_a_face() {
        // A fin that stands in the lid, along either of its diagonals.
        for [near, far] in [["-0.5", "0.5"], ["0.5", "-0.5"]] {
            let fin = format!(
                "point p -0.5 0.5 {near}\npoint q -0.5 1.5 {near}\npoint r 0.5 1.5 {far}
point s 0.5 0.5 {far}\nface p q r s\nface s r q p\n"
            );
            let [open, crossing] = flaws(&format!("{CUBE}{fin}"));
            assert_eq!(open, none());
            let through = |line| format!("line 13: the face goes through that of line {line}");
            assert_eq!(crossing, [19, 20].map(through), "{near}");
        }
    }

    #[test]
    fn what_is_mixed_is_no_skin() {
        let glass = "point p -2 0 -2\npoint q -2 0 2\npoint r 2 0 2\npoint s 2 0 -2\n";
        let pane = format!("{CUBE}{glass}face p q r s mix=half\n");
        assert_eq!(flaws(&pane), [none(), none()]);
        let [open, crossing] = flaws(&pane.replace(" mix=half", ""));
        assert_eq!((open.len(), crossing.len()), (4, 4));
    }
}
