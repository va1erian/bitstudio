//! The kinds of things a program can have in its levels: its functions with `@place`,
//! read from the code, and what each looks like.

use std::collections::HashMap;

use rivet_assets::{Life, Thing};
use rivet_syntax::ast::{Binary, Expr, ExprKind, File, Function, Item, Unary};

/// How many steps finding out one number may take, as constants may name each
/// other in circles. Each may take a call of its own, and a window's thread has a
/// stack of 1 MB on Windows.
const STEPS: u32 = 400;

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
    /// The image, its frame, and where it is from the place.
    look: Vec<Expr>,
}

/// The frame of a picture that shows a thing.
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

/// `image("path", width, height)`.
#[derive(Clone, Debug)]
struct Image {
    path: String,
    size: (u32, u32),
}

/// All that placing things needs to know of a program.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    kinds: Vec<Kind>,
    constants: HashMap<String, Expr>,
    /// The names of each enum, whose numbers are their places.
    enums: HashMap<String, Vec<String>>,
    images: HashMap<String, Image>,
}

/// What an expression of a look comes to.
enum Value<'a> {
    Number(i64),
    Image(&'a Image),
    List(&'a [Expr]),
}

/// What names mean in an expression, before the constants.
type Locals<'a> = [(&'a str, Local<'a>)];

enum Local<'a> {
    Number(i64),
    Value(&'a Expr),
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
        catalog.images = catalog
            .constants
            .iter()
            .filter_map(|(name, value)| Some((name.clone(), catalog.image(value)?)))
            .collect();
        catalog
    }

    /// The kinds, in the order of the code.
    pub fn kinds(&self) -> &[Kind] {
        &self.kinds
    }

    /// The kind called `name`.
    pub fn kind(&self, name: &str) -> Option<&Kind> {
        self.kinds.iter().find(|kind| kind.name == name)
    }

    /// The pictures of the program.
    pub fn pictures(&self) -> impl Iterator<Item = &str> {
        self.images.values().map(|image| image.path.as_str())
    }

    /// When `thing` is there.
    pub fn life(&self, thing: &Thing) -> Life {
        let usual = || {
            self.kind(&thing.spec.kind)
                .map_or(Life::Near, |kind| kind.life)
        };
        thing.spec.life.unwrap_or_else(usual)
    }

    /// What the kind of `thing` says that it looks like. `None` if it says
    /// nothing, or something only a running program knows.
    pub fn sprite(&self, thing: &Thing) -> Option<Sprite> {
        let kind = self.kind(&thing.spec.kind)?;
        let own: Vec<(&str, Expr)> = thing
            .spec
            .values
            .iter()
            .filter_map(|(name, value)| {
                Some((name.as_str(), rivet_syntax::parse_value(value).ok()?))
            })
            .collect();
        let mut locals = vec![
            ("x", Local::Number(thing.x.into())),
            ("y", Local::Number(thing.y.into())),
        ];
        for (name, usual) in kind.params.iter().skip(2) {
            let given = own.iter().find(|(known, _)| known == name);
            if let Some(value) = given.map(|(_, value)| value).or(usual.as_ref()) {
                locals.push((name, Local::Value(value)));
            }
        }
        let steps = &mut STEPS.clone();
        let Value::Image(image) = self.value(kind.look.first()?, &locals, steps)? else {
            return None;
        };
        let mut number = |at: usize| match kind.look.get(at) {
            Some(value) => self.number(value, &locals, steps),
            None => Some(0),
        };
        let (frame, x, y) = (number(1)?, number(2)?, number(3)?);
        Some(Sprite {
            path: image.path.clone(),
            size: image.size,
            frame: u32::try_from(frame).ok()?,
            offset: (i16::try_from(x).ok()?.into(), i16::try_from(y).ok()?.into()),
        })
    }

    fn image(&self, value: &Expr) -> Option<Image> {
        let ExprKind::Call(name, args) = &value.kind else {
            return None;
        };
        // A fourth value says how many frames are shown at once.
        let ([path, width, height] | [path, width, height, _]) = args.as_slice() else {
            return None;
        };
        let ExprKind::Str(path) = &path.kind else {
            return None;
        };
        let side = |value| {
            let side = self.number(value, &[], &mut STEPS.clone())?;
            u32::try_from(side).ok().filter(|n| (1..=512).contains(n))
        };
        (name.text == "image").then_some(Image {
            path: path.clone(),
            size: (side(width)?, side(height)?),
        })
    }

    fn number(&self, value: &Expr, locals: &Locals<'_>, steps: &mut u32) -> Option<i64> {
        match self.value(value, locals, steps)? {
            Value::Number(number) => Some(number),
            _ => None,
        }
    }

    fn value<'a>(
        &'a self,
        value: &'a Expr,
        locals: &'a Locals<'a>,
        steps: &mut u32,
    ) -> Option<Value<'a>> {
        *steps = steps.checked_sub(1)?;
        Some(match &value.kind {
            ExprKind::Int(number) => Value::Number(*number),
            ExprKind::Bool(yes) => Value::Number((*yes).into()),
            ExprKind::Cast(inner, _) => self.value(inner, locals, steps)?,
            ExprKind::Path(of, name) => {
                let mut names = self.enums.get(&of.text)?.iter();
                Value::Number(names.position(|known| *known == name.text)? as i64)
            }
            ExprKind::Array(items) => Value::List(items),
            ExprKind::Unary(Unary::Neg, inner) => {
                Value::Number(self.number(inner, locals, steps)?.checked_neg()?)
            }
            ExprKind::Binary(op, a, b) => {
                let a = self.number(a, locals, steps)?;
                let b = self.number(b, locals, steps)?;
                Value::Number(compute(*op, a, b)?)
            }
            ExprKind::Index(list, at) => {
                let at = usize::try_from(self.number(at, locals, steps)?).ok()?;
                let Value::List(items) = self.value(list, locals, steps)? else {
                    return None;
                };
                self.value(items.get(at)?, &[], steps)?
            }
            ExprKind::Name(name) => {
                match locals.iter().find(|(known, _)| known == name) {
                    Some((_, Local::Number(number))) => Value::Number(*number),
                    // What a map or a declaration gives knows no parameters.
                    Some((_, Local::Value(value))) => self.value(value, &[], steps)?,
                    None => match self.images.get(name) {
                        Some(image) => Value::Image(image),
                        None => self.value(self.constants.get(name)?, &[], steps)?,
                    },
                }
            }
            _ => return None,
        })
    }
}

