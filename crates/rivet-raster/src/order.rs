//! How much of a model is drawn in the wrong order, as machines sort whole faces by the mean
//! of their corners. The model is seen as a game shows it, and each pixel is compared with
//! what is nearest there.

use std::f64::consts::{PI, TAU};

use rivet_mir::space::{Corner, Mesh, UNIT};

use crate::face::Placed;
use crate::{Picture, Scene, triangle};

/// From how many sides [`Standing`] parts are looked at.
pub const SIDES: usize = 16;
/// The width and height of the picture.
const WIDE: u16 = 160;
/// How far away the picture is, and how far down one looks: the camera of
/// `docs/undergrounds/engine.md`, whose numbers these are compared with.
const LENS: f64 = 440.0;
const DOWN: f64 = 50.0 * PI / 180.0;
/// How far away the middle of a model is at least, in units.
const AWAY: f64 = 18.0;
/// The largest model, in units from its middle. Whoever is larger is not seen from outside.
const LARGEST: f64 = 32.0;
/// How much farther away than the nearest face another has to be so that it is wrong to see
/// it, in pixels, as wide as they are there: corners are on whole pixels, and two faces share
/// those at their edge.
const FARTHER: f64 = 0.75;
/// Colours that a face can have so that one knows it again. 0 is where there is none.
const NAMES: usize = 0x7FFF;

/// A mesh and how it stands in a model.
#[derive(Clone, Copy, Debug)]
pub struct Standing<'a> {
    /// The mesh.
    pub mesh: &'a Mesh,
    /// Its turn, with 4096 for 1.
    pub turn: [[i16; 3]; 3],
    /// Where its middle is, in units.
    pub at: [f64; 3],
}

/// Pixels of pictures of a model.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Order {
    /// Those that show something which is behind something else.
    pub wrong: usize,
    /// All that show the model.
    pub seen: usize,
}

impl Order {
    /// How many of a hundred pixels are wrong.
    pub fn percent(&self) -> f64 {
        100.0 * self.wrong as f64 / self.seen.max(1) as f64
    }
}

impl std::ops::AddAssign for Order {
    fn add_assign(&mut self, other: Order) {
        self.wrong += other.wrong;
        self.seen += other.seen;
    }
}

