//! Fitting the picture into a window of any size.

/// Draws an RGBA picture into a `0RGB` window buffer, enlarged by the largest
/// whole factor that fits and centred on black. A window smaller than the
/// picture shows its middle.
pub(super) fn blit(picture: &[u8], size: (u32, u32), window: (usize, usize), out: &mut Vec<u32>) {
    let (width, height) = (size.0 as usize, size.1 as usize);
    let (window_width, window_height) = window;
    out.clear();
    out.resize(window_width * window_height, 0);
    if width == 0 || height == 0 || picture.len() < width * height * 4 {
        return;
    }
    let factor = (window_width / width).min(window_height / height).max(1);
    let columns = Axis::new(width * factor, window_width);
    let rows = Axis::new(height * factor, window_height);
    for row in 0..rows.len {
        let source = (rows.from + row) / factor * width;
        let target = (rows.to + row) * window_width + columns.to;
        for (column, pixel) in out[target..target + columns.len].iter_mut().enumerate() {
            let at = (source + (columns.from + column) / factor) * 4;
            *pixel = u32::from_be_bytes([0, picture[at], picture[at + 1], picture[at + 2]]);
        }
    }
}

/// How a span of `content` pixels sits in one of `space` pixels.
struct Axis {
    /// First content pixel shown.
    from: usize,
    /// Window pixel it is shown at.
    to: usize,
    len: usize,
}

impl Axis {
    fn new(content: usize, space: usize) -> Axis {
        Axis {
            from: content.saturating_sub(space) / 2,
            to: space.saturating_sub(content) / 2,
            len: content.min(space),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICTURE: [u8; 8] = [255, 0, 0, 255, 0, 255, 0, 255];
    const RED: u32 = 0x00FF_0000;
    const GREEN: u32 = 0x0000_FF00;

    #[test]
    fn scales_by_whole_factors_and_centres() {
        let mut out = Vec::new();
        blit(&PICTURE, (2, 1), (5, 4), &mut out);
        assert_eq!(out[..5], [0; 5]);
        assert_eq!(out[5..10], [RED, RED, GREEN, GREEN, 0]);
        assert_eq!(out[10..15], [RED, RED, GREEN, GREEN, 0]);
        assert_eq!(out[15..], [0; 5]);
    }

    #[test]
    fn a_small_window_crops() {
        let mut out = Vec::new();
        blit(&PICTURE, (2, 1), (1, 1), &mut out);
        assert_eq!(out, [RED]);
        blit(&PICTURE, (2, 1), (0, 0), &mut out);
        assert!(out.is_empty());
    }
}
