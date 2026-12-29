//! The numbers of the fields of a level, and the angles in them.

use super::view::LevelMsg;
use crate::widgets;

/// A field for a number.
pub(super) type Number<M> = widgets::Number<M, LevelMsg>;

/// The degrees of a full turn, and the steps that a file has for it.
const DEGREES: f64 = 360.0;
const FULL: f64 = 65536.0;

/// An angle of a file in degrees, with as few digits as tell it from the others.
pub(super) fn degrees(angle: u16) -> f64 {
    (f64::from(angle) * DEGREES / FULL * 1000.0).round() / 1000.0
}

/// The nearest angle of a file.
pub(super) fn angle(degrees: f64) -> u16 {
    ((degrees * FULL / DEGREES).round() as i64).rem_euclid(FULL as i64) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_are_shown_in_degrees_and_stay_what_they_are() {
        assert_eq!(degrees(0x2000), 45.0);
        assert_eq!(angle(-90.0), 0xC000);
        assert_eq!(angle(360.0), 0);
        for one in [0, 1200, 0x1555, 65535] {
            assert_eq!(angle(degrees(one)), one);
        }
    }
}