/// Looks at a model from all [`SIDES`], or not at all if it is too large to be seen as a
/// whole. Faces that are mixed with what is behind them are left out, and one that hides
/// another of the same colours or texture is not wrong.
pub fn order(parts: &[Standing<'_>]) -> Option<Order> {
    let Some((middle, reach)) = bounds(parts) else {
        return Some(Order::default());
    };
    if reach > LARGEST {
        return None;
    }
    let away = AWAY.max(reach * LENS / f64::from(WIDE / 2));
    let mut all = Order::default();
    for side in 0..SIDES {
        let eyes = Eyes::new(TAU * side as f64 / SIDES as f64, middle, away);
        all += eyes.look(parts);
    }
    Some(all)
}

/// The middle of all faces that are looked at, and how far their farthest corner is from it.
fn bounds(parts: &[Standing<'_>]) -> Option<([f64; 3], f64)> {
    let points: Vec<[f64; 3]> = parts
        .iter()
        .flat_map(|part| {
            let faces = part.mesh.faces.iter().filter(|face| face.mix.is_none());
            let corners = faces.flat_map(|face| &face.corners);
            corners.map(|corner| part.place(part.mesh.points[usize::from(corner.point)]))
        })
        .collect();
    let end = |end: fn(f64, f64) -> f64, axis: usize| {
        let along = points.iter().map(|point| point[axis]);
        along.reduce(end)
    };
    let mut middle = [0.0; 3];
    for (axis, middle) in middle.iter_mut().enumerate() {
        *middle = (end(f64::min, axis)? + end(f64::max, axis)?) / 2.0;
    }
    let far = |point: &[f64; 3]| dot(minus(*point, middle), minus(*point, middle)).sqrt();
    Some((middle, points.iter().map(far).fold(0.0, f64::max)))
}

impl Standing<'_> {
    fn place(&self, point: [i16; 3]) -> [f64; 3] {
        let point = point.map(|part| f64::from(part) / f64::from(UNIT));
        let turned = |row: usize| dot(self.turn[row].map(|part| f64::from(part) / 4096.0), point);
        [0, 1, 2].map(|axis| self.at[axis] + turned(axis))
    }
}

/// A camera that looks at the middle of a model.
struct Eyes {
    rows: [[f64; 3]; 3],
    middle: [f64; 3],
    away: f64,
}

/// A face that can be known again by its colour.
struct Known {
    /// What it looks like: whether a machine shows this one or one that is alike is the same.
    look: (Option<u16>, Vec<[u8; 3]>),
    /// Upright on it, and the distance of its plane, as the camera sees both.
    up: [f64; 3],
    plane: f64,
    /// How far away its nearest corner is, and its farthest.
    ends: [f64; 2],
}

impl Known {
    /// How far away the face is at a pixel. Its corners were moved to whole pixels, so that
    /// a pixel of a face that is seen from its edge may be far outside of the real one.
    fn depth(&self, x: usize, y: usize) -> f64 {
        let beside = |at: usize| (at as f64 - f64::from(WIDE / 2)) / LENS;
        let depth = self.plane / dot(self.up, [beside(x), beside(y), 1.0]);
        let [near, far] = self.ends;
        // An edge has no depth of its own, and neither has a place behind the camera.
        if depth > 0.0 {
            depth.clamp(near, far)
        } else {
            far
        }
    }
}

impl Eyes {
    fn new(yaw: f64, middle: [f64; 3], away: f64) -> Eyes {
        let ((side, ahead), (down, level)) = (yaw.sin_cos(), DOWN.sin_cos());
        // `y` goes down in a picture.
        let rows = [
            [ahead, 0.0, side],
            [side * down, -level, -ahead * down],
            [-side * level, -down, ahead * level],
        ];
        Eyes { rows, middle, away }
    }

    /// Where the camera has a place of the model.
    fn see(&self, place: [f64; 3]) -> [f64; 3] {
        let way = minus(place, self.middle);
        let [x, y, z] = self.rows.map(|row| dot(row, way));
        [x, y, z + self.away]
    }

    fn look(&self, parts: &[Standing<'_>]) -> Order {
        let mut scene = Scene::new(WIDE, WIDE);
        scene.lens(LENS as u16);
        let mut known = Vec::new();
        for part in parts {
            let named = self.name(part, &mut known);
            let turn = self.rows.map(|row| {
                [0, 1, 2].map(|column| {
                    let along = part.turn.map(|row| f64::from(row[column]));
                    dot(row, along).round() as i16
                })
            });
            scene.transform(turn, self.see(part.at).map(|at| (at * 65536.0) as i32));
            scene.mesh(&named, NAMES as u16, 0, false);
        }
        let nearest = nearest(&scene, &known);
        let mut picture = Picture::new(WIDE, WIDE);
        scene.draw(&[], &mut picture);
        compare(&picture, &nearest, &known)
    }

    /// The mesh with the number of each face as its colour, as [`Known`] has them.
    fn name(&self, part: &Standing<'_>, known: &mut Vec<Known>) -> Mesh {
        let mut faces = Vec::with_capacity(part.mesh.faces.len());
        for face in part.mesh.faces.iter().filter(|face| face.mix.is_none()) {
            if known.len() == NAMES {
                break;
            }
            let corners: Vec<[f64; 3]> = (face.corners.iter())
                .map(|corner| self.see(part.place(part.mesh.points[usize::from(corner.point)])))
                .collect();
            let up = upright(&corners);
            // One colour is the same on three and on four corners.
            let mut colors: Vec<[u8; 3]> = face.corners.iter().map(|c| c.color).collect();
            colors.dedup();
            let sum: f64 = corners.iter().map(|corner| dot(up, *corner)).sum();
            let depths = corners.iter().map(|corner| corner[2]);
            known.push(Known {
                look: (face.texture, colors),
                up,
                plane: sum / corners.len() as f64,
                ends: [
                    depths.clone().fold(f64::MAX, f64::min),
                    depths.fold(0.0, f64::max),
                ],
            });
            let color = colored(known.len());
            let mut face = face.clone();
            face.texture = None;
            for corner in &mut face.corners {
                *corner = Corner { color, ..*corner };
            }
            faces.push(face);
        }
        Mesh {
            points: part.mesh.points.clone(),
            normals: Vec::new(),
            faces,
        }
    }
}

/// How far away the nearest face is in each pixel, and which one that is.
fn nearest(scene: &Scene, known: &[Known]) -> Vec<Option<(f64, usize)>> {
    let mut nearest = vec![None; usize::from(WIDE) * usize::from(WIDE)];
    let mut one = Picture::new(WIDE, WIDE);
    for (_, face) in &scene.faces {
        let [rows, columns] = around(face);
        draw(face, &mut one);
        for y in rows {
            for x in columns.clone() {
                let at = y * usize::from(WIDE) + x;
                let name = usize::from(std::mem::take(&mut one.pixels[at]));
                let Some(face) = name.checked_sub(1) else {
                    continue;
                };
                let depth = known[face].depth(x, y);
                if nearest[at].is_none_or(|(nearest, _)| depth < nearest) {
                    nearest[at] = Some((depth, face));
                }
            }
        }
    }
    nearest
}

/// The rows and columns of the picture that a face may be in.
fn around(face: &Placed) -> [std::ops::Range<usize>; 2] {
    let range = |at: fn(&triangle::Corner) -> i32| {
        let all = face.corners.iter().map(at);
        let inside = |at: i32| at.clamp(0, i32::from(WIDE)) as usize;
        inside(all.clone().min().unwrap_or(0))..inside(all.max().unwrap_or(0) + 1)
    };
    [range(|corner| corner.y), range(|corner| corner.x)]
}

fn draw(face: &Placed, picture: &mut Picture) {
    let [a, b, c, d] = face.corners;
    if face.is_quad {
        triangle::draw(picture, [b, d, c], face.style.into(), None);
    }
    triangle::draw(picture, [a, b, c], face.style.into(), None);
}

fn compare(picture: &Picture, nearest: &[Option<(f64, usize)>], known: &[Known]) -> Order {
    let mut order = Order::default();
    for (at, (shown, nearest)) in picture.pixels().iter().zip(nearest).enumerate() {
        let (Some(shown), Some((depth, face))) = (usize::from(*shown).checked_sub(1), nearest)
        else {
            continue;
        };
        order.seen += 1;
        let (x, y) = (at % usize::from(WIDE), at / usize::from(WIDE));
        let is_behind = known[shown].depth(x, y) > depth * (1.0 + FARTHER / LENS);
        order.wrong += usize::from(is_behind && known[shown].look != known[*face].look);
    }
    order
}

/// The colour of a mesh that is this one of a picture.
fn colored(name: usize) -> [u8; 3] {
    [0, 5, 10].map(|shift| ((name >> shift & 31) << 3) as u8)
}

/// What is upright on a face; on one of four corners, on both of its diagonals.
fn upright(corners: &[[f64; 3]]) -> [f64; 3] {
    let (a, b) = match corners {
        [a, b, c, d] => (minus(*c, *a), minus(*d, *b)),
        [a, b, c, ..] => (minus(*b, *a), minus(*c, *a)),
        _ => return [0.0; 3],
    };
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|axis| a[axis] - b[axis])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::space::{Face, Mix};

    const RED: [u8; 3] = [255, 0, 0];
    const BLUE: [u8; 3] = [0, 0, 255];

    /// A closed box between two corners.
    fn block(least: [i16; 3], most: [i16; 3], color: [u8; 3]) -> Mesh {
        let [[a, b, c], [d, e, f]] = [least, most];
        let points = vec![
            [a, b, c],
            [d, b, c],
            [d, e, c],
            [a, e, c],
            [a, b, f],
            [d, b, f],
            [d, e, f],
            [a, e, f],
        ];
        let sides = [
            [3, 2, 1, 0],
            [6, 7, 4, 5],
            [7, 3, 0, 4],
            [2, 6, 5, 1],
            [7, 6, 2, 3],
            [0, 1, 5, 4],
        ];
        let corner = |point| Corner {
            point,
            color,
            place: [0; 2],
        };
        let faces = sides.map(|side| Face {
            corners: side.map(corner).to_vec(),
            normal: [0; 3],
            texture: None,
            mix: None,
        });
        Mesh {
            points,
            normals: Vec::new(),
            faces: faces.to_vec(),
        }
    }

    fn standing(mesh: &Mesh, at: [f64; 3]) -> Standing<'_> {
        Standing {
            mesh,
            turn: [[4096, 0, 0], [0, 4096, 0], [0, 0, 4096]],
            at,
        }
    }

    fn cube(color: [u8; 3]) -> Mesh {
        block([-128; 3], [128; 3], color)
    }

    #[test]
    fn what_stands_apart_is_drawn_in_order() {
        let (red, blue) = (cube(RED), cube(BLUE));
        let one = order(&[standing(&red, [0.0; 3])]).expect("it is seen");
        assert_eq!(one.wrong, 0);
        // A cube of one unit takes some 24 by 31 pixels, from 16 sides.
        assert!((8000..16000).contains(&one.seen), "{one:?}");
        let two = order(&[standing(&red, [0.0; 3]), standing(&blue, [3.0, 0.0, 0.0])]);
        let two = two.expect("it is seen");
        assert_eq!(two.wrong, 0);
        assert!(two.seen > one.seen);
    }

    #[test]
    fn what_reaches_into_something_large_is_partly_hidden() {
        // A long bar has its middle far from an end with something small on it.
        let bar = block([-1280, -64, -64], [1280, 64, 64], RED);
        let on_top = |color| block([1000, 32, -48], [1200, 128, 48], color);
        let seen = |mesh: &Mesh| {
            let parts = [standing(&bar, [0.0; 3]), standing(mesh, [0.0; 3])];
            order(&parts).expect("it is seen")
        };
        let blue = seen(&on_top(BLUE));
        assert!(blue.wrong > 100, "{blue:?}");
        assert!((0.1..50.0).contains(&blue.percent()), "{blue:?}");
        // Nobody sees which of two red faces it is, also if one has fewer corners.
        let mut red = on_top(RED);
        for face in &mut red.faces {
            face.corners.pop();
        }
        assert_eq!(seen(&red).wrong, 0);
    }

    #[test]
    fn a_face_seen_from_its_edge_is_as_far_as_its_corners() {
        // Flat on the way that the camera looks, but for a hair: its plane goes anywhere.
        let known = Known {
            look: (None, vec![RED]),
            up: [1.0, 0.0, 0.0001],
            plane: 0.0018,
            ends: [17.0, 19.0],
        };
        for x in [0, 79, 80, 81, 159] {
            let depth = known.depth(x, 80);
            assert!((17.0..=19.0).contains(&depth), "{x}: {depth}");
        }
        assert!((known.depth(80, 80) - 18.0).abs() < 0.001);
    }

    #[test]
    fn a_turn_changes_what_is_seen() {
        let bar = block([-64, -512, -64], [64, 512, 64], RED);
        let up = standing(&bar, [0.0; 3]);
        // `x` goes up instead.
        let turn = [[0, 4096, 0], [-4096, 0, 0], [0, 0, 4096]];
        let lying = Standing { turn, ..up };
        let [up, lying] = [up, lying].map(|one| order(&[one]).expect("it is seen"));
        assert_ne!(up.seen, lying.seen);
        assert_eq!([up.wrong, lying.wrong], [0, 0]);
    }

    #[test]
    fn what_is_too_large_has_no_order() {
        assert_eq!(order(&[]), Some(Order::default()));
        let cube = cube(RED);
        let far = [standing(&cube, [0.0; 3]), standing(&cube, [70.0, 0.0, 0.0])];
        assert_eq!(order(&far), None);
        // A beam of light is not looked at, however far away it is.
        let mut beam = cube.clone();
        for face in &mut beam.faces {
            face.mix = Some(Mix::Add);
        }
        let light = standing(&beam, [70.0, 0.0, 0.0]);
        assert_eq!(order(&[far[0], light]), order(&far[..1]));
    }
}
