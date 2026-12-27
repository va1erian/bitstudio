//! The colour of a face, with the rounding of the PlayStation's GTE (psx-spx
//! `geometrytransformationenginegte.md`, "GTE Color Calculation Commands", `NCCS`).

/// What shines on the meshes that follow.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Light {
    /// Where it comes from, as the camera sees it.
    from: [i16; 3],
    color: [i32; 3],
    shade: [i32; 3],
}

/// The light on one mesh.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shine {
    /// Where it comes from, as the mesh sees it.
    from: [i16; 3],
    color: [i32; 3],
    shade: [i32; 3],
}

const ONE: i32 = 0x1000;

/// The parts of a 15-bit colour, with [`ONE`] for the most of each.
fn parts(color: u16) -> [i32; 3] {
    [0, 5, 10].map(|shift| {
        let part = i32::from(color >> shift & 31);
        (part + (part >> 4)) << 7
    })
}

impl Light {
    /// All white shade.
    pub const NONE: Light = Light {
        from: [0; 3],
        color: [0; 3],
        shade: [ONE; 3],
    };

    pub fn new(from: [i16; 3], color: u16, shade: u16) -> Light {
        Light {
            from,
            color: parts(color),
            shade: parts(shade),
        }
    }

    /// What is left of it for a mesh that is turned and tinted.
    pub fn on(&self, turn: &[[i16; 3]; 3], tint: u16) -> Shine {
        let from = [0, 1, 2].map(|column| {
            let along = turn.iter().zip(self.from);
            let sum: i32 = along
                .map(|(row, from)| i32::from(row[column]).wrapping_mul(from.into()))
                .fold(0, i32::wrapping_add);
            (sum >> 12) as i16
        });
        let tint = parts(tint);
        let tinted = |color: [i32; 3]| [0, 1, 2].map(|part| (color[part] * tint[part]) >> 12);
        Shine {
            from,
            color: tinted(self.color),
            shade: tinted(self.shade),
        }
    }
}

impl Shine {
    /// `NCCS`: a colour of a face that looks along `normal`.
    pub fn color(&self, normal: [i16; 3], color: [u8; 3]) -> [u8; 3] {
        let along = self.from.iter().zip(normal);
        let along: i64 = along.map(|(a, b)| i64::from(*a) * i64::from(b)).sum();
        let along = (along >> 12).clamp(0, 0x7FFF);
        [0, 1, 2].map(|part| {
            let light = (i64::from(self.shade[part]) << 12) + i64::from(self.color[part]) * along;
            let light = (light >> 12).clamp(0, 0x7FFF);
            ((i64::from(color[part]) * light) >> 12).min(255) as u8
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UPRIGHT: [[i16; 3]; 3] = [[0x1000, 0, 0], [0, 0x1000, 0], [0, 0, 0x1000]];
    const WHITE: u16 = 0x7FFF;

    #[test]
    fn colours_stay_without_a_light() {
        let shine = Light::NONE.on(&UPRIGHT, WHITE);
        assert_eq!(shine.color([0, 0, -4096], [1, 128, 255]), [1, 128, 255]);
        let red = Light::NONE.on(&UPRIGHT, 0x001F);
        assert_eq!(red.color([0, 0, -4096], [200, 200, 200]), [200, 0, 0]);
    }

    #[test]
    fn a_face_is_lit_as_much_as_it_looks_at_the_light() {
        let light = Light::new([0, 0, -4096], WHITE, 0).on(&UPRIGHT, WHITE);
        assert_eq!(light.color([0, 0, -4096], [200; 3]), [200; 3]);
        assert_eq!(light.color([0, 0, 4096], [200; 3]), [0; 3]);
        assert_eq!(light.color([0, 3547, -2048], [200; 3]), [100; 3]);
        // Both together are brighter than white, which there is no colour for.
        let bright = Light::new([0, 0, -4096], WHITE, WHITE).on(&UPRIGHT, WHITE);
        assert_eq!(bright.color([0, 0, -4096], [100, 200, 0]), [200, 255, 0]);
    }

    #[test]
    fn a_light_stays_where_it_is_when_a_mesh_turns() {
        // Turned so that its right side is to the front.
        let turned = [[0, 0, 0x1000], [0, 0x1000, 0], [-0x1000, 0, 0]];
        let light = Light::new([0, 0, -4096], WHITE, 0).on(&turned, WHITE);
        assert_eq!(light.color([4096, 0, 0], [80; 3]), [80; 3]);
        assert_eq!(light.color([0, 0, -4096], [80; 3]), [0; 3]);
    }
}
