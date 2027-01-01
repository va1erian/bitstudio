//! How far away each pixel of a picture is, for a [`crate::Look::Pc`]: what is nearer covers
//! what is farther, whole faces or parts of them. A Nintendo 64 does the same.

use crate::view::View;

/// Which part of `behind` a mesh really is farther away: as on the
/// Nintendo 64 (`crates/rivet-n64/runtime/light.s`, `behind`), a 16th. Each pixel has its own
/// depth, so that a floor only has to lose against what lies flat on it.
const BEHIND: f64 = 16.0;

/// How far apart two faces may be, in parts of a unit, so that they count as one on the other,
/// of which the one with less `behind` is seen, or else the one that is drawn last. Points are
/// rounded to such parts, and the turn of a large mesh moves its ends by one or two more.
const TOUCHING: f64 = 3.0;
/// The most that this may be of the distance, where a face is seen nearly from its edge.
const MOST_TOUCHING: f64 = 0.01;

/// How near each pixel is that is drawn so far.
#[derive(Default)]
pub(crate) struct Depths {
    width: usize,
    nearest: Vec<Near>,
}

/// How near something is at a pixel.
#[derive(Clone, Copy, Default)]
pub(crate) struct Near {
    /// One divided by the depth, so that nothing has to be divided for most pixels. Where
    /// nothing is, it is 0.
    inverse: f32,
    /// By how much it counts as farther away.
    behind: f32,
}

// What is asked for each pixel is `inline`: as calls, it took twice as long.
impl Depths {
    /// Begins a picture of this size with nothing in it.
    pub fn clear(&mut self, width: usize, height: usize) {
        self.width = width;
        self.nearest.clear();
        self.nearest.resize(width * height, Near::default());
    }

    /// How near a face is at a pixel of the picture, if it is seen there.
    #[inline]
    pub fn sees(&self, slope: &Slope, x: i32, y: i32) -> Option<Near> {
        let inverse = slope.at(x, y) as f32;
        let behind = slope.behind as f32;
        let nearest = self.nearest[self.index(x, y)];
        let [less, more] = slope.enough;
        let enough = if behind > nearest.behind { more } else { less };
        (inverse >= nearest.inverse * enough).then_some(Near { inverse, behind })
    }

    /// Something is that near there now.
    #[inline]
    pub fn cover(&mut self, x: i32, y: i32, near: Near) {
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
    /// How near it has to be to be seen, as a part of how near something else is: what has no
    /// less `behind` than this, and what has less.
    enough: [f32; 2],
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
        let touching = match is_seen {
            true => (TOUCHING / away).min(MOST_TOUCHING),
            false => MOST_TOUCHING,
        };
        Slope {
            over_screen: match is_seen {
                true => view.over_screen(up.map(|part| part / plane)),
                false => [0.0, 0.0, inverse.iter().sum::<f64>() / 3.0],
            },
            ends,
            enough: [1.0 - touching, 1.0 + touching].map(|part| part as f32),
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
    #[inline]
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

    #[inline]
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

    /// How much is seen of a flat square that lies on a large floor, in
    /// its plane but in a mesh of its own, and how much of it there is.
    fn on_a_floor(look: Look, behind: u16, view: u16) -> [usize; 2] {
        let turn = f64::from(view) * 0.7371;
        let down = 0.08 + f64::from(view % 17) * 0.03;
        let ((sy, cy), (sp, cp)) = (turn.sin_cos(), down.sin_cos());
        let rows = [
            [cy, 0.0, -sy],
            [-sp * sy, -cp, -sp * cy],
            [cp * sy, -sp, cp * cy],
        ];
        let (away, place) = (4.0 + f64::from(view % 11), [18.0, 0.0, 14.4]);
        let high = 1.5 + f64::from(view % 5);
        let camera = [place[0] - sy * away, high, place[2] - cy * away];
        let seen = |point: [f64; 3]| {
            let along =
                |row: [f64; 3]| (0..3).map(|n| row[n] * (point[n] - camera[n])).sum::<f64>();
            rows.map(|row| (along(row) * 65536.0) as i32)
        };
        let flat = |reach: f64, color| {
            let corners = [[-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];
            face(
                corners.map(|[x, z]| [x * reach, 0.0, z * reach]),
                color,
                None,
            )
        };
        let (floor, square) = (flat(20.0, RED), flat(1.5, GREEN));
        [true, false].map(|has_floor| {
            let mut scene = Scene::with(320, 240, look);
            let turn = rows.map(|row| row.map(|part| (part * 4096.0).round() as i16));
            if has_floor {
                scene.transform(turn, seen([0.0; 3]));
                scene.mesh(&floor, 0x7FFF, behind, false);
            }
            scene.transform(turn, seen(place));
            scene.mesh(&square, 0x7FFF, 0, false);
            let mut picture = Picture::new(320, 240);
            scene.draw(&[], &mut picture);
            picture
                .pixels()
                .iter()
                .filter(|pixel| **pixel >> 5 & 31 > 0)
                .count()
        })
    }

    #[test]
    fn rounded_turns_do_not_tear_what_lies_on_a_large_floor() {
        let mut shown = 0;
        for view in 0..200 {
            // A console shows all of it or nothing, as its middle is sorted.
            let [seen, all] = on_a_floor(Look::Console, 0, view);
            if seen == all && all > 0 {
                shown += 1;
                assert_eq!(on_a_floor(Look::Pc, 0, view), [all; 2], "{view}");
            }
            // With a floor that is a unit behind, a PC always shows it.
            let [seen, all] = on_a_floor(Look::Pc, 4, view);
            assert_eq!(seen, all, "{view}");
        }
        assert!(shown > 20, "{shown}");
    }
}
