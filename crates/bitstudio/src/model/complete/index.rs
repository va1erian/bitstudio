//! The names a project's sources declare.

use rivet_compiler::is_sound_file;
use rivet_project::Kind;
use rivet_syntax::ast::{ExprKind, Field, Function, Item, Name, SoundItem, Variable};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use xui_code_editor::CompletionKind;

/// A word that can be offered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// The word.
    pub word: String,
    /// A signature or a short explanation.
    pub detail: String,
    /// The popup's marker.
    #[serde(with = "Marker")]
    pub kind: CompletionKind,
}

/// The [`CompletionKind`]s there are here, for sending an [`Entry`] to another worker
/// of a web page.
#[derive(Serialize, Deserialize)]
#[serde(remote = "CompletionKind")]
enum Marker {
    Keyword,
    Function,
    Variable,
    Property,
    Method,
    Module,
    Snippet,
    Other,
}

impl Entry {
    pub(super) fn new(word: &str, detail: impl Into<String>, kind: CompletionKind) -> Entry {
        Entry {
            word: word.to_owned(),
            detail: detail.into(),
            kind,
        }
    }
}

/// What the sources declare: free names, and the members behind a `.` or `::`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Index {
    /// The kind of the project, which decides what the language has besides.
    pub kind: Kind,
    /// Names that stand on their own.
    pub globals: Vec<Entry>,
    /// Members by what is before the dot.
    pub members: BTreeMap<String, Vec<Entry>>,
    /// The arrays of structs, each with the name of the struct.
    pub arrays: BTreeMap<String, String>,
    /// The enums, which have their names behind `::` and something else behind a dot.
    pub enums: BTreeSet<String>,
}

