//! Fields of numbers and colours, and what is typed into them.

use std::cell::Cell;
use std::rc::Rc;

use xui_core::arrange::{Align, Build, Handle, Layout, LayoutExt, label, number_field, row};
use xui_core::backend::WidgetId;
use xui_core::widget::NumberField;

/// Makes a message of the host of an editor's own.
pub(crate) type Lift<M, T> = Rc<dyn Fn(T) -> M>;

/// A field for a number. The message says that it has another one now, and the number is read
/// when that is acted on.
pub(crate) struct Number<M: 'static, T> {
    field: Handle<NumberField<M>>,
    msg: T,
    /// What it was last given to show, as far as it can.
    shown: Cell<Option<f64>>,
}

impl<M: 'static, T: Copy + 'static> Number<M, T> {
    pub(crate) fn new(msg: T) -> Number<M, T> {
        Number {
            field: Handle::new(),
            msg,
            shown: Cell::new(None),
        }
    }

    /// Its layout, for numbers from `low` to `high`.
    pub(crate) fn layout(
        &self,
        lift: &Lift<M, T>,
        [low, high]: [f64; 2],
        step: f64,
    ) -> Build<NumberField<M>, M> {
        let (lift, msg) = (Rc::clone(lift), self.msg);
        number_field(low, high, step)
            .on_change(move |_| lift(msg))
            .bind(&self.field)
    }

    /// What is in it, in thousandths.
    pub(crate) fn parts(&self) -> Option<i32> {
        Some((self.value()? * 1000.0).round() as i32)
    }

    /// What is in it.
    pub(crate) fn value(&self) -> Option<f64> {
        Some(self.field.try_get()?.value())
    }

    /// Shows a number of thousandths.
    pub(crate) fn show_parts(&self, parts: i32) {
        self.show(f64::from(parts) / 1000.0);
    }

    pub(crate) fn show(&self, value: f64) {
        if let Some(field) = self.field.try_get() {
            field.set_value(value);
            self.shown.set(Some(field.value()));
        }
    }

    /// Whether somebody wrote another number into it.
    pub(crate) fn is_new(&self) -> bool {
        self.value() != self.shown.get()
    }

    pub(crate) fn id(&self) -> Option<WidgetId> {
        Some(self.field.try_get()?.id())
    }

    /// The message it sends.
    pub(crate) fn msg(&self) -> T {
        self.msg
    }
}

/// The field with this place among those of `numbers` that send `msg`.
pub(crate) fn find<'a, M: 'static, T: Copy + PartialEq + 'static>(
    numbers: impl Iterator<Item = &'a Number<M, T>>,
    msg: T,
    number: usize,
) -> Option<WidgetId> {
    numbers.filter(|field| field.msg == msg).nth(number)?.id()
}

/// Three fields beside each other, with their names.
pub(crate) fn three<M: 'static, T: Copy + 'static>(
    numbers: &[Number<M, T>; 3],
    names: [&str; 3],
    lift: &Lift<M, T>,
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

/// A colour as files have it.
pub(crate) fn hex([red, green, blue]: [u8; 3]) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

/// The colour that was typed, with or without a `#`.
pub(crate) fn color(text: &str) -> Option<[u8; 3]> {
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
    fn colours_are_read_as_they_are_written() {
        assert_eq!(color(&hex([1, 0xAB, 255])), Some([1, 0xAB, 255]));
        assert_eq!(color(" FFcc00 "), Some([255, 0xCC, 0]));
        for wrong in ["", "#ffcc0", "#ffcc0g", "red", "#€000", "+1+1+1"] {
            assert_eq!(color(wrong), None, "{wrong}");
        }
    }
}
