//! Fitting a picture into a window.

/// A rectangle of window pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// Pixels from the left border.
    pub left: u32,
    /// Pixels from the top border.
    pub top: u32,
    /// At least 1.
    pub width: u32,
    /// At least 1.
    pub height: u32,
}

/// Where a picture goes in a window: in the middle, as large as fits. With
/// `whole` it is enlarged by whole factors only, so that all its pixels are
/// equal; a window smaller than the picture still shows all of it, shrunk.
pub fn place(window: (u32, u32), picture: (u32, u32), whole: bool) -> Place {
    let [space_w, space_h, w, h] =
        [window.0, window.1, picture.0, picture.1].map(|side| u64::from(side.max(1)));
    let factor = (space_w / w).min(space_h / h);
    let (width, height) = if whole && factor > 0 {
        (w * factor, h * factor)
    } else if space_w * h <= space_h * w {
        (space_w, (space_w * h / w).max(1))
    } else {
        ((space_h * w / h).max(1), space_h)
    };
    // Every side is at most one of the window's, which is a `u32`.
    Place {
        left: ((space_w - width) / 2) as u32,
        top: ((space_h - height) / 2) as u32,
        width: width as u32,
        height: height as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICTURE: (u32, u32) = (320, 224);

    fn placed(window: (u32, u32), whole: bool) -> [u32; 4] {
        let place = place(window, PICTURE, whole);
        [place.left, place.top, place.width, place.height]
    }

    #[test]
    fn whole_factors_leave_a_border() {
        assert_eq!(placed((960, 672), true), [0, 0, 960, 672]);
        assert_eq!(placed((1920, 1080), true), [320, 92, 1280, 896]);
    }

    #[test]
    fn otherwise_one_side_is_filled() {
        assert_eq!(placed((1920, 1080), false), [189, 0, 1542, 1080]);
        assert_eq!(placed((640, 2000), false), [0, 776, 640, 448]);
    }

    #[test]
    fn small_windows_show_everything() {
        assert_eq!(placed((160, 200), true), [0, 44, 160, 112]);
        for window in [(0, 0), (1, 1), (1, 5000), (u32::MAX, 1)] {
            for whole in [true, false] {
                let place = place(window, PICTURE, whole);
                assert!(place.width >= 1 && place.width <= window.0.max(1));
                assert!(place.height >= 1 && place.height <= window.1.max(1));
            }
        }
    }
}
