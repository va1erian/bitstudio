//! Flat pictures that stand in a scene and always face the camera.

use rivet_mir::space::{self, Mix, UNIT};

use crate::text::WHITE;
use crate::{Corner, Face, Mesh, Point, Skin};

/// How high a board is in its mesh, in units.
///
/// The turn of a mesh can make it 8 times as large at most, so a board that were one unit
/// high could not be a tall tree. It is the prelude that scales it down.
pub const BOARD_HEIGHT: i16 = 4;

/// The part of a texture that is on a board, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The pixel in its upper left corner.
    pub corner: [u16; 2],
    /// Its width and height.
    pub size: [u16; 2],
}

/// The mesh of a frame that stands on its middle, looking to where `z` comes from, and is
/// mixed with what is behind it if `mix` says so.
///
/// # Errors
///
/// A frame that is not on the texture, or too wide for its height.
pub fn board(skin: Skin, frame: Frame, mix: Option<Mix>) -> Result<space::Mesh, String> {
    let Frame {
        corner: [left, top],
        size: [width, height],
    } = frame;
    let high = BOARD_HEIGHT * UNIT as i16;
    let half = (i32::from(high) * i32::from(width) / 2).checked_div(i32::from(height));
    let wide = half.and_then(|half| i16::try_from(half).ok());
    let wide = wide.ok_or_else(|| format!("{width}x{height} is too wide for a board"))?;
    let (right, bottom) = (left.saturating_add(width), top.saturating_add(height));
    let corners = [
        ([-wide, high, 0], [left, top]),
        ([wide, high, 0], [right, top]),
        ([wide, 0, 0], [right, bottom]),
        ([-wide, 0, 0], [left, bottom]),
    ];
    let point = |(at, _)| Point {
        name: String::new(),
        at,
    };
    let corner = |(point, (_, place))| Corner {
        point,
        place,
        color: WHITE,
        normal: None,
    };
    let mesh = Mesh {
        textures: Vec::new(),
        points: corners.into_iter().map(point).collect(),
        faces: vec![Face {
            corners: corners.into_iter().enumerate().map(corner).collect(),
            texture: Some(0),
            mix,
            line: 0,
        }],
        smooth: None,
    };
    mesh.build(&[skin]).map_err(|problem| problem.message)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKIN: Skin = Skin {
        number: 3,
        size: [64, 32],
    };

    #[test]
    fn a_board_stands_on_its_place_and_looks_at_the_viewer() {
        let frame = Frame {
            corner: [16, 0],
            size: [16, 32],
        };
        let mesh = board(SKIN, frame, Some(Mix::Add)).expect("it fits");
        let points = [[-256, 1024, 0], [256, 1024, 0], [256, 0, 0], [-256, 0, 0]];
        assert_eq!(mesh.points, points);
        let [face] = mesh.faces.as_slice() else {
            panic!("one face")
        };
        assert_eq!((face.normal, face.texture), ([0, 0, -4096], Some(3)));
        assert_eq!(face.mix, Some(Mix::Add));
        let places: Vec<_> = face.corners.iter().map(|corner| corner.place).collect();
        assert_eq!(places, [[16, 0], [31, 0], [31, 31], [16, 31]]);
    }

    #[test]
    fn what_cannot_be_a_board_is_told() {
        let sized =
            |corner, size| board(SKIN, Frame { corner, size }, None).expect_err("it is wrong");
        assert_eq!(sized([0, 0], [64, 0]), "64x0 is too wide for a board");
        assert_eq!(sized([0, 0], [64, 1]), "64x1 is too wide for a board");
        let outside = "80,0 is not on the texture, which is 64x32";
        assert_eq!(sized([48, 0], [32, 32]), outside);
        assert_eq!(sized([0, 0], [0, 32]), "the face has no area");
    }
}
