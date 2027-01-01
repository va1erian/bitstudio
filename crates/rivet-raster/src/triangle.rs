//! Filling triangles as the PlayStation's drawing chip does.

use rivet_mir::space::{Mix, Texture};

use crate::Picture;
use crate::depth::{Depths, Slope as DepthSlope};
use crate::sheet::Cover;

/// A corner on the screen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Corner {
    pub x: i32,
    pub y: i32,
    pub color: [u8; 3],
    pub place: [u8; 2],
}

/// How a face is coloured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Style {
    /// In one colour.
    Flat,
    /// In the mixed colours of its corners.
    Shaded,
    /// The same, but white where its texture has no hole.
    White,
}

/// What the pixels of a triangle become.
#[derive(Clone, Copy)]
pub(crate) struct Paint<'a> {
    pub style: Style,
    pub mix: Option<Mix>,
    pub cover: Option<Cover<'a>>,
}

impl From<Style> for Paint<'_> {
    /// Without a texture, and covering what is behind it.
    fn from(style: Style) -> Self {
        Paint {
            style,
            mix: None,
            cover: None,
        }
    }
}

/// Where a triangle is among what is drawn already, on a machine whose pixels have a depth.
pub(crate) struct Deep<'a> {
    pub depths: &'a mut Depths,
    pub slope: DepthSlope,
    /// Whether it hides what is behind it that is drawn later.
    pub covers: bool,
}

/// What is wider or higher is not drawn at all (psx-spx `graphicsprocessingunitgpu.md`,
/// "Size Restriction").
const MOST: (i32, i32) = (1023, 511);

/// The bits after the point in what changes from pixel to pixel, and half of one
/// (`docs/ps1-hardware.md`, "Which texel is taken").
const SHIFT: u32 = 12;
const HALF: i32 = 1 << (SHIFT - 1);

/// What is added to a colour of 8 bits before it loses 3 of them, by the row and the
/// column of the pixel (the same, "24bit RGB to 15bit RGB Dithering").
const DITHER: [[i32; 4]; 4] = [
    [-4, 0, -3, 1],
    [2, -2, 3, -1],
    [-3, 1, -4, 0],
    [3, -1, 2, -2],
];

/// Something that every corner has a value of.
#[derive(Clone, Copy)]
struct Slope {
    /// The value in the middle of the pixel at the upper left corner of the screen.
    start: i32,
    right: i32,
    down: i32,
}

impl Slope {
    fn at(self, x: i32, y: i32) -> i32 {
        let right = self.right.wrapping_mul(x);
        let down = self.down.wrapping_mul(y);
        self.start.wrapping_add(right).wrapping_add(down) >> SHIFT
    }
}

/// Draws a triangle, whichever way it looks. Its right and lower edges are left out.
pub(crate) fn draw(
    picture: &mut Picture,
    corners: [Corner; 3],
    paint: Paint<'_>,
    mut deep: Option<Deep<'_>>,
) {
    let Paint { style, mix, cover } = paint;
    let [a, b, c] = corners;
    let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
    if area == 0 || is_too_large(&corners) {
        return;
    }
    let slope = |value: &dyn Fn(&Corner) -> u8| slope(&corners, area, value);
    let colors = [0, 1, 2].map(|part| slope(&|corner| corner.color[part]));
    let places = [0, 1].map(|axis| slope(&|corner| corner.place[axis]));
    let color = |x, y, behind| {
        let color = colors.map(|slope| slope.at(x, y).clamp(0, 255));
        let Some(Cover { texture, sheet }) = cover else {
            let own = match style {
                Style::Flat => pack(color),
                Style::Shaded | Style::White => dithered(color, x, y),
            };
            return Some(mixed(mix, behind, own));
        };
        let place = match sheet {
            Some(sheet) => sheet.at(x, y),
            None => places.map(|slope| slope.at(x, y)),
        };
        let texel = texel(texture, place)?;
        let tinted = |texel: u16| {
            let parts = parts(texel);
            dithered([0, 1, 2].map(|n| (parts[n] * color[n]) >> 4), x, y)
        };
        let own = match style {
            Style::Flat | Style::Shaded => tinted(texel),
            Style::White => tinted(WHITE),
        };
        Some(mixed(mix, behind, own))
    };
    fill(picture, corners, |x, y, behind| {
        let Some(deep) = &mut deep else {
            return color(x, y, behind);
        };
        let near = deep.depths.sees(&deep.slope, x, y)?;
        // A hole in a texture hides nothing.
        let own = color(x, y, behind)?;
        if deep.covers {
            deep.depths.cover(x, y, near);
        }
        Some(own)
    });
}

