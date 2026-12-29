//! The declarations of assets, such as `let BALL = image("ball.png", 8, 8);`:
//! a call of the type's name as the whole value of a top-level `let`.

use rivet_mir::Kind;
use rivet_mir::space::Mix;
use rivet_syntax::ast::{Expr, ExprKind, Item, Name, Variable};

use crate::context::{Checked, Context};
use crate::types::Type;

/// The calls that declare an asset, and may stand nowhere else.
pub const CONSTRUCTORS: [&str; 9] = [
    "image", "tiles", "map", "stage", "picture", "mesh", "texture", "figure", "level",
];

/// An asset as it is written.
#[derive(Clone, Copy)]
pub struct Declared<'a> {
    pub variable: &'a Variable,
    pub constructor: &'a Name,
    pub args: &'a [Expr],
}

/// What `image(..)` says.
pub struct Frames {
    pub path: Name,
    /// The width and height of a frame.
    pub size: (u32, u32),
    /// How many different frames are on the screen at once, if only those are to be in
    /// video memory.
    pub shown: Option<u32>,
}

/// What `texture(..)` says.
pub struct Boards {
    pub path: Name,
    /// The width and height of a frame, if not all of the picture is one.
    pub size: Option<(u32, u32)>,
    /// How all of them are mixed with what is behind them, if they are.
    pub mix: Option<Mix>,
}

/// The asset that `item` declares, if it declares one.
pub fn asset(item: &Item) -> Option<Declared<'_>> {
    let Item::Let(variable) = item else {
        return None;
    };
    let ExprKind::Call(constructor, args) = &variable.value.kind else {
        return None;
    };
    let found = !variable.mutable && CONSTRUCTORS.contains(&constructor.text.as_str());
    found.then_some(Declared {
        variable,
        constructor,
        args,
    })
}

impl<'a> Declared<'a> {
    /// The parts of `image(path, width, height)`, or `image(path, width, height, shown)`.
    pub fn image(&self, cx: &mut Context<'a>) -> Checked<Frames> {
        let (path, width, height, shown) = match self.args {
            [path, width, height] => (path, width, height, None),
            [path, width, height, shown] => (path, width, height, Some(shown)),
            _ => {
                let message = "`image` takes 3 values: a path, and the width and height of a \
                               frame. A 4th can say how many different frames are on the \
                               screen at once";
                let help = "as in `image(\"gfx/ball.png\", 8, 8)`";
                return cx.error_help(self.constructor.span, message, help);
            }
        };
        let size = (number(cx, width), number(cx, height));
        let shown = shown.map(|shown| number(cx, shown));
        let path = self::path(cx, path)?;
        Ok(Frames {
            path,
            size: (size.0?, size.1?),
            shown: shown.transpose()?,
        })
    }

    /// The values of `texture(path)` or `texture(path, width, height)`, behind which may be
    /// how it is mixed with what is behind it.
    pub fn texture(&self, cx: &mut Context<'a>) -> Checked<Boards> {
        let (args, mix) = match self.args {
            [args @ .., last] if matches!(args.len(), 1 | 3) => (args, Some(mix(cx, last)?)),
            args => (args, None),
        };
        let (path, size) = match args {
            [path] => (path, None),
            [path, width, height] => (path, Some((number(cx, width), number(cx, height)))),
            _ => {
                let message = "`texture` takes a path, or a path and the width and height of a \
                               frame, and behind them perhaps `half` or `add`";
                let help = "as in `texture(\"gfx/fire.png\", 16, 32)`";
                return cx.error_help(self.constructor.span, message, help);
            }
        };
        let path = self::path(cx, path)?;
        let size = size.map(|(width, height)| Ok((width?, height?)));
        Ok(Boards {
            path,
            size: size.transpose()?,
            mix,
        })
    }

    /// The path of `tiles(path)`, `map(path)`, `picture(path)`, `mesh(path)`, `figure(path)` or
    /// `level(path)`.
    pub fn file(&self, cx: &mut Context<'a>) -> Checked<Name> {
        let [path] = self.args else {
            let name = &self.constructor.text;
            let message = format!("`{name}` takes 1 value: the file's path");
            return cx.error(self.constructor.span, message);
        };
        self::path(cx, path)
    }

    /// The names of `stage(..)`.
    pub fn members(&self, cx: &mut Context<'a>) -> Vec<Name> {
        let mut names = Vec::new();
        for member in self.args {
            match &member.kind {
                ExprKind::Name(text) => {
                    cx.using(&self.variable.name, |cx| cx.uses.name(text));
                    names.push(Name {
                        text: text.clone(),
                        span: member.span,
                    });
                }
                _ => {
                    let what = match cx.target.kind() {
                        Kind::Flat => "`image` and `tiles` assets, and of other stages",
                        Kind::Space => "levels, figures, meshes and textures, and of other stages",
                    };
                    let message = format!("`stage` takes the names of {what}");
                    let _ = cx.error::<()>(member.span, message);
                }
            }
        }
        names
    }

    /// Requires a written type to be the one that the asset has.
    pub fn typed(&self, cx: &mut Context<'a>, found: Type) -> Checked<()> {
        let Some(written) = &self.variable.ty else {
            return Ok(());
        };
        if cx.type_ref(written)? == (found, None) {
            return Ok(());
        }
        let name = &self.variable.name.text;
        let shown = cx.show(found);
        let message = format!("`{name}` is of type `{shown}`");
        let help = format!("write `: {shown}`, or leave the type out");
        cx.error_help(written.name.span, message, help)
    }
}

fn path(cx: &mut Context<'_>, value: &Expr) -> Checked<Name> {
    match &value.kind {
        ExprKind::Str(text) => Ok(Name {
            text: text.clone(),
            span: value.span,
        }),
        _ => cx.error(value.span, "the file's path is written as a string"),
    }
}

/// The last value of a `texture` that is mixed.
fn mix(cx: &mut Context<'_>, value: &Expr) -> Checked<Mix> {
    let named = match &value.kind {
        ExprKind::Name(name) => Mix::named(name),
        _ => None,
    };
    let message = "a texture is mixed with what is behind it by `half` or `add`";
    named.map_or_else(|| cx.error(value.span, message), Ok)
}

/// One of the numbers of an `image`, which are known without evaluating anything.
fn number(cx: &mut Context<'_>, value: &Expr) -> Checked<u32> {
    match value.kind {
        // Too large a number is refused by the same check as 0.
        ExprKind::Int(number) => Ok(u32::try_from(number).unwrap_or(0)),
        _ => cx.error(
            value.span,
            "the size of a frame, and how many are shown, are written as plain numbers",
        ),
    }
}
