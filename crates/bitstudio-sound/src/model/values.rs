//! Settings and where their numbers come from.

use rivet_compiler::settings::Field;
use rivet_compiler::{Literal, Sounds};
use rivet_syntax::ast::{Expr, ExprKind, Group, Setting, Unary};
use serde::{Deserialize, Serialize};

/// Where the value of a setting comes from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origin {
    /// The text does not say: it is what the language, the song or the
    /// instrument has.
    #[default]
    Default,
    /// The text has the value itself.
    Written,
    /// The text has this expression, such as `LOUD + 1`.
    Computed(String),
}

/// A setting that is a number.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Value {
    /// What it comes to.
    pub number: i16,
    /// Where that is from.
    pub origin: Origin,
}

impl Value {
    /// The number of a setting that is not written.
    pub fn default(number: i16) -> Value {
        Value {
            number,
            origin: Origin::Default,
        }
    }
}

/// A setting that is on or off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Switch {
    /// Whether it is on.
    pub on: bool,
    /// Where that is from.
    pub origin: Origin,
}

/// The setting that counts: the last one of its name.
pub(super) fn find<'a>(group: &'a Group, key: &str) -> Option<&'a Setting> {
    group.settings.iter().rev().find(|s| s.key.text == key)
}

/// The settings of the sources and their texts.
#[derive(Clone, Copy)]
pub(super) struct Values<'a> {
    pub texts: &'a [rivet_compiler::Source],
    pub sounds: &'a Sounds,
}

impl Values<'_> {
    fn origin(&self, value: &Expr) -> Origin {
        let plain = |kind: &ExprKind| matches!(kind, ExprKind::Int(_) | ExprKind::Bool(_));
        let written = match &value.kind {
            ExprKind::Unary(Unary::Neg, inner) => plain(&inner.kind),
            kind => plain(kind),
        };
        if written {
            return Origin::Written;
        }
        let text = &self.texts[usize::from(value.span.file)].text;
        Origin::Computed(text[value.span.start as usize..value.span.end as usize].to_owned())
    }

    /// The setting `field` of `group`, or `otherwise` if it is not there.
    pub fn or(&self, group: &Group, field: &Field, otherwise: i16) -> Value {
        let Some(setting) = find(group, field.name) else {
            return Value::default(otherwise);
        };
        let number = match self.sounds.literals.get(&setting.value.span) {
            Some(Literal::Number(number)) => *number,
            // It has a mistake, which is reported.
            _ => otherwise,
        };
        Value {
            number,
            origin: self.origin(&setting.value),
        }
    }

    /// The settings `fields` of `group`.
    pub fn all<const N: usize>(&self, group: &Group, fields: &[Field; N]) -> [Value; N] {
        std::array::from_fn(|at| self.or(group, &fields[at], fields[at].default))
    }

    pub fn switch(&self, group: &Group, key: &str) -> Switch {
        let Some(setting) = find(group, key) else {
            return Switch::default();
        };
        let literal = self.sounds.literals.get(&setting.value.span);
        Switch {
            on: literal == Some(&Literal::Bool(true)),
            origin: self.origin(&setting.value),
        }
    }
}

/// The string that a setting is, if it is one.
pub(super) fn string(group: &Group, key: &str) -> Option<String> {
    match &find(group, key)?.value.kind {
        ExprKind::Str(text) => Some(text.clone()),
        _ => None,
    }
}
