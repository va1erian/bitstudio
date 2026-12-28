//! The pictures and meshes that things look like.

use rivet_assets::{Thing, ThingSpec};
use rivet_mir::space::Mix;
use rivet_syntax::ast::{Expr, ExprKind};

use super::value::{Local, ONE, STEPS, Value};
use super::{Catalog, Kind};

/// The frame of a picture that shows a thing of a map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sprite {
    /// The picture's path in the project.
    pub path: String,
    /// The size of a frame.
    pub size: (u32, u32),
    /// Which frame, counted row by row.
    pub frame: u32,
    /// Its corner, from the thing's place.
    pub offset: (i32, i32),
}

/// What shows a thing in space.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shape {
    /// The mesh in a file.
    Mesh(String),
    /// The model in parts in a file.
    Figure(String),
    /// A picture that faces the camera.
    Board {
        /// Its path in the project.
        path: String,
        /// The size of a frame, if not all of it is one.
        size: Option<(u32, u32)>,
        /// How it is mixed with what is behind it, if it is.
        mix: Option<Mix>,
    },
}

/// How a thing in space is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// The mesh or the picture.
    pub shape: Shape,
    /// How far a mesh or a figure is turned, 65536 being a full turn, or which frame a picture shows.
    pub number: u32,
    /// How high a picture is, in units.
    pub high: f64,
}

/// What a constant is that is loaded from a file.
#[derive(Clone, Debug)]
pub(super) enum Asset {
    /// `image("path", width, height)`
    Image { path: String, size: (u32, u32) },
    /// `mesh("path")`, `figure("path")` or `texture("path", ..)`
    Shape(Shape),
    /// `level("path")`
    Level(String),
}

impl Catalog {
    /// The pictures of the program that things of maps look like.
    pub fn pictures(&self) -> impl Iterator<Item = &str> {
        self.assets.values().filter_map(|asset| match asset {
            Asset::Image { path, .. } => Some(path.as_str()),
            Asset::Shape(_) | Asset::Level(_) => None,
        })
    }

    /// The meshes and pictures of the program that things in space look like.
    pub fn shapes(&self) -> impl Iterator<Item = &Shape> {
        self.assets.values().filter_map(|asset| match asset {
            Asset::Shape(shape) => Some(shape),
            Asset::Image { .. } | Asset::Level(_) => None,
        })
    }

    /// The files of the program's levels.
    pub fn levels(&self) -> impl Iterator<Item = &str> {
        self.assets.values().filter_map(|asset| match asset {
            Asset::Level(path) => Some(path.as_str()),
            Asset::Image { .. } | Asset::Shape(_) => None,
        })
    }

    /// What the kind of `thing` says that it looks like on a map. `None` if it says
    /// nothing, or something only a running program knows.
    pub fn sprite(&self, thing: &Thing) -> Option<Sprite> {
        let kind = self.kind(&thing.spec.kind)?;
        let own = own_values(&thing.spec);
        let mut locals = locals(kind, &own);
        locals.push(("x", Local::Number(thing.x.into())));
        locals.push(("y", Local::Number(thing.y.into())));
        let steps = &mut STEPS.clone();
        let Value::Asset(Asset::Image { path, size }) =
            self.value(kind.look.first()?, &locals, steps)?
        else {
            return None;
        };
        let mut number = |at: usize| match kind.look.get(at) {
            Some(value) => self.number(value, &locals, steps),
            None => Some(0),
        };
        let (frame, x, y) = (number(1)?, number(2)?, number(3)?);
        Some(Sprite {
            path: path.clone(),
            size: *size,
            frame: u32::try_from(frame).ok()?,
            offset: (i16::try_from(x).ok()?.into(), i16::try_from(y).ok()?.into()),
        })
    }

    /// The same for a thing in space.
    pub fn look(&self, spec: &ThingSpec) -> Option<Look> {
        let kind = self.kind(&spec.kind)?;
        let own = own_values(spec);
        let locals = locals(kind, &own);
        let steps = &mut STEPS.clone();
        let Value::Asset(Asset::Shape(shape)) = self.value(kind.look.first()?, &locals, steps)?
        else {
            return None;
        };
        let number = match kind.look.get(1) {
            Some(value) => self.number(value, &locals, steps)?,
            None => 0,
        };
        let high = match kind.look.get(2) {
            Some(value) => match self.value(value, &locals, steps)? {
                Value::Fix(parts) => parts,
                _ => return None,
            },
            None => ONE,
        };
        Some(Look {
            shape: shape.clone(),
            number: u32::try_from(number).ok()?,
            high: high as f64 / ONE as f64,
        })
    }

    pub(super) fn asset(&self, value: &Expr) -> Option<Asset> {
        let ExprKind::Call(name, args) = &value.kind else {
            return None;
        };
        let [path, sides @ ..] = args.as_slice() else {
            return None;
        };
        let ExprKind::Str(path) = &path.kind else {
            return None;
        };
        let path = path.clone();
        let side = |value| {
            let side = self.number(value, &[], &mut STEPS.clone())?;
            u32::try_from(side).ok().filter(|n| (1..=512).contains(n))
        };
        Some(match (name.text.as_str(), sides) {
            // A fourth value says how many frames are shown at once.
            ("image", [width, height] | [width, height, _]) => Asset::Image {
                path,
                size: (side(width)?, side(height)?),
            },
            ("level", []) => Asset::Level(path),
            ("mesh", []) => Asset::Shape(Shape::Mesh(path)),
            ("figure", []) => Asset::Shape(Shape::Figure(path)),
            ("texture", sides) => {
                let (sides, mix) = match sides {
                    [sides @ .., last] if matches!(sides.len(), 0 | 2) => (sides, Some(mix(last)?)),
                    sides => (sides, None),
                };
                let size = match sides {
                    [] => None,
                    [width, height] => Some((side(width)?, side(height)?)),
                    _ => return None,
                };
                Asset::Shape(Shape::Board { path, size, mix })
            }
            _ => return None,
        })
    }
}

/// What `half` or `add` behind the other values of a texture means.
fn mix(value: &Expr) -> Option<Mix> {
    match &value.kind {
        ExprKind::Name(name) => Mix::named(name),
        _ => None,
    }
}

/// The values that a level gives a thing, read as code.
fn own_values(spec: &ThingSpec) -> Vec<(&str, Expr)> {
    let read = spec.values.iter().filter_map(|(name, value)| {
        let value = rivet_syntax::parse_value(value).ok()?;
        Some((name.as_str(), value))
    });
    read.collect()
}

/// What the parameters of a kind are, but for its place.
fn locals<'a>(kind: &'a Kind, own: &'a [(&str, Expr)]) -> Vec<(&'a str, Local<'a>)> {
    let params = kind.params.iter().skip(kind.places);
    let known = params.filter_map(|(name, usual)| {
        let given = own.iter().find(|(known, _)| known == name);
        let value = given.map(|(_, value)| value).or(usual.as_ref())?;
        Some((name.as_str(), Local::Value(value)))
    });
    known.collect()
}
