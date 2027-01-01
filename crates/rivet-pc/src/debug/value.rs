//! Values as the language writes them, and the trees a debugger shows.

use rivet_mir::debug::Kind;
use serde::{Deserialize, Serialize};

use super::image::Table;
use super::path::{Path, Subscript};
use super::view::{NO_ENTITY, Place, View, gathered, heads};

/// The most elements of an array that are listed. The others can be asked for
/// by their index.
pub(super) const MAX_ELEMENTS: u32 = 256;

/// A value of a stopped program, with what is inside it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variable {
    /// The name to show.
    pub name: String,
    /// The path that leads to it, which [`Path::parse`] accepts.
    pub path: String,
    /// The value as text; empty for a struct.
    pub value: String,
    /// The fields, elements or components. Arrays list at most 256 elements.
    pub children: Vec<Variable>,
    /// How many elements an array has.
    pub elements: Option<u32>,
}

/// 16.16 fixed point, to four places.
fn fix(raw: i32) -> String {
    let places = (u64::from(raw.unsigned_abs()) * 10_000 + 0x8000) >> 16;
    let sign = if raw < 0 && places != 0 { "-" } else { "" };
    let text = format!("{sign}{}.{:04}", places / 10_000, places % 10_000);
    let short = text.trim_end_matches('0');
    match short.ends_with('.') {
        true => format!("{short}0"),
        false => short.to_owned(),
    }
}

/// The text of a value of a kind.
pub(super) fn text(table: &Table, kind: Kind, raw: i32) -> String {
    let number = usize::try_from(raw).ok();
    match kind {
        Kind::Bool if raw == 0 => "false".into(),
        Kind::Bool if raw == 1 => "true".into(),
        Kind::Fix => fix(raw),
        Kind::Entity if raw == NO_ENTITY => "none".into(),
        Kind::Entity => format!("#{raw}"),
        Kind::Enum(id) => {
            let names = &table.info.enums[usize::from(id)];
            match number.and_then(|n| names.members.get(n)) {
                Some(member) => format!("{}::{member}", names.name),
                None => raw.to_string(),
            }
        }
        Kind::Script if raw == 0 => "none".into(),
        Kind::Script => {
            let script = number.and_then(|n| table.info.scripts.get(n.wrapping_sub(1)));
            script.cloned().unwrap_or_else(|| raw.to_string())
        }
        Kind::Asset(asset) => format!("{} {raw}", asset.name()),
        Kind::Bool | Kind::Int => raw.to_string(),
    }
}

impl View<'_> {
    /// The tree of `place`. Entities list their components if `open`, and the
    /// entities among their fields then do not.
    pub(super) fn variable(self, name: String, path: Path, place: &Place, open: bool) -> Variable {
        let mut variable = Variable {
            name,
            value: String::new(),
            children: Vec::new(),
            elements: None,
            path: String::new(),
        };
        match place {
            Place::Scalar { slot, kind } => {
                let raw = self.read(*slot);
                variable.value = text(self.table, *kind, raw);
                if let (Kind::Entity, true, Ok(entity)) = (kind, open, self.entity(raw)) {
                    variable.children = self.components(entity, &path);
                }
            }
            Place::Unused => variable.value = "unused".into(),
            Place::Array { base, len, kind } => {
                variable.value = format!("{len} elements");
                variable.elements = Some(*len);
                let elements = 0..(*len).min(MAX_ELEMENTS);
                variable.children = elements
                    .map(|i| {
                        let element = Place::Scalar {
                            slot: base + i,
                            kind: *kind,
                        };
                        let path = path.clone().index(Subscript::Number(i.into()));
                        self.variable(format!("[{i}]"), path, &element, open)
                    })
                    .collect();
            }
            Place::Group { prefix } => variable.children = self.fields(prefix, None, &path, open),
            Place::Element { prefix, index } => {
                variable.children = self.fields(prefix, Some(*index), &path, open);
            }
            Place::Component { entity, component } => {
                let info = self.component_info(*component);
                variable.value = info.name.clone();
                let names = heads(info.fields.iter().map(|field| field.name.as_str()));
                let fields = names.into_iter().filter_map(|name| {
                    let place = self.field_named(*entity, info, name)?;
                    let path = path.clone().field(name);
                    Some(self.variable(name.to_owned(), path, &place, false))
                });
                variable.children = fields.collect();
            }
            Place::Parts(parts) => {
                let names = heads(parts.iter().map(|(name, _)| name.as_str()));
                let parts = names.into_iter().filter_map(|name| {
                    let place = gathered(name, parts.iter().cloned())?;
                    let path = path.clone().field(name);
                    Some(self.variable(name.to_owned(), path, &place, false))
                });
                variable.children = parts.collect();
            }
            Place::Entity(entity) => {
                variable.value = format!("#{entity}");
                if open {
                    variable.children = self.components(*entity, &path);
                }
            }
        }
        variable.path = path.to_string();
        variable
    }

    fn fields(self, prefix: &str, index: Option<u32>, path: &Path, open: bool) -> Vec<Variable> {
        let members = self.members(prefix).into_iter();
        members
            .filter_map(|member| {
                let place = self.member(prefix, member, index).ok()?;
                let path = path.clone().field(member);
                Some(self.variable(member.to_owned(), path, &place, open))
            })
            .collect()
    }

    fn components(self, entity: u16, path: &Path) -> Vec<Variable> {
        let all = self.table.info.components.iter().enumerate();
        all.filter(|&(component, _)| self.has(entity, component))
            .map(|(component, info)| {
                let index = Subscript::Path(Path::Name(info.name.clone()));
                let place = Place::Component { entity, component };
                let path = path.clone().index(index);
                self.variable(info.name.clone(), path, &place, false)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::fix;

    #[test]
    fn fixed_point_is_shown_to_four_places() {
        let cases = [
            (0, "0.0"),
            (3 << 16, "3.0"),
            (98_304, "1.5"),
            (-16_384, "-0.25"),
            (-1, "0.0"),
            (6554, "0.1"),
            (i32::MIN, "-32768.0"),
            (i32::MAX, "32768.0"),
        ];
        for (raw, shown) in cases {
            assert_eq!(fix(raw), shown, "{raw}");
        }
    }
}
