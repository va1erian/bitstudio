//! Faces as the drawing chip can have them: flat pieces whose part of a texture fits into its
//! memory.

use rivet_mir::space::{Face, Mesh, Mix, Texture};

use crate::rdp::Window;
use crate::texture;

/// The parts of a pixel that places on a texture have.
const PIXEL: i16 = 32;

/// A corner of a piece.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Corner {
    pub point: [i16; 3],
    /// Where it looks, with 127 for a length of 1.
    pub looks: [i8; 3],
    pub color: [u8; 3],
    /// The place on the texture, in parts of a [`PIXEL`]: the middle of the pixel. 0 if there
    /// is none.
    pub place: [i16; 2],
}

/// A flat piece of a face, with at least three corners, clockwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub corners: Vec<Corner>,
    /// The texture and the part of it that is seen.
    pub texture: Option<(u16, Window)>,
    pub mix: Option<Mix>,
}

/// The pieces of a face of a mesh.
pub fn pieces(mesh: &Mesh, face: &Face, textures: &[Texture]) -> Vec<Piece> {
    let corners: Vec<Corner> = face.corners.iter().map(|c| corner(mesh, face, c)).collect();
    let piece = |corners: Vec<Corner>, texture| Piece {
        corners,
        texture,
        mix: face.mix,
    };
    let Some(number) = face.texture else {
        return vec![piece(corners, None)];
    };
    let size = texture::size(&textures[usize::from(number)]);
    let whole = window(&corners);
    if texture::fits(size, whole) {
        return vec![piece(corners, Some((number, whole)))];
    }
    // A face with four corners bends where the chip has two triangles of it.
    let halves = match corners[..] {
        [a, b, c, d] => vec![vec![a, b, d], vec![b, c, d]],
        _ => vec![corners],
    };
    let most = texture::most(size);
    let mut found = Vec::new();
    for half in halves {
        for column in strips(&half, 0, most[0]) {
            let cells = strips(&column, 1, most[1]).into_iter();
            found.extend(cells.map(|cell| {
                let window = window(&cell);
                piece(cell, Some((number, window)))
            }));
        }
    }
    found
}

fn corner(mesh: &Mesh, face: &Face, corner: &rivet_mir::space::Corner) -> Corner {
    let point = usize::from(corner.point);
    let looks = match face.normal {
        [0, 0, 0] => mesh.normals.get(point).copied().unwrap_or_default(),
        normal => normal,
    };
    let place = match face.texture {
        Some(_) => corner.place.map(|n| i16::from(n) * PIXEL + PIXEL / 2),
        None => [0; 2],
    };
    Corner {
        point: mesh.points[point],
        looks: looks.map(|n| ((i32::from(n) * 127 + 2048) >> 12).clamp(-127, 127) as i8),
        color: corner.color,
        place,
    }
}

/// The part of a texture between some corners.
pub fn window(corners: &[Corner]) -> Window {
    let pixels = |axis: usize| corners.iter().map(move |c| (c.place[axis] / PIXEL) as u16);
    Window {
        from: [0, 1].map(|axis| pixels(axis).min().unwrap_or_default()),
        to: [0, 1].map(|axis| pixels(axis).max().unwrap_or_default()),
    }
}

/// Cuts a piece into strips that have at most so many pixels along an axis of its texture.
/// Two faces with the same edge are cut at the same places there, as those are the same on
/// all of the texture.
fn strips(corners: &[Corner], axis: usize, most: u16) -> Vec<Vec<Corner>> {
    let Window { from, to } = window(corners);
    let step = most - 1;
    let first = from[axis] / step;
    // The last pixel of a strip is the first one of the next.
    let last = to[axis].saturating_sub(1).max(from[axis]) / step;
    let edge = |number: u16| (number * step) as i16 * PIXEL + PIXEL / 2;
    let strips = (first..=last).map(|number| {
        let begins = cut(corners, |c| {
            i32::from(c.place[axis]) - i32::from(edge(number))
        });
        cut(&begins, |c| {
            i32::from(edge(number + 1)) - i32::from(c.place[axis])
        })
    });
    strips.filter(|strip| strip.len() >= 3).collect()
}

