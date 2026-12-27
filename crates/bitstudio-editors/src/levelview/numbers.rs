//! Fields of numbers, and what is typed into them.

use std::cell::Cell;
use std::rc::Rc;

use xui_core::arrange::{Align, Build, Handle, Layout, LayoutExt, label, number_field, row};
use xui_core::backend::WidgetId;
use xui_core::widget::NumberField;

use super::layout::Lift;
use super::view::LevelMsg;

/// The degrees of a full turn, and the steps that a file has for it.
const DEGREES: f64 = 360.0;
const FULL: f64 = 65536.0;

/// A field for a number. The message says that it has another one now, and the number is read
/// when that is acted on.
pub(super) struct Number<M: 'static> {
    field: Handle<NumberField<M>>,
    msg: LevelMsg,
    /// What it was last given to show, as far as it can.
    shown: Cell<Option<f64>>,
}

impl<M: 'static> Number<M> {
    pub(super) fn new(msg: LevelMsg) -> Number<M> {
        Number {
            field: Handle::new(),
            msg,
            shown: Cell::new(None),
        }
    }

    /// Its layout, for numbers from `low` to `high`.
    pub(super) fn layout(
        &self,
        lift: &Lift<M>,
        [low, high]: [f64; 2],
        step: f64,
    ) -> Build<NumberField<M>, M> {
        let (lift, msg) = (Rc::clone(lift), self.msg);
        number_field(low, high, step)
            .on_change(move |_| lift(msg))
            .bind(&self.field)
    }

    /// What is in it, in thousandths.
    pub(super) fn parts(&self) -> Option<i32> {
        Some((self.value()? * 1000.0).round() as i32)
    }

    /// What is in it.
    pub(super) fn value(&self) -> Option<f64> {
        Some(self.field.try_get()?.value())
    }

    /// Shows a number of thousandths.
    pub(super) fn show_parts(&self, parts: i32) {
        self.show(f64::from(parts) / 1000.0);
    }

    pub(super) fn show(&self, value: f64) {
        if let Some(field) = self.field.try_get() {
            field.set_value(value);
            self.shown.set(Some(field.value()));
        }
    }

    /// Whether somebody wrote another number into it.
    pub(super) fn is_new(&self) -> bool {
        self.value() != self.shown.get()
    }

    pub(super) fn id(&self) -> Option<WidgetId> {
        Some(self.field.try_get()?.id())
    }

    /// The message it sends.
    pub(super) fn msg(&self) -> LevelMsg {
        self.msg
    }
}

/// The field with this place among those of `numbers` that send `msg`.
pub(super) fn find<'a, M: 'static>(
    numbers: impl Iterator<Item = &'a Number<M>>,
    msg: LevelMsg,
    number: usize,
) -> Option<WidgetId> {
    numbers.filter(|field| field.msg == msg).nth(number)?.id()
}

/// Three fields beside each other, with their names.
pub(super) fn three<M: 'static>(
    numbers: &[Number<M>; 3],
    names: [&str; 3],
    lift: &Lift<M>,
    range: [f64; 2],
    step: f64,
) -> Layout<M> {
    let mut all = row().gap(4).align(Align::Center);
    for (number, name) in numbers.iter().zip(names) {
        all = all
            .child(label(name))
            .child(number.layout(lift, range, step).fill(1));
    }
    all
}

/// An angle of a file in degrees, with as few digits as tell it from the others.
pub(super) fn degrees(angle: u16) -> f64 {
    (f64::from(angle) * DEGREES / FULL * 1000.0).round() / 1000.0
}

/// The nearest angle of a file.
pub(super) fn angle(degrees: f64) -> u16 {
    ((degrees * FULL / DEGREES).round() as i64).rem_euclid(FULL as i64) as u16
}

/// A colour as files have it.
pub(super) fn hex([red, green, blue]: [u8; 3]) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

/// The colour that was typed, with or without a `#`.
pub(super) fn color(text: &str) -> Option<[u8; 3]> {
    let digits = text.trim();
    let digits = digits.strip_prefix('#').unwrap_or(digits);
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let part = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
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

    #[test]
    fn colours_are_read_as_they_are_written() {
        assert_eq!(color(&hex([1, 0xAB, 255])), Some([1, 0xAB, 255]));
        assert_eq!(color(" FFcc00 "), Some([255, 0xCC, 0]));
        for wrong in ["", "#ffcc0", "#ffcc0g", "red", "#€000", "+1+1+1"] {
            assert_eq!(color(wrong), None, "{wrong}");
        }
    }
}
