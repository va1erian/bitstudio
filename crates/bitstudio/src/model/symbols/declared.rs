//! Where the names of sources are declared.

use rivet_compiler::is_sound_file;
use rivet_syntax::ast::{ExprKind, Item, Name, SoundItem, Variable};
use rivet_syntax::{LineIndex, Span};
use std::collections::HashMap;

/// A place in a source, counted from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The source's name.
    pub file: String,
    /// The line.
    pub line: usize,
    /// The column, in characters.
    pub column: usize,
}

/// Finds places in one source.
pub(super) struct Places<'a> {
    file: &'a str,
    text: &'a str,
    lines: LineIndex,
}

impl<'a> Places<'a> {
    pub(super) fn new(file: &'a str, text: &'a str) -> Places<'a> {
        Places {
            file,
            text,
            lines: LineIndex::new(text),
        }
    }

    pub(super) fn of(&self, span: Span) -> Place {
        let (line, column) = self.lines.position(self.text, span.start);
        Place {
            file: self.file.to_owned(),
            line: line + 1,
            column: column + 1,
        }
    }
}

struct Declaration {
    place: Place,
    /// The fields of a struct or the names of an enum.
    members: Vec<(String, Place)>,
    /// The type or the struct of a variable, if it is written.
    of: Option<String>,
}

/// The declarations of several sources.
#[derive(Default)]
pub(super) struct Declarations {
    names: HashMap<String, Declaration>,
    /// Instruments have names of their own.
    instruments: HashMap<String, Place>,
}

impl Declarations {
    /// Reads sources, given by name and text. What does not parse is left out.
    pub(super) fn read<'a>(sources: impl IntoIterator<Item = (&'a str, &'a str)>) -> Declarations {
        let mut found = Declarations::default();
        for (name, text) in sources {
            let places = Places::new(name, text);
            if is_sound_file(name) {
                found.sounds(text, &places);
            } else {
                for item in &rivet_syntax::parse(0, text).0.items {
                    found.item(item, &places);
                }
            }
        }
        found
    }

    pub(super) fn place(&self, name: &str) -> Option<&Place> {
        Some(&self.names.get(name)?.place)
    }

    pub(super) fn instrument(&self, name: &str) -> Option<&Place> {
        self.instruments.get(name)
    }

    /// The type or the struct of the variable `name`.
    pub(super) fn type_of(&self, name: &str) -> Option<&str> {
        self.names.get(name)?.of.as_deref()
    }

    /// The field or name `member` of the struct or enum `owner`.
    pub(super) fn member(&self, owner: &str, member: &str) -> Option<&Place> {
        let mut members = self.names.get(owner)?.members.iter();
        members
            .find(|(name, _)| name == member)
            .map(|(_, place)| place)
    }

    fn add(&mut self, name: &Name, places: &Places<'_>, members: Vec<(String, Place)>) {
        self.add_typed(name, places, members, None);
    }

    fn add_typed(
        &mut self,
        name: &Name,
        places: &Places<'_>,
        members: Vec<(String, Place)>,
        of: Option<String>,
    ) {
        // The second of two is the mistake.
        self.names
            .entry(name.text.clone())
            .or_insert_with(|| Declaration {
                place: places.of(name.span),
                members,
                of,
            });
    }

    fn item(&mut self, item: &Item, places: &Places<'_>) {
        let member = |name: &Name| (name.text.clone(), places.of(name.span));
        match item {
            Item::Let(variable) => {
                self.add_typed(&variable.name, places, Vec::new(), type_of(variable));
            }
            Item::Enum(name, names) => self.add(name, places, names.iter().map(member).collect()),
            Item::Struct(name, fields) => {
                let fields = fields.iter().map(|field| member(&field.name));
                self.add(name, places, fields.collect());
            }
            Item::Function(function) => self.add(&function.name, places, Vec::new()),
            // Nothing else can name a system or a test, and a handler names its event.
            Item::System(..) | Item::Handler(..) | Item::Test(..) => {}
        }
    }

    fn sounds(&mut self, text: &str, places: &Places<'_>) {
        for item in &rivet_syntax::parse_sounds(0, text).0.items {
            match item {
                SoundItem::Sound(group) | SoundItem::Music(group) => {
                    self.add(&group.name, places, Vec::new());
                }
                SoundItem::Instrument(group) => {
                    let place = places.of(group.name.span);
                    self.instruments
                        .entry(group.name.text.clone())
                        .or_insert(place);
                }
            }
        }
    }
}

/// The type of a global that is written, or plain from its value.
fn type_of(variable: &Variable) -> Option<String> {
    if let Some(ty) = &variable.ty {
        // An array is not of its element's type.
        return ty.len.is_none().then(|| ty.name.text.clone());
    }
    match &variable.value.kind {
        ExprKind::Struct(init) => Some(init.name.text.clone()),
        ExprKind::Str(_) => Some("text".to_owned()),
        // An asset is made by calling its type's name.
        ExprKind::Call(name, _) => Some(name.text.clone()),
        _ => None,
    }
}