fn is_too_large(corners: &[Corner; 3]) -> bool {
    let extent = |value: fn(&Corner) -> i32| {
        let values = corners.map(|corner| value(&corner));
        values.iter().max().unwrap_or(&0) - values.iter().min().unwrap_or(&0)
    };
    extent(|corner| corner.x) > MOST.0 || extent(|corner| corner.y) > MOST.1
}

/// The corner that the chip counts from: the leftmost, and mostly the last of those that
/// are. It matters, since what is added up from there is rounded down (`psoxide`
/// `gpu/raster.rs`, `tri_raster_setup`).
fn leftmost([a, b, c]: &[Corner; 3]) -> &Corner {
    match (b.x <= a.x, c.x <= b.x, c.x < a.x) {
        (true, false, _) => b,
        (true, true, _) | (false, _, true) => c,
        (false, _, false) => a,
    }
}

/// How a value changes over the triangle.
fn slope(corners: &[Corner; 3], area: i32, value: &dyn Fn(&Corner) -> u8) -> Slope {
    let [a, b, c] = corners;
    let [first, second, third] = [a, b, c].map(|corner| i32::from(value(corner)) << SHIFT);
    let (to_b, to_c) = (i64::from(second - first), i64::from(third - first));
    let part = |b: i32, c: i32| (to_b * i64::from(c) - to_c * i64::from(b)) / i64::from(area);
    let right = part(b.y - a.y, c.y - a.y) as i32;
    let down = -part(b.x - a.x, c.x - a.x) as i32;
    let left = leftmost(corners);
    let there = (i32::from(value(left)) << SHIFT) + HALF;
    let start = there
        .wrapping_sub(right.wrapping_mul(left.x))
        .wrapping_sub(down.wrapping_mul(left.y));
    Slope { start, right, down }
}

/// Gives every pixel of the triangle that is on the picture its colour, if it has one.
/// That depends on where it is and what is there.
fn fill(
    picture: &mut Picture,
    mut corners: [Corner; 3],
    mut color: impl FnMut(i32, i32, u16) -> Option<u16>,
) {
    corners.sort_by_key(|corner| corner.y);
    let [top, middle, bottom] = corners;
    for y in top.y.max(0)..bottom.y.min(picture.height as i32) {
        let short = if y < middle.y {
            crossing(top, middle, y)
        } else {
            crossing(middle, bottom, y)
        };
        let long = crossing(top, bottom, y);
        let end = short.max(long).min(picture.width as i32);
        for x in short.min(long).max(0)..end {
            let pixel = &mut picture.pixels[y as usize * picture.width + x as usize];
            *pixel = color(x, y, *pixel).unwrap_or(*pixel);
        }
    }
}

/// The first pixel of a row that is not left of a side, which is not level.
fn crossing(from: Corner, to: Corner, y: i32) -> i32 {
    let (across, along) = ((to.x - from.x) * (y - from.y), to.y - from.y);
    from.x - (-across).div_euclid(along)
}

/// A pixel of a texture, without those that are not drawn.
fn texel(texture: &Texture, place: [i32; 2]) -> Option<u16> {
    let width = usize::from(texture.width);
    let within = |at: i32, size: u16| at.clamp(0, i32::from(size) - 1) as usize;
    let (x, y) = (
        within(place[0], texture.width),
        within(place[1], texture.height),
    );
    let color = texture.palette[usize::from(texture.pixels[y * width + x])];
    (color != 0).then_some(color)
}

const WHITE: u16 = 0x7FFF;

/// Red, green and blue, 31 for the most of each.
pub(crate) fn parts(color: u16) -> [i32; 3] {
    [0, 5, 10].map(|shift| i32::from(color >> shift & 31))
}

/// A colour in front of another (psx-spx `graphicsprocessingunitgpu.md`, "Semi Transparency
/// Modes", `B/2+F/2` and `B+F`).
pub(crate) fn mixed(mix: Option<Mix>, behind: u16, front: u16) -> u16 {
    let (a, b) = (parts(behind), parts(front));
    let [red, green, blue] = match mix {
        None => return front,
        Some(Mix::Half) => [0, 1, 2].map(|n| (a[n] + b[n]) >> 1),
        Some(Mix::Add) => [0, 1, 2].map(|n| (a[n] + b[n]).min(31)),
    };
    (red | green << 5 | blue << 10) as u16
}

