//! Names that come from files: of meshes in levels, and of the movements and parts of
//! figures. A program writes them as strings, and they are numbers when it runs.

use rivet_mir::{Expr as Mir, GlobalId};
use rivet_syntax::ast::{Expr, ExprKind, Name};

use super::{Lowerer, Value};
use crate::context::{Checked, Reported};
use crate::parts::Parts;
use crate::types::Type;

/// A list of names that programs may write.
struct Named<'c> {
    known: &'c [String],
    /// Whether a file with some could not be read, which was reported.
    lacks_some: bool,
    /// What they are, for messages.
    what: &'static str,
    /// Who has them.
    owner: &'static str,
}

impl<'a> Lowerer<'_, 'a> {
    /// The number of the meshes of levels that have the name `value`.
    pub(super) fn switch(&mut self, value: &Expr) -> Checked<i32> {
        let named = Named {
            known: &self.cx.switches,
            lacks_some: self.cx.lacks_a_level,
            what: "mesh",
            owner: "level",
        };
        let help =
            |name: &str| format!("in the file of a level, write `name={name}` behind its place");
        let found = named.number(value, "\"door\"", help);
        self.reported(value, found)
    }

    /// `movement("walk")`: the movements of all figures that have this name.
    pub(super) fn movement(&mut self, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let [value] = args else {
            let message = "`movement` takes 1 value: the name of a movement in a figure";
            return self.cx.error(name.span, message);
        };
        let named = Named {
            known: &self.cx.figures.movements,
            lacks_some: self.cx.figures.lacks_some,
            what: "movement",
            owner: "figure",
        };
        let help =
            |name: &str| format!("in the file of a figure, write `move {name}` and its poses");
        let found = named.number(value, "\"walk\"", help);
        let number = self.reported(value, found)?;
        Ok(Value::constant(Type::Movement, number))
    }

    /// Warns if a new `Figure` is to do what its file does not have, where both are known
    /// already. `values` are those of its fields, by the arrays that they go to. Whatever is
    /// only known when the game runs is told by `__begin_movements`.
    pub(super) fn check_movement(
        &mut self,
        component: usize,
        written: &[(Name, Expr)],
        values: &[(Parts<GlobalId>, Value)],
    ) {
        let component = &self.cx.components[component];
        // A game may have a struct of its own with such fields, which plays nothing.
        if component.name != "Figure" {
            return;
        }
        let known = |name: &str, ty: Type| {
            let field = component.fields.iter().find(|field| field.name == name)?;
            let (_, value) = values.iter().find(|(global, _)| *global == field.global)?;
            match value.parts {
                Parts::One(Mir::Const(number, _)) if value.ty == ty => Some(number as usize),
                _ => None,
            }
        };
        let figure = known("figure", Type::Figure);
        let plays = known("plays", Type::Movement);
        let at = written.iter().find(|(name, _)| name.text == "plays");
        if let (Some(figure), Some(plays), Some((_, at))) = (figure, plays, at) {
            self.cx.figures.check(figure, plays, at.span);
        }
    }

    /// The number of the parts of figures that have the name `value`.
    pub(super) fn part_of_figure(&mut self, value: &Expr) -> Checked<i32> {
        let named = Named {
            known: &self.cx.figures.parts,
            lacks_some: self.cx.figures.lacks_some,
            what: "part",
            owner: "figure",
        };
        let help =
            |name: &str| format!("in the file of a figure, write `part {name}` and its place");
        let found = named.number(value, "\"hand\"", help);
        self.reported(value, found)
    }

    fn reported(&mut self, value: &Expr, found: Result<i32, Wrong>) -> Checked<i32> {
        found.or_else(|wrong| match wrong {
            Wrong::Known => Err(Reported),
            Wrong::NoName(message) => self.cx.error(value.span, message),
            Wrong::Missing(message, help) => self.cx.error_help(value.span, message, help),
        })
    }
}

/// Why there is no number.
enum Wrong {
    /// It was reported already.
    Known,
    NoName(String),
    /// A message, and what helps.
    Missing(String, String),
}

impl Named<'_> {
    fn number(
        &self,
        value: &Expr,
        example: &str,
        help: impl Fn(&str) -> String,
    ) -> Result<i32, Wrong> {
        let Named { what, owner, .. } = self;
        let ExprKind::Str(wanted) = &value.kind else {
            return Err(Wrong::NoName(format!(
                "expected the name of a {what} in a {owner}, like `{example}`"
            )));
        };
        match self.known.iter().position(|name| name == wanted) {
            Some(place) => Ok(place as i32 + 1),
            None if self.lacks_some => Err(Wrong::Known),
            None => Err(Wrong::Missing(
                format!("no {owner} has a {what} with the name `{wanted}`"),
                help(wanted),
            )),
        }
    }
}
