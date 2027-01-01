//! From the faces of a frame to its pixels.

use std::cmp::Reverse;

use rivet_mir::space::Texture;

use super::Scene;
use crate::Picture;
use crate::face::Placed;
use crate::look::Look;
use crate::sheet::Cover;
use crate::triangle::{self, Deep, Paint};

impl Scene {
    /// Draws the frame: on a console from the farthest face to the nearest. On a PC each
    /// pixel has a depth, and what is mixed with what is behind it comes last, as that has to
    /// be there. Where faces touch, their order still says which is seen.
    pub fn draw(&mut self, textures: &[Texture], picture: &mut Picture) {
        picture.clear(self.fog.backdrop);
        let has_depths = self.look == Look::Pc;
        if has_depths {
            self.depths.clear(picture.width, picture.height);
        }
        // The last one of a depth is drawn first.
        self.faces.reverse();
        self.faces
            .sort_by_key(|(depth, face)| (has_depths && face.is_see_through, Reverse(*depth)));
        for (_, face) in &self.faces {
            let texture = face.texture.and_then(|n| textures.get(usize::from(n)));
            let sheet = face.sheet.and_then(|n| self.sheets.get(n));
            let paint = Paint {
                style: face.style,
                mix: face.mix,
                cover: texture.map(|texture| Cover { texture, sheet }),
            };
            let Placed { corners, .. } = face;
            let [a, b, c, d] = *corners;
            let mut half = |corners, n: usize| {
                let deep = face.slopes.map(|slopes| Deep {
                    depths: &mut self.depths,
                    slope: slopes[n],
                    covers: !face.is_see_through,
                });
                triangle::draw(picture, corners, paint, deep);
            };
            // The chip begins with the second half, and takes its corners in this order
            // (`psoxide` `gpu.rs`, `draw_textured_shaded_quad`). It matters where two are
            // as far left (`triangle::leftmost`).
            if face.is_quad {
                half([b, d, c], 1);
            }
            half([a, b, c], 0);
        }
    }
}