/// What of a piece has no negative `distance`.
fn cut(corners: &[Corner], distance: impl Fn(&Corner) -> i32) -> Vec<Corner> {
    let next = corners.iter().cycle().skip(1);
    let mut left = Vec::with_capacity(corners.len() + 1);
    for (a, b) in corners.iter().zip(next) {
        let (from, to) = (distance(a), distance(b));
        if from >= 0 {
            left.push(*a);
        }
        // From the inside to the outside, so that both faces at an edge get the same.
        match (from, to) {
            (0.., ..0) if from > 0 => left.push(between(a, b, from, from - to)),
            (..0, 0..) if to > 0 => left.push(between(b, a, to, to - from)),
            _ => {}
        }
    }
    left
}

/// The corner that is `part` of `all` of the way from `a` to `b`.
fn between(a: &Corner, b: &Corner, part: i32, all: i32) -> Corner {
    let way = |a: i32, b: i32| {
        let more = i64::from(b - a) * i64::from(part) * 2 + i64::from(all);
        a + more.div_euclid(i64::from(all) * 2) as i32
    };
    let halves = |a: [i16; 3], b: [i16; 3]| [0, 1, 2].map(|n| way(a[n].into(), b[n].into()) as i16);
    let bytes = |n: usize| way(a.color[n].into(), b.color[n].into()) as u8;
    let looks = |n: usize| way(a.looks[n].into(), b.looks[n].into()) as i8;
    Corner {
        point: halves(a.point, b.point),
        looks: [0, 1, 2].map(looks),
        color: [0, 1, 2].map(bytes),
        place: [0, 1].map(|n| way(a.place[n].into(), b.place[n].into()) as i16),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mir::space;

    fn texture(side: u16) -> Texture {
        Texture {
            width: side,
            height: side,
            palette: vec![1; 16],
            pixels: vec![0; usize::from(side) * usize::from(side)],
        }
    }

    /// A square of so many units with so many pixels on it.
    fn square(pixels: u8) -> Mesh {
        let corners = [[0, 0], [1, 0], [1, 1], [0, 1]];
        let corner = |(point, [x, y]): (usize, [u8; 2])| space::Corner {
            point: point as u16,
            color: [x * 200, y * 200, 128],
            place: [x * pixels, y * pixels],
        };
        Mesh {
            points: corners
                .map(|[x, y]| [i16::from(x) * 2560, 0, i16::from(y) * 2560])
                .into(),
            normals: Vec::new(),
            faces: vec![Face {
                corners: corners.into_iter().enumerate().map(corner).collect(),
                normal: [0, 4096, 0],
                texture: Some(0),
                mix: None,
            }],
        }
    }

    /// Twice the area of a piece on its texture.
    fn area(piece: &Piece) -> i64 {
        let next = piece.corners.iter().cycle().skip(1);
        let sides = piece.corners.iter().zip(next);
        let part = |(a, b): (&Corner, &Corner)| {
            let [ax, ay] = a.place.map(i64::from);
            let [bx, by] = b.place.map(i64::from);
            ax * by - bx * ay
        };
        sides.map(part).sum()
    }

    #[test]
    fn a_face_that_fits_stays_whole() {
        let mesh = square(63);
        let found = pieces(&mesh, &mesh.faces[0], &[texture(64)]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].corners.len(), 4);
        assert_eq!(found[0].corners[2].place, [63 * 32 + 16; 2]);
        assert_eq!(found[0].corners[0].looks, [0, 127, 0]);
    }

    #[test]
    fn a_large_one_is_cut_without_gaps() {
        let mesh = square(255);
        let found = pieces(&mesh, &mesh.faces[0], &[texture(256)]);
        assert!(found.len() > 16);
        for piece in &found {
            let (_, window) = piece.texture.expect("it has a texture");
            assert!(texture::fits(crate::rdp::Size::Four, window));
            for corner in &piece.corners {
                // It is flat, and the texture lies evenly on it.
                for (axis, place) in [(0, corner.place[0]), (2, corner.place[1])] {
                    let wanted = f64::from(place - 16) / 32.0 / 255.0 * 2560.0;
                    assert!((f64::from(corner.point[axis]) - wanted).abs() < 1.0);
                }
            }
        }
        let all: i64 = found.iter().map(area).sum();
        assert_eq!(all, 2 * (255 * 32) * (255 * 32));
    }

    #[test]
    fn no_texture_has_no_window() {
        let mut mesh = square(20);
        mesh.faces[0].texture = None;
        let found = pieces(&mesh, &mesh.faces[0], &[]);
        assert_eq!(found[0].texture, None);
        assert_eq!(found[0].corners[2].place, [0; 2]);
    }
}
