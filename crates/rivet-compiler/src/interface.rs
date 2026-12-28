//! Sources that differ between machines: whether the one of this machine has what the rest of
//! the program needs of it.
//!
//! Nothing declares this interface. It is what other sources name, with the types that it is
//! made of. A name that the source does not have, but its version for another machine does, is
//! missing there, and not a mistake of who names it. What it does have must look the same as in
//! the first version.

use std::collections::{BTreeMap, HashMap, HashSet};

use rivet_syntax::ast::{
    Expr, ExprKind, Field, Function, Item, Name, Param, SoundItem, TypeRef, Unary, Variable,
};
use rivet_syntax::{Diagnostic, LineIndex, Site, Span};

use crate::context::Context;
use crate::{Files, Source, declared, is_sound_file};

/// The sources that have other versions.
#[derive(Default)]
pub struct Interfaces {
    groups: Vec<Group>,
    /// What is missing, by name: in which group, and the first place that names it.
    missing: BTreeMap<String, (usize, Site)>,
}

/// A source with its versions.
struct Group {
    /// Its number.
    file: u16,
    own: Version,
    /// The other versions. The first is the measure, unless the own is that.
    others: Vec<Version>,
    own_is_first: bool,
    /// The sources that are in no program with the first version. What they use of this one is
    /// between them.
    apart: HashSet<u16>,
}

/// What a file declares.
struct Version {
    name: String,
    /// By name, with the line that has it. Those of instruments are apart, as in
    /// [`instrument`].
    items: HashMap<String, Declared>,
}

struct Declared {
    at: Span,
    line: usize,
    shape: Shape,
}

/// What others can tell of a declaration.
struct Shape {
    what: String,
    /// The type, if it is written or plain.
    ty: Option<String>,
    /// The names of the types it is made of.
    types: Vec<String>,
}

impl Interfaces {
    pub fn read(sources: &[Source], files: &dyn Files) -> Interfaces {
        let mut groups = Vec::new();
        for (file, source) in sources.iter().enumerate() {
            let file = file as u16;
            let versions = files.versions(&source.name);
            let read = |of: &Source| Version::read(file, of);
            let others = versions.iter().filter(|of| of.name != source.name);
            let others: Vec<Version> = others.map(read).collect();
            if !others.is_empty() {
                let first = &versions[0].name;
                let apart = |(_, other): &(usize, &Source)| !files.together(&other.name, first);
                let apart = sources.iter().enumerate().filter(apart);
                groups.push(Group {
                    file,
                    own: read(source),
                    others,
                    own_is_first: *first == source.name,
                    apart: apart.map(|(number, _)| number as u16).collect(),
                });
            }
        }
        Interfaces {
            groups,
            missing: BTreeMap::new(),
        }
    }

    /// Notes that something at `site`, in the source `file`, names what is not declared.
    /// Whether that is missing in a source with versions.
    fn note(&mut self, name: &str, file: Option<u16>, site: Site) -> bool {
        let lacks = |group: &Group| {
            Some(group.file) != file && group.others.iter().any(|v| v.items.contains_key(name))
        };
        let Some(group) = self.groups.iter().position(lacks) else {
            return false;
        };
        let first = self
            .missing
            .entry(name.to_owned())
            .or_insert_with(|| (group, site.clone()));
        if site < first.1 {
            first.1 = site;
        }
        true
    }
}

impl Context<'_> {
    /// Whether the undeclared `name` at `span` is one that a source has on other machines. It
    /// is then reported there.
    pub fn is_missing(&mut self, name: &str, span: Span) -> bool {
        let (file, site) = match &self.placing {
            // What a map names has no place in a source. It belongs to the source that has
            // the map.
            Some(line) => (self.uses.file(), Site::File(line.clone())),
            None => (Some(span.file), Site::Source(span)),
        };
        // Tests know one version only, and may name what that has for itself.
        !file.is_some_and(|file| self.is_test_file(file)) && self.interfaces.note(name, file, site)
    }

    /// What other sources of the game than that of `group` name, if they can meet its first
    /// version too.
    fn named_outside(&self, group: &Group) -> HashSet<&str> {
        self.uses
            .named_by(|by| by != group.file && !group.apart.contains(&by) && !self.is_test_file(by))
    }
}

/// What a version calls an instrument, which may have the name of something else.
pub fn instrument(name: &str) -> String {
    format!("instrument {name}")
}

