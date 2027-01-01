//! How far away each pixel of a picture is, for a [`crate::Look::Pc`]: what is nearer covers
//! what is farther, whole faces or parts of them. A Nintendo 64 does the same.

use crate::view::View;

/// Which part of `behind` a mesh really is farther away: as on the
/// Nintendo 64 (`crates/rivet-n64/runtime/light.s`, `behind`), a 16th. Each pixel has its own
/// depth, so that a floor only has to lose against what lies flat on it.
const BEHIND: f64 = 16.0;

/// How far apart two faces may be, in parts of a unit, so that they count as one on the other,
/// of which the one that is drawn last is seen. Points are rounded to such parts.
const TOUCHING: f64 = 2.0;
/// The most that this may be of the distance, where a face is seen nearly from its edge.
const MOST_TOUCHING: f64 = 0.01;

/// How near each pixel is that is drawn so far.
#[derive(Default)]
pub(crate) struct Depths {
    width: usize,
    /// One divided by the depth, so that nothing has to be divided for most pixels. What is
    /// empty is 0.
    nearest: Vec<f32>,
}

impl Depths {
    /// Begins a picture of this size with nothing in it.
    pub fn clear(&mut self, width: usize, height: usize) {
        self.width = width;
        self.nearest.clear();
        self.nearest.resize(width * height, 0.0);
    }

    /// How near a face is at a pixel of the picture, if it is seen there.
    pub fn sees(&self, slope: &Slope, x: i32, y: i32) -> Option<f32> {
        let near = slope.at(x, y);
        let nearest = f64::from(self.nearest[self.index(x, y)]);
        (near >= nearest * (1.0 - slope.touching)).then_some(near as f32)
    }

    /// Something is that near there now.
    pub fn cover(&mut self, x: i32, y: i32, near: f32) {
        let index = self.index(x, y);
        self.nearest[index] = near;
    }

    fn index(&self, x: i32, y: i32) -> usize {
        y as usize * self.width + x as usize
    }
}

/// How far away a triangle is at each pixel.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Slope {
    /// One divided by the depth, which is what changes evenly over the screen: by how much with
    /// each pixel to the right and down, and what it is in the first.
    over_screen: [f64; 3],
    /// The same at its farthest corner and at its nearest. Corners are drawn on whole pixels,
    /// so that some pixels are beside the triangle, where its plane may be anywhere.
    ends: [f64; 2],
    /// Which part of the depth it may be farther away and still be seen.
    touching: f64,
    /// By how much it counts as farther away.
    behind: f64,
}

impl Slope {
    /// That of three places before the camera.
    pub fn new(corners: [[f64; 3]; 3], view: &View) -> Slope {
        let [a, b, c] = corners;
        let minus = |p: [f64; 3], q: [f64; 3]| [0, 1, 2].map(|n| p[n] - q[n]);
        let ([bx, by, bz], [cx, cy, cz]) = (minus(b, a), minus(c, a));
        let up = [by * cz - bz * cy, bz * cx - bx * cz, bx * cy - by * cx];
        let long = up.iter().map(|part| part * part).sum::<f64>().sqrt();
        let plane: f64 = (0..3).map(|n| up[n] * a[n]).sum();
        let inverse = corners.map(|corner| 1.0 / corner[2].max(1.0));
        let ends = [
            inverse.into_iter().fold(f64::MAX, f64::min),
            inverse.into_iter().fold(0.0, f64::max),
        ];
        // How far the camera is from the plane says how steeply it is seen.
        let away = plane.abs() / long;
        let is_seen = away > f64::EPSILON;
        Slope {
            over_screen: match is_seen {
                true => view.over_screen(up.map(|part| part / plane)),
                false => [0.0, 0.0, inverse.iter().sum::<f64>() / 3.0],
            },
            ends,
            touching: match is_seen {
                true => (TOUCHING / away).min(MOST_TOUCHING),
                false => MOST_TOUCHING,
            },
            behind: 0.0,
        }
    }

    /// The same, sorted so many parts of a unit behind where it is.
    pub fn behind(self, parts: i32) -> Slope {
        Slope {
            behind: f64::from(parts) / BEHIND,
            ..self
        }
    }

    /// One divided by the depth.
    fn at(&self, x: i32, y: i32) -> f64 {
        let [right, down, start] = self.over_screen;
        let inverse = start + down * f64::from(y) + right * f64::from(x);
        let [far, near] = self.ends;
        let inverse = inverse.clamp(far, near);
        match self.behind > 0.0 {
            true => inverse / (1.0 + inverse * self.behind),
            false => inverse,
        }
    }
}

#[cfg(test)]
mod tests {
    use rivet_mir::space::{Corner, Face, Mesh, Mix, Texture};

    use crate::{Look, Picture, Scene};

    const RED: [u8; 3] = [248, 0, 0];
    const GREEN: [u8; 3] = [0, 248, 0];

    /// A face through these points, in units, clockwise as the camera sees it.
    fn face(points: [[f64; 3]; 4], color: [u8; 3], mix: Option<Mix>) -> Mesh {
        let corner = |point| Corner {
            point,
            color,
            place: [0; 2],
        };
        Mesh {
            points: points
                .map(|point| point.map(|part| (part * 256.0) as i16))
                .into(),
            faces: vec![Face {
                corners: (0..4).map(corner).collect(),
                normal: [0, 0, -4096],
                texture: None,
                mix,
            }],
            ..Mesh::default()
        }
    }

