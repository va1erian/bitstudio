//! The kinds of things a program can have in its levels: its functions with `@place`,
//! read from the code, and what each looks like.

mod looks;
#[cfg(test)]
mod tests;
mod value;

use std::collections::HashMap;

use rivet_assets::{Life, ThingSpec};
use rivet_syntax::ast::{Expr, ExprKind, File, Function, Item, Variable};

use looks::Asset;
pub use looks::{Look, Shape, Sprite};

/// A value that a kind takes from the map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindValue {
    /// Its name.
    pub name: String,
    /// Its type, as written.
    pub ty: String,
    /// What it is when the map leaves it out, as written; without it the map
    /// must have the value.
    pub usual: Option<String>,
}

/// A kind of thing.
#[derive(Clone, Debug)]
pub struct Kind {
    /// Its name.
    pub name: String,
    /// What it takes beside its place.
    pub values: Vec<KindValue>,
    /// When it is there, unless the map says something else.
    pub life: Life,
    /// The parameters with their usual values, for `look`.
    params: Vec<(String, Option<Expr>)>,
    /// How many of them are its place: `x` and `y`, or a `vec`.
    places: usize,
    /// What it looks like: an image, a mesh or a texture, and what goes with it.
    look: Vec<Expr>,
}

/// All that placing things needs to know of a program.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    kinds: Vec<Kind>,
    constants: HashMap<String, Expr>,
    /// The names of each enum, whose numbers are their places.
    enums: HashMap<String, Vec<String>>,
    /// The pictures and meshes that constants are.
    assets: HashMap<String, Asset>,
}

impl Catalog {
    /// Reads the kinds of the program with these `sources`. Code with mistakes
    /// gives those that can be made out.
    pub fn read(sources: &[String]) -> Catalog {
        let mut catalog = Catalog::default();
        let files: Vec<File> = sources
            .iter()
            .map(|text| rivet_syntax::parse(0, text).0)
            .collect();
        for (file, text) in files.iter().zip(sources) {
            for item in &file.items {
                match item {
                    Item::Let(variable) if !variable.mutable => {
                        let (name, value) = (variable.name.text.clone(), variable.value.clone());
                        catalog.constants.insert(name, value);
                    }
                    Item::Enum(name, names) => {
                        let names = names.iter().map(|name| name.text.clone());
                        catalog.enums.insert(name.text.clone(), names.collect());
                    }
                    Item::Function(function) => catalog.kinds.extend(kind(function, text)),
                    _ => {}
                }
            }
        }
        let variables = files.iter().flat_map(|file| &file.items);
        for item in variables {
            if let Item::Let(variable) = item
                && !variable.mutable
                && let Some(value) = catalog.in_order(variable)
            {
                let name = variable.name.text.clone();
                catalog.constants.insert(name, value);
            }
        }
        catalog.assets = catalog
            .constants
            .iter()
            .filter_map(|(name, value)| Some((name.clone(), catalog.asset(value)?)))
            .collect();
        catalog
    }

    /// A table with a value for each name of an enum as the list that it is: the
    /// values in the order of the enum.
    fn in_order(&self, table: &Variable) -> Option<Expr> {
        let ExprKind::Table(entries) = &table.value.kind else {
            return None;
        };
        let ExprKind::Name(of) = &table.ty.as_ref()?.len.as_ref()?.kind else {
            return None;
        };
        let value = |name: &String| {
            let mut found = entries.iter();
            let named =
                found.find(|e| e.names.is_empty() || e.names.iter().any(|n| n.text == *name));
            named.map(|entry| entry.value.clone())
        };
        let values = self.enums.get(of)?.iter().map(value);
        Some(Expr {
            kind: ExprKind::Array(values.collect::<Option<_>>()?),
            span: table.value.span,
        })
    }

    /// The kinds, in the order of the code.
    pub fn kinds(&self) -> &[Kind] {
        &self.kinds
    }

    /// The kind called `name`.
    pub fn kind(&self, name: &str) -> Option<&Kind> {
        self.kinds.iter().find(|kind| kind.name == name)
    }

    /// When a thing is there.
    pub fn life(&self, spec: &ThingSpec) -> Life {
        let usual = || self.kind(&spec.kind).map_or(Life::Near, |kind| kind.life);
        spec.life.unwrap_or_else(usual)
    }

    /// Why the program would refuse a thing, as far as that can be told here.
    pub fn problem(&self, spec: &ThingSpec) -> Option<String> {
        let Some(kind) = self.kind(&spec.kind) else {
            return Some(format!("The code has no thing `{}`", spec.kind));
        };
        for value in &kind.values {
            if value.usual.is_none() && spec.value(&value.name).is_none() {
                return Some(format!("`{}` needs a value", value.name));
            }
        }
        for (name, value) in &spec.values {
            if !kind.values.iter().any(|known| known.name == *name) {
                return Some(format!("`{}` has no value `{name}`", kind.name));
            }
            if rivet_syntax::parse_value(value).is_err() {
                return Some(format!("`{name}`: this is not a value"));
            }
        }
        None
    }
}

/// The kind that `function` of the source `text` is, if a map can place it.
fn kind(function: &Function, text: &str) -> Option<Kind> {
    let placed = function.placed.as_ref()?;
    let written = |value: &Expr| {
        let range = value.span.start as usize..value.span.end as usize;
        text.get(range).unwrap_or_default().to_string()
    };
    // Things in space have a `vec` for their place, and those of maps two numbers.
    let first = function.params.first();
    let places = if first.is_some_and(|param| param.ty.name.text == "vec") {
        1
    } else {
        2
    };
    let values = function.params.iter().skip(places).map(|param| KindValue {
        name: param.name.text.clone(),
        ty: param.ty.name.text.clone(),
        usual: param.value.as_ref().map(written),
    });
    let life = placed.life.as_ref();
    Some(Kind {
        name: function.name.text.clone(),
        values: values.collect(),
        life: life
            .and_then(|life| Life::from_word(&life.text))
            .unwrap_or(Life::Near),
        params: function
            .params
            .iter()
            .map(|param| (param.name.text.clone(), param.value.clone()))
            .collect(),
        places,
        look: placed.look.clone().unwrap_or_default(),
    })
}
