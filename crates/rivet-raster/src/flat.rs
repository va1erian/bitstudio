//! Pictures that lie flat on the screen, as the drawing chip draws its rectangles (psx-spx
//! `graphicsprocessingunitgpu.md`, "GPU Render Rectangle Commands").

use rivet_mir::space::{Mix, Texture};

use crate::Picture;
use crate::triangle::{mixed, pack, parts};

/// A part of a texture, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// The pixel in its upper left corner.
    pub corner: [usize; 2],
    /// Its width and height.
    pub size: [usize; 2],
}

impl Part {
    /// Whether all of it is on a texture, and there is some of it.
    pub fn is_on(&self, texture: &Texture) -> bool {
        let sides = [texture.width, texture.height].map(usize::from);
        (0..2).all(|axis| {
            let end = self.corner[axis].saturating_add(self.size[axis]);
            self.size[axis] > 0 && end <= sides[axis]
        })
    }
}

impl Picture {
    /// Draws a part that is on a texture over what is there, pixel by pixel with its corner
    /// at a place, its colours times `tint`. Its holes show what is behind it. Unlike faces,
    /// rectangles are not dithered.
    pub fn lay(
        &mut self,
        texture: &Texture,
        part: Part,
        [left, top]: [i32; 2],
        tint: u16,
        mix: Option<Mix>,
    ) {
        // 128 of each part leave a colour as it is.
        let tint = parts(tint).map(|part| (part + (part >> 4)) << 2);
        let rows = texture.pixels.chunks(texture.width.into());
        let ([across, down], [width, height]) = (part.corner, part.size);
        for (y, row) in (top..).zip(rows.skip(down).take(height)) {
            for (x, entry) in (left..).zip(row.iter().skip(across).take(width)) {
                let color = texture.palette[usize::from(*entry)];
                if color != 0 {
                    let color = parts(color);
                    let own = pack([0, 1, 2].map(|n| (color[n] * tint[n]) >> 4));
                    self.change(x, y, |behind| mixed(mix, behind, own));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_tinted_and_has_holes_and_ends_at_the_edge() {
        let texture = Texture {
            width: 2,
            height: 2,
            palette: vec![0, 0x7FFF, 0x001F, 0x8000],
            pixels: vec![1, 0, 2, 3],
        };
        let mut picture = Picture::new(3, 3);
        picture.clear(0x1234);
        let part = |corner, size| Part { corner, size };
        let all = part([0, 0], [2, 2]);
        picture.lay(&texture, all, [0, 0], 0x7FFF, None);
        assert_eq!(picture.pixels()[..2], [0x7FFF, 0x1234]);
        assert_eq!(picture.pixels()[3..5], [0x001F, 0], "black is seen");
        // Half of the red and nothing else.
        picture.lay(&texture, all, [2, 2], 0x0010, None);
        assert_eq!(picture.pixels()[8], 0x0010);
        picture.lay(&texture, all, [-1, -1], 0x7FFF, None);
        assert_eq!(picture.pixels()[0], 0);
        picture.lay(&texture, part([0, 1], [1, 1]), [0, 0], 0x7FFF, None);
        assert_eq!(picture.pixels()[..2], [0x001F, 0x1234]);
        // Red over blue and green, in both ways, and black over it.
        picture.clear(0x7FE0);
        picture.lay(
            &texture,
            part([0, 1], [2, 1]),
            [0, 0],
            0x7FFF,
            Some(Mix::Half),
        );
        assert_eq!(
            picture.pixels()[..2],
            [15 << 10 | 15 << 5 | 15, 15 << 10 | 15 << 5]
        );
        picture.clear(0x7FE0);
        picture.lay(
            &texture,
            part([0, 1], [2, 1]),
            [0, 0],
            0x7FFF,
            Some(Mix::Add),
        );
        assert_eq!(picture.pixels()[..2], [0x7FFF, 0x7FE0]);
        assert!(all.is_on(&texture) && !part([1, 0], [2, 1]).is_on(&texture));
        assert!(!part([0, 0], [0, 1]).is_on(&texture));
    }
}