fn compute(op: Binary, a: i64, b: i64) -> Option<i64> {
    match op {
        Binary::Add => a.checked_add(b),
        Binary::Sub => a.checked_sub(b),
        Binary::Mul => a.checked_mul(b),
        Binary::Div => a.checked_div(b),
        Binary::Rem => a.checked_rem(b),
        _ => None,
    }
}

/// The kind that `function` of the source `text` is, if a map can place it.
fn kind(function: &Function, text: &str) -> Option<Kind> {
    let placed = function.placed.as_ref()?;
    let written = |value: &Expr| {
        let range = value.span.start as usize..value.span.end as usize;
        text.get(range).unwrap_or_default().to_string()
    };
    let values = function.params.iter().skip(2).map(|param| KindValue {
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
        look: placed.look.clone().unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(source: &str) -> Catalog {
        Catalog::read(&[source.to_string()])
    }

    #[test]
    fn kinds_and_their_looks_come_from_the_code() {
        let catalog = catalog(
            r#"let SIDE = 16; let FOE = image("gfx/foe.png", SIDE, 8 * 4);
            let CAR = image("car.png", 8, 8, 2); let CARS: [image; 2] = [FOE, CAR];
            enum Mood { Calm, Angry }
            @place(always, FOE, who * 6 + turn, -SIDE / 2, -4) fn foe(x: i16, y: i16, who: u8, turn: u8 = 1 + 1) -> Entity { none }
            @place fn bell(x: i16, y: i16) {}
            @place(again, CARS[n]) fn car(x: i16, y: i16, n: u16) {}
            fn other(x: i16) {}"#,
        );
        let names: Vec<_> = catalog.kinds().iter().map(|k| k.name.as_str()).collect();
        assert_eq!(names, ["foe", "bell", "car"]);
        let foe = catalog.kind("foe").unwrap();
        assert_eq!(foe.values[0].usual, None);
        assert_eq!(foe.values[1].usual.as_deref(), Some("1 + 1"));
        let mut thing = Thing::new("foe", 5, 5);
        assert_eq!(catalog.life(&thing), Life::Always);
        assert_eq!(catalog.sprite(&thing), None, "who is not known");
        assert!(thing.spec.set_value("who", Some("Mood::Angry")));
        let wanted = Sprite {
            path: "gfx/foe.png".into(),
            size: (16, 32),
            frame: 8,
            offset: (-8, -4),
        };
        assert_eq!(catalog.sprite(&thing), Some(wanted));
        assert_eq!(catalog.sprite(&Thing::new("bell", 0, 0)), None);
        assert_eq!(catalog.sprite(&Thing::new("nobody", 0, 0)), None);
        let mut car = Thing::new("car", 0, 0);
        car.spec.set_value("n", Some("1"));
        assert_eq!(catalog.sprite(&car).unwrap().path, "car.png");
        car.spec.set_value("n", Some("2"));
        assert_eq!(catalog.sprite(&car), None);
    }

    #[test]
    fn a_circle_of_constants_needs_little_stack() {
        let circle = || {
            let catalog = catalog(
                r#"let A = -B; let B = A + 1; let F = image("f.png", 8, 8);
                @place(F, A) fn a(x: i16, y: i16) {}"#,
            );
            assert_eq!(catalog.sprite(&Thing::new("a", 0, 0)), None);
        };
        let small = std::thread::Builder::new().stack_size(256 * 1024);
        small.spawn(circle).unwrap().join().unwrap();
    }

    #[test]
    fn hostile_code_ends() {
        let mut source = String::from("let A = B; let B = A; let C0 = 1;");
        for i in 1..60 {
            source += &format!("let C{i} = C{} + C{};", i - 1, i - 1);
        }
        source += r#"let F = image("f.png", 8, 8);
            @place(F, A) fn a(x: i16, y: i16) {} @place(F, C59) fn b(x: i16, y: i16) {}
            @place(F, 1 / 0) fn c(x: i16, y: i16) {} @place(F, -1) fn d(x: i16, y: i16) {}
            @place fn e( @place"#;
        let catalog = catalog(&source);
        for kind in ["a", "b", "c", "d"] {
            assert!(catalog.kind(kind).is_some());
            assert_eq!(catalog.sprite(&Thing::new(kind, 0, 0)), None);
        }
    }
}