/// Everything that is wrong with the sources that have versions, once the program is lowered.
pub fn problems(cx: &Context<'_>, sources: &[Source]) -> Vec<Diagnostic> {
    let interfaces = &cx.interfaces;
    let groups = interfaces.groups.iter();
    let different = groups.flat_map(|group| group.different(&cx.named_outside(group)));
    let (names, different): (HashSet<&str>, Vec<Diagnostic>) = different.unzip();
    let missing = interfaces.missing.iter();
    // What is there in another form was looked for in vain, but it is not missing.
    let missing = missing.filter(|(name, _)| !names.contains(name.as_str()));
    let missing = missing.map(|(name, (group, site))| {
        let group = &interfaces.groups[*group];
        let start = Span {
            file: group.file,
            ..Span::default()
        };
        let message = format!("`{name}` is missing; {} uses it", place(site, sources));
        let has = group.others.iter().find_map(|v| v.place(name));
        let has = has.unwrap_or_default();
        Diagnostic::new(start, message).help(format!("{has} declares it"))
    });
    missing.chain(different).collect()
}

/// A place as messages name it.
fn place(site: &Site, sources: &[Source]) -> String {
    match site {
        Site::Source(span) => {
            let source = sources.get(usize::from(span.file));
            source.map_or_else(String::new, |source| {
                let line = LineIndex::new(&source.text).line(span.start) + 1;
                format!("{}:{line}", source.name)
            })
        }
        Site::File(at) => format!("{}:{}", at.path, at.line),
    }
}

impl Group {
    /// What the source declares otherwise than the first version, of the names that are `used`
    /// outside of it and of the types these are made of. By name.
    fn different<'n>(&'n self, used: &HashSet<&'n str>) -> Vec<(&'n str, Diagnostic)> {
        let Some(first) = self.others.first().filter(|_| !self.own_is_first) else {
            return Vec::new();
        };
        let mut left: Vec<&str> = used.iter().copied().collect();
        let mut seen = HashSet::new();
        let mut found = Vec::new();
        while let Some(name) = left.pop() {
            let (Some(own), Some(other)) = (self.own.items.get(name), first.items.get(name)) else {
                continue;
            };
            if !seen.insert(name) {
                continue;
            }
            left.extend(own.shape.types.iter().map(String::as_str));
            if !own.shape.fits(&other.shape) {
                let (own_shape, other_shape) = (own.shape.show(), other.shape.show());
                let place = first.place(name).unwrap_or_default();
                let message = format!("`{name}` is {own_shape} here, but {other_shape} in {place}");
                let help = "other files use it, so it has to be the same for all machines";
                found.push((name, Diagnostic::new(own.at, message).help(help)));
            }
        }
        found
    }
}

impl Version {
    /// What `source` declares. One with mistakes tells nothing: it is checked for its own
    /// machine.
    fn read(file: u16, source: &Source) -> Version {
        let found: Vec<(String, Span, Shape)> = if is_sound_file(&source.name) {
            let (tree, wrong) = rivet_syntax::parse_sounds(file, &source.text);
            let items = tree.items.iter().filter(|_| wrong.is_empty());
            items.map(sound).collect()
        } else {
            let (tree, wrong) = rivet_syntax::parse(file, &source.text);
            let items = tree.items.iter().filter(|_| wrong.is_empty());
            let items = items.filter_map(shape);
            let items = items.map(|(name, shape)| (name.text.clone(), name.span, shape));
            items.collect()
        };
        let lines = LineIndex::new(&source.text);
        let mut items = HashMap::new();
        for (name, at, shape) in found {
            let line = lines.line(at.start) + 1;
            items.entry(name).or_insert(Declared { at, line, shape });
        }
        Version {
            name: source.name.clone(),
            items,
        }
    }

    /// Where `name` is declared, for messages.
    fn place(&self, name: &str) -> Option<String> {
        let line = self.items.get(name)?.line;
        Some(format!("{}:{line}", self.name))
    }
}

impl Shape {
    fn new(what: impl Into<String>) -> Shape {
        Shape {
            what: what.into(),
            ty: None,
            types: Vec::new(),
        }
    }

    /// Whether who uses one can use the other. Where a type is neither written nor plain, only
    /// the users show whether it fits.
    fn fits(&self, other: &Shape) -> bool {
        let same = |(own, other)| own == other;
        self.what == other.what && self.ty.as_ref().zip(other.ty.as_ref()).is_none_or(same)
    }

