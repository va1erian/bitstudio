//! Where the names of sources are declared.

use rivet_compiler::is_sound_file;
use rivet_syntax::ast::{ExprKind, Item, Name, SoundItem, TypeRef, Variable};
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
    /// The type of the elements of an array.
    elements: Option<String>,
    /// The fields of a struct that are arrays, each with the name of its length.
    lengths: HashMap<String, String>,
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

    /// The type of the elements of the array `name`.
    pub(super) fn elements_of(&self, name: &str) -> Option<&str> {
        self.names.get(name)?.elements.as_deref()
    }

    /// The field or name `member` of the struct or enum `owner`.
    pub(super) fn member(&self, owner: &str, member: &str) -> Option<&Place> {
        let mut members = self.names.get(owner)?.members.iter();
        members
            .find(|(name, _)| name == member)
            .map(|(_, place)| place)
    }

    /// The name that says how many elements the array `field` of a struct has.
    pub(super) fn length_of(&self, owner: &str, field: &str) -> Option<&str> {
        let lengths = &self.names.get(owner)?.lengths;
        lengths.get(field).map(String::as_str)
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
                elements: None,
                lengths: HashMap::new(),
            });
    }

    fn item(&mut self, item: &Item, places: &Places<'_>) {
        let member = |name: &Name| (name.text.clone(), places.of(name.span));
        match item {
            Item::Let(variable) => {
                if self.names.contains_key(&variable.name.text) {
                    return;
                }
                self.add_typed(&variable.name, places, Vec::new(), type_of(variable));
                if let Some(added) = self.names.get_mut(&variable.name.text) {
                    let array = variable.ty.as_ref().filter(|ty| ty.len.is_some());
                    added.elements = array.map(|ty| ty.name.text.clone());
                }
            }
            Item::Enum(name, names) => self.add(name, places, names.iter().map(member).collect()),
            Item::Struct(name, fields) => {
                if self.names.contains_key(&name.text) {
                    return;
                }
                let members = fields.iter().map(|field| member(&field.name));
                self.add(name, places, members.collect());
                let named = fields.iter().filter_map(|field| {
                    let length = length_name(&field.ty)?;
                    Some((field.name.text.clone(), length))
                });
                if let Some(added) = self.names.get_mut(&name.text) {
                    added.lengths = named.collect();
                }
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

/// `Foe` in `[i16; Foe]`.
fn length_name(ty: &TypeRef) -> Option<String> {
    match &ty.len.as_ref()?.kind {
        ExprKind::Name(name) => Some(name.clone()),
        _ => None,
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
