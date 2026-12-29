//! Cutting off what of a face is too near, or farther beside the picture than the drawing
//! chip can count. The runtime of the PlayStation does the same with the same numbers
//! (`crates/rivet-ps1/runtime/cut.s`), so that both have the same pixels.

use crate::view::View;

/// How far from the middle of the picture a face may reach to each side, and up and down,
/// in pixels. The chip has 511 and 255 (`triangle.rs`); what is left is for what a corner
/// loses when it is rounded, of which there is most where it is nearest.
const SIDES: [i32; 2] = [480, 224];

/// A corner, as the camera sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Vertex {
    /// To the right, down and away.
    pub at: [i32; 3],
    pub color: [u8; 3],
    pub place: [u8; 2],
    /// The same in parts of a texel, as [`crate::sheet::fine`] has them, for a PC.
    pub exact: [i32; 2],
}

/// What is left of a face, with its corners in the same order. Fewer than three are none.
pub(crate) fn cut(face: Vec<Vertex>, view: &View) -> Vec<Vertex> {
    let (lens, near) = (view.lens(), view.near());
    let mut face = against(face, |[.., z]| z.wrapping_sub(near));
    for (axis, reach) in SIDES.into_iter().enumerate() {
        for sign in [1, -1] {
            face = against(face, |at| {
                let beside = at[axis].wrapping_mul(lens).wrapping_mul(sign);
                at[2].wrapping_mul(reach).wrapping_add(beside) >> 10
            });
        }
    }
    face
}

/// What of a face is on the side of a plane where the distance from it is not less than 0.
fn against(face: Vec<Vertex>, distance: impl Fn([i32; 3]) -> i32) -> Vec<Vertex> {
    let mut left = Vec::with_capacity(face.len() + 1);
    let next = face.iter().cycle().skip(1);
    for (corner, next) in face.iter().zip(next) {
        let (here, there) = (distance(corner.at), distance(next.at));
        if here >= 0 {
            left.push(*corner);
        }
        // From the inside to the outside, whichever way the side goes: a face that shares
        // it is cut in the same place.
        match (here >= 0, there >= 0) {
            (true, false) => left.push(between(corner, next, here, there)),
            (false, true) => left.push(between(next, corner, there, here)),
            _ => {}
        }
    }
    left
}

/// The place between two corners where the distance is 0.
fn between(inside: &Vertex, outside: &Vertex, here: i32, there: i32) -> Vertex {
    let whole = here.wrapping_sub(there);
    let much = here.wrapping_shl(12).checked_div(whole).unwrap_or(0);
    let mix = |a: i32, b: i32| a.wrapping_add(b.wrapping_sub(a).wrapping_mul(much) >> 12);
    let byte = |a: u8, b: u8| mix(a.into(), b.into()) as u8;
    Vertex {
        at: [0, 1, 2].map(|n| mix(inside.at[n], outside.at[n])),
        color: [0, 1, 2].map(|n| byte(inside.color[n], outside.color[n])),
        place: [0, 1].map(|n| byte(inside.place[n], outside.place[n])),
        exact: [0, 1].map(|n| mix(inside.exact[n], outside.exact[n])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(lens: u16) -> View {
        let mut view = View::new([160, 120]);
        view.set_lens(lens);
        view
    }

    fn vertex(at: [i32; 3]) -> Vertex {
        Vertex {
            at,
            color: [200, 100, 0],
            place: [0, 64],
            exact: [0, 64 << 8],
        }
    }

    /// Where a corner is on the screen, from its middle.
    fn seen(vertex: &Vertex, lens: i32) -> [i32; 2] {
        [0, 1].map(|n| vertex.at[n] * lens / vertex.at[2])
    }

    #[test]
    fn what_is_before_the_camera_stays() {
        let face = vec![
            vertex([0, 0, 400]),
            vertex([100, 0, 400]),
            vertex([0, 100, 900]),
        ];
        assert_eq!(cut(face.clone(), &view(256)), face);
    }

    #[test]
    fn what_is_behind_goes() {
        let face = vec![
            vertex([0, 0, -400]),
            vertex([100, 0, 0]),
            vertex([0, 100, 128]),
        ];
        assert!(cut(face, &view(256)).is_empty());
    }

    #[test]
    fn a_floor_through_the_camera_is_cut_at_its_feet() {
        // A square of 40 units, one below the camera.
        let mut face = [[-1, 1], [1, 1], [1, -1], [-1, -1]]
            .map(|[x, z]| vertex([x * 5120, 256, z * 5120]))
            .to_vec();
        face[2].color = [0, 100, 0];
        for lens in [64, 160, 256, 1024] {
            let left = cut(face.clone(), &view(lens));
            assert!((4..=9).contains(&left.len()), "{}", left.len());
            let lens = i32::from(lens);
            for corner in &left {
                assert!(corner.at[2] > lens / 2, "{corner:?}");
                let [x, y] = seen(corner, lens);
                assert!(x.abs() <= 511 && y.abs() <= 255, "{lens}: {x}, {y}");
                assert!(
                    (250..=256).contains(&corner.at[1]),
                    "still level: {corner:?}"
                );
                assert_eq!((corner.color[1], corner.place), (100, [0, 64]));
            }
            // It fills all of the picture's width below.
            let reach = |end: fn(i32, i32) -> i32| {
                let all = left.iter().map(|corner| seen(corner, lens)[0]);
                all.reduce(end).expect("corners")
            };
            assert!(reach(i32::min) < -160 && reach(i32::max) > 160);
        }
    }

    #[test]
    fn a_side_is_cut_in_the_same_place_from_both_sides() {
        let (a, b) = (vertex([90, 40, 700]), vertex([-300, 77, -250]));
        let one = cut(vec![a, b, vertex([5, 900, 800])], &view(256));
        let other = cut(vec![b, a, vertex([5, -900, 800])], &view(256));
        let shared = one.iter().filter(|corner| other.contains(corner));
        assert_eq!(shared.count(), 2);
    }

    #[test]
    fn places_beyond_all_bounds_do_no_harm() {
        let extremes = [i32::MIN, -1, 0, 1, i32::MAX];
        for x in extremes {
            for z in extremes {
                let face = vec![vertex([x, z, z]), vertex([z, x, 300]), vertex([1, 1, x])];
                assert!(cut(face, &view(1024)).len() <= 9);
            }
        }
    }
}
