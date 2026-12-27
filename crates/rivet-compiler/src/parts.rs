//! A `vec` is three numbers from here on. The machines never see it: wherever the
//! compiler has a number, a variable or a table for a value, it has three for a `vec`.

use crate::types::Type;

/// What there is one of for most values and three of for a `vec`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parts<T> {
    One(T),
    /// For `x`, `y` and `z`.
    Three([T; 3]),
}

/// The names of the three.
pub const AXES: [&str; 3] = ["x", "y", "z"];

impl<T> Parts<T> {
    /// As many as a value of type `ty` has.
    pub fn of(ty: Type, mut make: impl FnMut() -> T) -> Parts<T> {
        match ty {
            Type::Vec => Parts::Three([(); 3].map(|()| make())),
            _ => Parts::One(make()),
        }
    }

    pub fn map<U>(self, mut change: impl FnMut(T) -> U) -> Parts<U> {
        match self {
            Parts::One(part) => Parts::One(change(part)),
            Parts::Three(parts) => Parts::Three(parts.map(change)),
        }
    }

    pub fn as_ref(&self) -> Parts<&T> {
        match self {
            Parts::One(part) => Parts::One(part),
            Parts::Three(parts) => Parts::Three(parts.each_ref()),
        }
    }

    /// The parts of two values of one type, side by side.
    pub fn zip<U>(self, other: Parts<U>) -> Parts<(T, U)> {
        match (self, other) {
            (Parts::One(a), Parts::One(b)) => Parts::One((a, b)),
            (Parts::Three([a, b, c]), Parts::Three([x, y, z])) => {
                Parts::Three([(a, x), (b, y), (c, z)])
            }
            _ => unreachable!("both are of one type, which was checked"),
        }
    }

    /// The only one, of a value whose type is known not to be `vec`.
    pub fn one(self) -> T {
        match self {
            Parts::One(part) => part,
            Parts::Three(_) => unreachable!("a `vec` where a number was asked for"),
        }
    }
}

impl Parts<String> {
    /// The names of what holds the parts of `name`: itself, or `name.x` and so on.
    pub fn named(ty: Type, name: &str) -> Parts<String> {
        match ty {
            Type::Vec => Parts::Three(AXES.map(|axis| format!("{name}.{axis}"))),
            _ => Parts::One(name.into()),
        }
    }
}

impl<T> IntoIterator for Parts<T> {
    type Item = T;
    type IntoIter = std::iter::Flatten<std::array::IntoIter<Option<T>, 3>>;

    fn into_iter(self) -> Self::IntoIter {
        let parts = match self {
            Parts::One(part) => [Some(part), None, None],
            Parts::Three(parts) => parts.map(Some),
        };
        parts.into_iter().flatten()
    }
}