fn dithered(color: [i32; 3], x: i32, y: i32) -> u16 {
    let more = DITHER[(y & 3) as usize][(x & 3) as usize];
    pack(color.map(|part| (part + more).clamp(0, 255)))
}

/// 15 bits of a colour of 24.
pub(crate) fn pack([r, g, b]: [i32; 3]) -> u16 {
    ((r >> 3) | (g >> 3) << 5 | (b >> 3) << 10) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corner(x: i32, y: i32, color: [u8; 3], place: [u8; 2]) -> Corner {
        Corner { x, y, color, place }
    }

    fn plain(points: [(i32, i32); 3]) -> [Corner; 3] {
        points.map(|(x, y)| corner(x, y, [255; 3], [0; 2]))
    }

    fn count(points: [(i32, i32); 3]) -> usize {
        let mut picture = Picture::new(64, 64);
        draw(&mut picture, plain(points), Style::Flat.into(), None);
        picture.pixels().iter().filter(|pixel| **pixel != 0).count()
    }

    #[test]
    fn two_triangles_share_no_pixel_and_leave_none_out() {
        let mut picture = Picture::new(64, 64);
        let corners = [(3, 5), (40, 2), (9, 50), (55, 60)];
        let mut seen = vec![0; 64 * 64];
        for part in [[0, 1, 2], [1, 2, 3]] {
            picture.clear(0);
            let corners = plain(part.map(|n| corners[n]));
            draw(&mut picture, corners, Style::Flat.into(), None);
            for (count, pixel) in seen.iter_mut().zip(picture.pixels()) {
                *count += i32::from(*pixel != 0);
            }
        }
        assert_eq!(seen.iter().max(), Some(&1));
        for row in seen.chunks(64) {
            let inside: Vec<_> = (0..64).filter(|x| row[*x] == 1).collect();
            if let (Some(first), Some(last)) = (inside.first(), inside.last()) {
                assert_eq!(last - first + 1, inside.len(), "no gap");
            }
        }
    }

    #[test]
    fn the_right_and_lower_edges_are_left_out() {
        let mut picture = Picture::new(16, 16);
        for corners in [[(2, 2), (10, 2), (2, 10)], [(10, 2), (2, 10), (10, 10)]] {
            draw(&mut picture, plain(corners), Style::Flat.into(), None);
        }
        let lit = |x: usize, y: usize| picture.pixels()[y * 16 + x] != 0;
        for (x, y, wanted) in [(2, 2, true), (9, 9, true), (10, 5, false), (5, 10, false)] {
            assert_eq!(lit(x, y), wanted, "{x}, {y}");
        }
        let count = picture.pixels().iter().filter(|pixel| **pixel != 0).count();
        assert_eq!(count, 64);
    }

    #[test]
    fn what_is_too_large_or_has_no_area_is_not_drawn() {
        assert_eq!(count([(0, 0), (9, 9), (18, 18)]), 0);
        assert!(count([(0, 0), (1023, 0), (0, 511)]) > 0);
        assert_eq!(count([(0, 0), (1024, 0), (0, 511)]), 0);
        assert_eq!(count([(0, 0), (1023, 0), (0, 512)]), 0);
        // All of it, whichever way it looks.
        assert_eq!(count([(-64, -64), (200, -64), (-64, 200)]), 64 * 64);
        assert_eq!(count([(-64, -64), (-64, 200), (200, -64)]), 64 * 64);
    }

    #[test]
    fn every_pixel_of_a_texture_is_seen_once_at_its_size() {
        let texture = Texture {
            width: 16,
            height: 16,
            palette: (0..256).map(|n| n + 1).collect(),
            pixels: (0..=255).collect(),
        };
        let mut picture = Picture::new(16, 16);
        let at = |x, y| corner(x, y, [128; 3], [x, y].map(|n| n.min(15) as u8));
        // Without dithering, so without a colour: what is looked at is the texel.
        let found = std::cell::RefCell::new(Vec::new());
        for corners in [
            [at(0, 0), at(16, 0), at(0, 16)],
            [at(16, 0), at(0, 16), at(16, 16)],
        ] {
            let area = (corners[1].x - corners[0].x) * (corners[2].y - corners[0].y)
                - (corners[2].x - corners[0].x) * (corners[1].y - corners[0].y);
            let places = [0, 1].map(|axis| slope(&corners, area, &|c: &Corner| c.place[axis]));
            fill(&mut picture, corners, |x, y, _| {
                let color = texel(&texture, places.map(|slope| slope.at(x, y)));
                found.borrow_mut().push((x, y, color));
                color
            });
        }
        assert_eq!(found.borrow().len(), 256);
        let beside = |(x, y, color): &&(i32, i32, Option<u16>)| {
            let color = i32::from(color.expect("no hole")) - 1;
            (color % 16 - x).abs() > 1 || (color / 16 - y).abs() > 1
        };
        assert_eq!(found.borrow().iter().find(beside), None);
    }

    #[test]
    fn of_corners_as_far_left_one_is_counted_from() {
        let from = |xs: [i32; 3]| {
            let corners = xs.map(|x| corner(x, 0, [0; 3], [0; 2]));
            let left: *const Corner = leftmost(&corners);
            corners.iter().position(|corner| std::ptr::eq(corner, left))
        };
        let found = [[1, 2, 3], [2, 1, 3], [3, 2, 1], [1, 1, 2], [2, 1, 1]].map(from);
        assert_eq!(found, [0, 1, 2, 1, 2].map(Some));
        assert_eq!(from([1, 2, 1]), Some(0));
    }

    fn even(texture: &Texture) -> Option<Cover<'_>> {
        let sheet = None;
        Some(Cover { texture, sheet })
    }

    #[test]
    fn the_first_colour_of_a_texture_is_a_hole() {
        let texture = Texture {
            width: 1,
            height: 1,
            palette: vec![0; 16],
            pixels: vec![0],
        };
        let mut picture = Picture::new(4, 4);
        picture.pixels.fill(9);
        let corners = plain([(0, 0), (4, 0), (0, 4)]);
        for (style, mix) in [
            (Style::Shaded, None),
            (Style::Shaded, Some(Mix::Half)),
            (Style::White, Some(Mix::Add)),
        ] {
            let cover = even(&texture);
            draw(&mut picture, corners, Paint { style, mix, cover }, None);
            assert!(picture.pixels().iter().all(|pixel| *pixel == 9));
        }
    }

    #[test]
    fn light_is_added_whatever_the_texture_looks_like() {
        let texture = Texture {
            width: 1,
            height: 1,
            palette: vec![1; 16],
            pixels: vec![3],
        };
        let mut picture = Picture::new(4, 4);
        picture.clear(0x0010);
        let corners = [(0, 0), (8, 0), (0, 8)];
        let corners = corners.map(|(x, y)| corner(x, y, [128, 64, 0], [0; 2]));
        draw(
            &mut picture,
            corners,
            Paint {
                style: Style::White,
                mix: Some(Mix::Add),
                cover: even(&texture),
            },
            None,
        );
        // As red as it can be, and half as green. Dithering takes one off some.
        let found = picture.pixels().iter();
        assert!(found.clone().all(|pixel| matches!(pixel, 0x01FF | 0x01DF)));
        assert!(found.clone().any(|pixel| *pixel == 0x01FF));
    }

    #[test]
    fn colours_are_mixed_with_what_is_behind_them() {
        let (behind, front) = (0x7C1F, 0x03E1);
        assert_eq!(mixed(None, behind, front), front);
        // Of 31 and 1 half is 16, and of 31 and 0 it is 15. None is more than 31.
        assert_eq!(
            mixed(Some(Mix::Half), behind, front),
            15 << 10 | 15 << 5 | 16
        );
        assert_eq!(mixed(Some(Mix::Add), behind, front), 0x7FFF);
    }

    #[test]
    fn colours_are_mixed_between_corners() {
        let mut picture = Picture::new(32, 32);
        let corners = [
            corner(0, 0, [0; 3], [0; 2]),
            corner(32, 0, [248, 0, 0], [0; 2]),
            corner(0, 32, [0, 0, 248], [0; 2]),
        ];
        draw(&mut picture, corners, Style::Shaded.into(), None);
        let pixel = |x: usize, y: usize| picture.pixels()[y * 32 + x];
        let (red, blue) = (pixel(28, 1) & 31, pixel(1, 28) >> 10);
        assert!(red > 24 && blue > 24, "{red} {blue}");
        assert!(pixel(16, 0) & 31 < red);
    }
}
