//! Pictures enlarged by copying rows, for where xui paints without a graphics card.

use xui::image::Image;

/// `picture` with `width` by `height` pixels, each that of the nearest one. xui draws a
/// picture that has the size of its place row by row, and looks up every pixel of any other,
/// which took 80 ms on a 4K display.
pub fn enlarged(picture: &Image, width: u32, height: u32) -> Option<Image> {
    let (from_width, from_height) = picture.size();
    let nearest = |at: u32, size: u32, from: u32| {
        let middle = (u64::from(at) * 2 + 1) * u64::from(from);
        (middle / (u64::from(size) * 2)) as usize
    };
    let columns: Vec<usize> = (0..width).map(|x| nearest(x, width, from_width)).collect();
    let row_bytes = width as usize * 4;
    let mut pixels: Vec<u8> = Vec::with_capacity(row_bytes * height as usize);
    let rows = picture.pixels().as_chunks::<4>().0;
    let mut last = None;
    for y in 0..height {
        let from = nearest(y, height, from_height);
        if last.replace(from) == Some(from) {
            pixels.extend_from_within(pixels.len() - row_bytes..);
        } else {
            let row = &rows[from * from_width as usize..][..from_width as usize];
            pixels.extend(columns.iter().flat_map(|&x| row[x]));
        }
    }
    Image::from_rgba(width, height, pixels).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(width: u32, height: u32) -> Image {
        let pixels = (0..width * height).flat_map(|i| [i as u8, 0, 0, 255]);
        Image::from_rgba(width, height, pixels.collect()).unwrap()
    }

    fn reds(image: &Image) -> Vec<u8> {
        image.pixels().iter().step_by(4).copied().collect()
    }

    #[test]
    fn each_pixel_becomes_a_block() {
        let large = enlarged(&picture(2, 2), 4, 6).unwrap();
        assert_eq!(large.size(), (4, 6));
        let (above, below) = ([0, 0, 1, 1], [2, 2, 3, 3]);
        assert_eq!(
            reds(&large),
            [above, above, above, below, below, below].concat()
        );
    }

    #[test]
    fn a_small_place_leaves_pixels_out() {
        let small = enlarged(&picture(4, 4), 2, 1).unwrap();
        assert_eq!(reds(&small), [9, 11]);
    }

    #[test]
    fn no_place_is_no_picture_or_an_empty_one() {
        let none = enlarged(&picture(2, 2), 0, 0);
        assert!(none.is_none_or(|image| image.pixels().is_empty()));
    }
}