    fn show(&self) -> String {
        match &self.ty {
            Some(ty) => format!("{} of type `{ty}`", self.what),
            None => self.what.clone(),
        }
    }
}

/// What a declaration looks like from outside, if others can name it.
fn shape(item: &Item) -> Option<(&Name, Shape)> {
    Some(match item {
        Item::Let(variable) => (&variable.name, value(item, variable)),
        Item::Enum(name, members) => {
            let members: Vec<&str> = members.iter().map(|m| m.text.as_str()).collect();
            let what = format!("`enum {{ {} }}`", members.join(", "));
            (name, Shape::new(what))
        }
        Item::Struct(name, fields) => (name, structure(fields)),
        Item::Function(function) => (&function.name, signature(function)),
        Item::System(..) | Item::Handler(..) | Item::Test(..) => return None,
    })
}

fn value(item: &Item, variable: &Variable) -> Shape {
    if let Some(asset) = declared::asset(item) {
        return Shape::new(format!("`{}(..)`", asset.constructor.text));
    }
    let what = if variable.mutable {
        "a variable"
    } else {
        "a constant"
    };
    let ty = match &variable.ty {
        Some(ty) => Some(written(ty)),
        None => plain_type(&variable.value).map(str::to_owned),
    };
    let name = variable.ty.as_ref().map(|ty| ty.name.text.clone());
    Shape {
        types: name.or(ty.clone()).into_iter().collect(),
        ty,
        ..Shape::new(what)
    }
}

/// The type of a value that shows it by itself.
fn plain_type(value: &Expr) -> Option<&str> {
    match &value.kind {
        ExprKind::Int(value) if i16::try_from(*value).is_err() => Some("i32"),
        ExprKind::Int(_) => Some("i16"),
        ExprKind::Fix(_) => Some("fix"),
        ExprKind::Bool(_) => Some("bool"),
        ExprKind::Str(_) => Some("text"),
        // As for the compiler, -32768 is an `i16` although 32768 is not.
        ExprKind::Unary(Unary::Neg, value) if matches!(value.kind, ExprKind::Int(32768)) => {
            Some("i16")
        }
        ExprKind::Unary(_, value) => plain_type(value),
        ExprKind::Path(name, _) => Some(&name.text),
        ExprKind::Struct(init) => Some(&init.name.text),
        _ => None,
    }
}

/// A struct by its fields, whose order means nothing to others.
fn structure(fields: &[Field]) -> Shape {
    let show = |field: &Field| format!("{}: {}", field.name.text, written(&field.ty));
    let mut shown: Vec<String> = fields.iter().map(show).collect();
    shown.sort();
    Shape {
        types: fields.iter().map(|f| f.ty.name.text.clone()).collect(),
        ..Shape::new(format!("`struct {{ {} }}`", shown.join(", ")))
    }
}

fn signature(function: &Function) -> Shape {
    // Maps give the values of things by name.
    let show = |param: &Param| match &function.placed {
        Some(_) => format!("{}: {}", param.name.text, written(&param.ty)),
        None => written(&param.ty),
    };
    let params: Vec<String> = function.params.iter().map(show).collect();
    let place = if function.placed.is_some() {
        "@place "
    } else {
        ""
    };
    let ret = function.ret.as_ref();
    let shown = ret.map_or_else(String::new, |ty| format!(" -> {}", written(ty)));
    let end = if function.body.is_some() { "" } else { ";" };
    let types = function.params.iter().map(|param| &param.ty).chain(ret);
    Shape {
        types: types.map(|ty| ty.name.text.clone()).collect(),
        ..Shape::new(format!("`{place}fn({}){shown}{end}`", params.join(", ")))
    }
}

/// A type as it is written, but for the length of an array: that can differ.
fn written(ty: &TypeRef) -> String {
    match &ty.len {
        Some(_) => format!("[{}]", ty.name.text),
        None => ty.name.text.clone(),
    }
}

fn sound(item: &SoundItem) -> (String, Span, Shape) {
    let (group, name, what) = match item {
        SoundItem::Sound(group) => (group, group.name.text.clone(), "a sound"),
        SoundItem::Music(group) => (group, group.name.text.clone(), "a song"),
        SoundItem::Instrument(group) => (group, instrument(&group.name.text), "an instrument"),
    };
    (name, group.name.span, Shape::new(what))
}