impl Index {
    /// Reads every source, given by its name and text, then the components and
    /// instruments that come with the language. Code with mistakes contributes what
    /// parses.
    pub fn build<'a>(kind: Kind, sources: impl IntoIterator<Item = (&'a str, &'a str)>) -> Index {
        let mut index = Index {
            kind,
            ..Index::default()
        };
        let language = match kind {
            Kind::Flat => {
                index.components();
                Some(("instruments.snd", rivet_compiler::INSTRUMENTS))
            }
            Kind::Space => None,
        };
        // Globals that are structs, whose fields may be declared later.
        let mut instances = Vec::new();
        for (name, source) in sources.into_iter().chain(language) {
            if is_sound_file(name) {
                index.sounds(source);
                continue;
            }
            let (file, _) = rivet_syntax::parse(0, source);
            for item in &file.items {
                index.item(item);
                if let Item::Let(global) = item
                    && let ExprKind::Struct(init) = &global.value.kind
                {
                    instances.push((global.name.text.clone(), init.name.text.clone()));
                }
                if let Item::Let(global) = item
                    && let Some(ty) = global.ty.as_ref().filter(|ty| ty.len.is_some())
                {
                    let (name, of) = (global.name.text.clone(), ty.name.text.clone());
                    index.arrays.insert(name, of);
                }
            }
        }
        // An enum has names, but its values have no fields.
        let Index {
            arrays,
            members,
            enums,
            ..
        } = &mut index;
        arrays.retain(|_, of| members.contains_key(of) && !enums.contains(of));
        for (global, of) in instances {
            if let Some(fields) = index.members.get(&of).cloned() {
                index.members.insert(global, fields);
            }
        }
        // Versions of a file for several machines declare the same.
        for entries in index.members.values_mut().chain([&mut index.globals]) {
            let mut seen = BTreeSet::new();
            entries.retain(|entry| seen.insert(entry.word.clone()));
        }
        index
    }

    /// The fields of the components of 2D projects.
    fn components(&mut self) {
        use CompletionKind::Property;
        for (component, fields) in [
            ("Pos", &[("x", "fix"), ("y", "fix")][..]),
            (
                "Sprite",
                &[("image", "image"), ("frame", "u8"), ("flip", "u8")],
            ),
            ("Hitbox", &[("w", "fix"), ("h", "fix")]),
            ("Depth", &[("feet", "i16")]),
        ] {
            for (field, ty) in fields {
                self.member(component, Entry::new(field, *ty, Property));
            }
        }
    }

    fn global(&mut self, name: &Name, detail: impl Into<String>, kind: CompletionKind) {
        self.globals.push(Entry::new(&name.text, detail, kind));
    }

    fn member(&mut self, owner: &str, entry: Entry) {
        self.members
            .entry(owner.to_owned())
            .or_default()
            .push(entry);
    }

    fn fields(&mut self, owner: &Name, fields: &[Field]) {
        for field in fields {
            let entry = Entry::new(
                &field.name.text,
                &field.ty.name.text,
                CompletionKind::Property,
            );
            self.member(&owner.text, entry);
        }
    }

    fn constants(&mut self, owner: &Name, names: &[&str]) {
        for name in names {
            let entry = Entry::new(name, "constant", CompletionKind::Property);
            self.member(&owner.text, entry);
        }
    }

    /// A constant or a global; what an asset has depends on what made it.
    fn variable(&mut self, variable: &Variable) {
        use CompletionKind::{Method, Variable as Value};
        let name = &variable.name;
        let Some(asset) = asset(variable) else {
            self.global(name, described(variable), Value);
            return;
        };
        self.global(name, asset, Value);
        match asset {
            "image" => self.constants(name, &["width", "height", "frames"]),
            "tiles" => {
                self.member(&name.text, Entry::new("at", "(n) -> tile", Method));
                self.member(&name.text, Entry::new("from", "(n) -> tiles", Method));
            }
            "map" => {
                self.constants(name, &["width", "height"]);
                self.member(&name.text, Entry::new("at", "(x, y) -> i16", Method));
            }
            _ => {}
        }
    }

    /// The names a sound file declares.
    fn sounds(&mut self, source: &str) {
        for item in rivet_syntax::parse_sounds(0, source).0.items {
            let (group, detail) = match &item {
                SoundItem::Sound(group) => (group, "sound"),
                SoundItem::Music(group) => (group, "music"),
                SoundItem::Instrument(group) => (group, "instrument"),
            };
            self.global(&group.name, detail, CompletionKind::Variable);
        }
    }

    fn item(&mut self, item: &Item) {
        use CompletionKind::{Function as Call, Module, Other, Variable};
        match item {
            Item::Let(v) => self.variable(v),
            Item::Enum(name, variants) => {
                self.global(name, "enum", Module);
                for variant in variants {
                    let entry = Entry::new(&variant.text, &name.text, Variable);
                    self.member(&name.text, entry);
                }
                self.enums.insert(name.text.clone());
            }
            Item::Struct(name, fields) => {
                self.global(name, "struct", Module);
                self.fields(name, fields);
            }
            Item::Function(function) => {
                let kind = if function.body.is_some() { Call } else { Other };
                self.global(&function.name, signature(function), kind);
            }
            Item::System(..) | Item::Handler(..) | Item::Test(..) => {}
        }
    }
}

/// The types whose values are files or are made of some.
const ASSETS: [&str; 9] = [
    "image", "tiles", "map", "stage", "picture", "mesh", "texture", "figure", "level",
];

/// The asset that the value of a `let` declares: `image`, `tiles`, `map`, `stage`,
/// `picture`, `mesh`, `texture`, `figure` or `level`.
fn asset(variable: &Variable) -> Option<&str> {
    match &variable.value.kind {
        ExprKind::Call(name, _) if !variable.mutable => {
            Some(name.text.as_str()).filter(|name| ASSETS.contains(name))
        }
        _ => None,
    }
}

/// `let` or `let mut`, and the type if the declaration tells it.
fn described(variable: &Variable) -> String {
    let word = if variable.mutable { "let mut" } else { "let" };
    let written = variable.ty.as_ref().map(|ty| &ty.name.text);
    let of = match &variable.value.kind {
        ExprKind::Struct(init) => Some(&init.name.text),
        _ => written,
    };
    of.map_or(word.to_owned(), |of| format!("{word} {of}"))
}

fn signature(function: &Function) -> String {
    let params: Vec<String> = function
        .params
        .iter()
        .map(|p| format!("{}: {}", p.name.text, p.ty.name.text))
        .collect();
    let result = function
        .ret
        .as_ref()
        .map_or(String::new(), |t| format!(" -> {}", t.name.text));
    format!("({}){result}", params.join(", "))
}
