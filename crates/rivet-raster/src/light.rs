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
    /// Where a second light comes from, and half its colour. The other half is in the shade.
    glow: ([i16; 3], [i32; 3]),
}

const ONE: i32 = 0x1000;

/// The parts of a 15-bit colour, with [`ONE`] for the most of each.
pub(crate) fn parts(color: u16) -> [i32; 3] {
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
        Shine {
            from: turned_back(turn, self.from),
            color: tinted(self.color, tint),
            shade: tinted(self.shade, tint),
            glow: ([0; 3], [0; 3]),
        }
    }
}

/// A way that the camera sees, as a mesh with this turn sees it.
fn turned_back(turn: &[[i16; 3]; 3], way: [i16; 3]) -> [i16; 3] {
    [0, 1, 2].map(|column| {
        let along = turn.iter().zip(way);
        let sum: i32 = along
            .map(|(row, way)| i32::from(row[column]).wrapping_mul(way.into()))
            .fold(0, i32::wrapping_add);
        (sum >> 12) as i16
    })
}

fn tinted(color: [i32; 3], tint: u16) -> [i32; 3] {
    let tint = parts(tint);
    [0, 1, 2].map(|part| (color[part] * tint[part]) >> 12)
}

impl Shine {
    /// Adds a second light, which the camera sees `from` there.
    pub fn glow(&mut self, from: [i16; 3], color: u16, turn: &[[i16; 3]; 3], tint: u16) {
        let half = tinted(parts(color), tint).map(|part| part >> 1);
        for (shade, half) in self.shade.iter_mut().zip(half) {
            *shade += half;
        }
        self.glow = (turned_back(turn, from), half);
    }

    /// `NCCS`, or `NCS` and `DCPL`: a colour of a face that looks along `normal`, with
    /// what there is more of light in its corner.
    pub fn color(&self, normal: [i16; 3], color: [u8; 3], more: [i32; 3]) -> [u8; 3] {
        let light = self.falls(normal, self.shade);
        [0, 1, 2].map(|part| {
            let light = i64::from(light[part]) + i64::from(more[part]);
            ((i64::from(color[part]) * light) >> 12).min(255) as u8
        })
    }

    /// The light on a point that looks along `normal`, without the shade. A face whose
    /// points have a way to look has none itself, so that the shade falls on it once.
    pub fn on_point(&self, normal: [i16; 3]) -> [i32; 3] {
        self.falls(normal, [0; 3])
    }

    /// `NCS`: the light on what looks along `normal`, with 4096 for 1.
    fn falls(&self, normal: [i16; 3], shade: [i32; 3]) -> [i32; 3] {
        let looks = |from: [i16; 3]| {
            let along = from.iter().zip(normal);
            let along: i64 = along.map(|(a, b)| i64::from(*a) * i64::from(b)).sum();
            (along >> 12).clamp(0, 0x7FFF)
        };
        let (light, glow) = (looks(self.from), looks(self.glow.0));
        [0, 1, 2].map(|part| {
            let light = i64::from(self.color[part]) * light + i64::from(self.glow.1[part]) * glow;
            let light = ((i64::from(shade[part]) << 12) + light) >> 12;
            light.clamp(0, 0x7FFF) as i32
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UPRIGHT: [[i16; 3]; 3] = [[0x1000, 0, 0], [0, 0x1000, 0], [0, 0, 0x1000]];
    const WHITE: u16 = 0x7FFF;
    const NONE: [i32; 3] = [0; 3];

    #[test]
    fn colours_stay_without_a_light() {
        let shine = Light::NONE.on(&UPRIGHT, WHITE);
        assert_eq!(
            shine.color([0, 0, -4096], [1, 128, 255], NONE),
            [1, 128, 255]
        );
        let red = Light::NONE.on(&UPRIGHT, 0x001F);
        assert_eq!(red.color([0, 0, -4096], [200, 200, 200], NONE), [200, 0, 0]);
    }

    #[test]
    fn a_face_is_lit_as_much_as_it_looks_at_the_light() {
        let light = Light::new([0, 0, -4096], WHITE, 0).on(&UPRIGHT, WHITE);
        assert_eq!(light.color([0, 0, -4096], [200; 3], NONE), [200; 3]);
        assert_eq!(light.color([0, 0, 4096], [200; 3], NONE), [0; 3]);
        assert_eq!(light.color([0, 3547, -2048], [200; 3], NONE), [100; 3]);
        // Both together are brighter than white, which there is no colour for.
        let bright = Light::new([0, 0, -4096], WHITE, WHITE).on(&UPRIGHT, WHITE);
        assert_eq!(
            bright.color([0, 0, -4096], [100, 200, 0], NONE),
            [200, 255, 0]
        );
    }

    #[test]
    fn a_glow_is_half_everywhere_and_half_from_one_side() {
        let mut light = Light::new([0; 3], 0, 0).on(&UPRIGHT, WHITE);
        light.glow([0, 0, -4096], WHITE, &UPRIGHT, WHITE);
        assert_eq!(light.color([0, 0, -4096], [200; 3], NONE), [200; 3]);
        assert_eq!(light.color([4096, 0, 0], [200; 3], NONE), [100; 3]);
        assert_eq!(light.color([0, 0, 4096], [200; 3], NONE), [100; 3]);
        // Lamps shine wherever a face looks.
        assert_eq!(
            light.color([0, 0, 4096], [200; 3], [2048, 1024, 0]),
            [200, 150, 100]
        );
    }

    #[test]
    fn a_light_stays_where_it_is_when_a_mesh_turns() {
        // Turned so that its right side is to the front.
        let turned = [[0, 0, 0x1000], [0, 0x1000, 0], [-0x1000, 0, 0]];
        let light = Light::new([0, 0, -4096], WHITE, 0).on(&turned, WHITE);
        assert_eq!(light.color([4096, 0, 0], [80; 3], NONE), [80; 3]);
        assert_eq!(light.color([0, 0, -4096], [80; 3], NONE), [0; 3]);
    }
}