    /// A wall, two units to each side, whose left and right edge are at these depths.
    fn wall([left, right]: [f64; 2], color: [u8; 3], mix: Option<Mix>) -> Mesh {
        let points = [
            [-2.0, 2.0, left],
            [2.0, 2.0, right],
            [2.0, -2.0, right],
            [-2.0, -2.0, left],
        ];
        face(points, color, mix)
    }

    /// Meshes, each with how far it is sorted behind where it is, eight units away.
    fn drawn(look: Look, meshes: &[(&Mesh, u16)], textures: &[Texture]) -> Picture {
        let mut scene = Scene::with(320, 240, look);
        scene.transform([[4096, 0, 0], [0, -4096, 0], [0, 0, 4096]], [0, 0, 8 << 16]);
        for (mesh, behind) in meshes {
            scene.mesh(mesh, 0x7FFF, *behind, false);
        }
        let mut picture = Picture::new(320, 240);
        scene.draw(textures, &mut picture);
        picture
    }

    fn at(picture: &Picture, x: usize) -> u16 {
        picture.pixels()[120 * 320 + x]
    }

    #[test]
    fn two_that_go_through_each_other_are_cut_where_they_meet() {
        let (left, right) = (wall([-2.0, 2.0], RED, None), wall([2.0, -2.0], GREEN, None));
        for meshes in [[(&left, 0), (&right, 0)], [(&right, 0), (&left, 0)]] {
            let picture = drawn(Look::Pc, &meshes, &[]);
            assert_eq!([at(&picture, 120), at(&picture, 200)], [0x1F, 0x3E0]);
            // A console shows one of both.
            let picture = drawn(Look::Console, &meshes, &[]);
            assert_eq!(at(&picture, 120), at(&picture, 200));
        }
    }

    #[test]
    fn a_solid_thing_is_seen_through_a_mixed_one_however_they_are_sorted() {
        let solid = wall([1.0; 2], GREEN, None);
        let glass = wall([0.0; 2], RED, Some(Mix::Half));
        // Also where it is sorted behind the wall, and so a console draws it first.
        for behind in [0, 30] {
            let picture = drawn(Look::Pc, &[(&solid, 0), (&glass, behind)], &[]);
            assert_eq!(at(&picture, 160), 0x1EF, "{behind}");
        }
        let glass = wall([2.0; 2], RED, Some(Mix::Half));
        let picture = drawn(Look::Pc, &[(&solid, 15), (&glass, 0)], &[]);
        assert_eq!(at(&picture, 160), 0x3E0, "nothing of it behind the wall");
    }

    #[test]
    fn of_two_in_one_plane_the_same_is_seen_everywhere() {
        let (first, second) = (wall([-2.0, 2.0], RED, None), wall([-2.0, 2.0], GREEN, None));
        let shown = |meshes: &[(&Mesh, u16)]| {
            let picture = drawn(Look::Pc, meshes, &[]);
            let red = picture.pixels().iter().filter(|p| **p == 0x1F).count();
            let green = picture.pixels().iter().filter(|p| **p == 0x3E0).count();
            (red > 1000, green > 1000, red.min(green))
        };
        assert_eq!(shown(&[(&first, 0), (&second, 0)]), (true, false, 0));
        assert_eq!(shown(&[(&first, 8), (&second, 0)]), (false, true, 0));
    }

    #[test]
    fn both_halves_of_a_bent_face_are_where_they_are() {
        // Its lower right corner comes two units to the camera, before the wall.
        let points = [
            [-2.0, 2.0, 0.0],
            [2.0, 2.0, 0.0],
            [2.0, -2.0, -2.0],
            [-2.0, -2.0, 0.0],
        ];
        let (bent, wall) = (face(points, RED, None), wall([-0.25; 2], GREEN, None));
        let picture = drawn(Look::Pc, &[(&bent, 0), (&wall, 0)], &[]);
        let seen = |x: usize, y: usize| picture.pixels()[y * 320 + x];
        assert_eq!([seen(110, 70), seen(205, 165)], [0x3E0, 0x1F]);
    }

    #[test]
    fn a_hole_in_a_texture_hides_nothing() {
        let hole = Texture {
            width: 1,
            height: 1,
            palette: vec![0; 16],
            pixels: vec![0],
        };
        let (mut near, far) = (wall([0.0; 2], RED, None), wall([1.0; 2], GREEN, None));
        near.faces[0].texture = Some(0);
        // Sorted far behind, so that it is drawn first.
        let picture = drawn(Look::Pc, &[(&near, 15), (&far, 0)], &[hole]);
        assert_eq!(at(&picture, 160), 0x3E0);
    }

    #[test]
    fn the_light_of_the_fog_on_a_solid_face_is_behind_what_is_mixed() {
        let plain = Texture {
            width: 1,
            height: 1,
            palette: vec![0x294A; 16],
            pixels: vec![1],
        };
        let mut solid = wall([1.0; 2], GREEN, None);
        solid.faces[0].texture = Some(0);
        let glass = wall([0.0; 2], RED, Some(Mix::Half));
        // Once it is sorted in front of the wall, and once behind, where it still is not.
        let [front, behind] = [0, 8].map(|behind| {
            let mut scene = Scene::with(320, 240, Look::Pc);
            scene.backdrop(0x7FFF);
            scene.fog(256, 16 * 256);
            scene.transform([[4096, 0, 0], [0, -4096, 0], [0, 0, 4096]], [0, 0, 8 << 16]);
            scene.mesh(&solid, 0x7FFF, 0, false);
            scene.mesh(&glass, 0x7FFF, behind, false);
            let mut picture = Picture::new(320, 240);
            scene.draw(std::slice::from_ref(&plain), &mut picture);
            picture
        });
        assert!(front.pixels() == behind.pixels());
    }
}
