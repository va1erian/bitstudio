//! Things that can be assigned.

use rivet_mir::{BinOp, Expr as Mir, GlobalId, LocalId, Stmt, TableId};
use rivet_syntax::Span;
use rivet_syntax::ast::{Binary, Expr, ExprKind, Name};

use super::vector::{axis, beside};
use super::whole::Stored;
use super::{Local, Lowerer, Value};
use crate::builtins;
use crate::context::{Checked, Reported, Symbol};
use crate::fold;
use crate::parts::Parts;
use crate::tables::Size;
use crate::types::Type;

#[derive(Clone)]
pub(super) enum Slot {
    Local(Parts<LocalId>),
    Global(Parts<GlobalId>),
    Element(Parts<GlobalId>, Mir),
    /// An element of a constant, which nothing writes to.
    Table(Parts<TableId>, Mir),
    /// A constant.
    Known(Parts<i32>),
}

impl Slot {
    pub(super) fn index(&self) -> Option<&Mir> {
        match self {
            Slot::Element(_, index) | Slot::Table(_, index) => Some(index),
            Slot::Local(_) | Slot::Global(_) | Slot::Known(_) => None,
        }
    }

    /// The same with `index`, which has the same value, in place of its own.
    pub(super) fn at(self, index: &Mir) -> Slot {
        match self {
            Slot::Element(id, _) => Slot::Element(id, index.clone()),
            Slot::Table(id, _) => Slot::Table(id, index.clone()),
            other => other,
        }
    }
}

/// Why something that is stored cannot be assigned.
#[derive(Clone)]
pub(super) enum Fixed {
    /// A query names its component without `mut`.
    Component,
    /// So does the `let` of this name.
    Variable(String),
    Constant(String),
}

/// A variable, a field or an element.
pub(super) struct Place {
    pub(super) slot: Slot,
    pub(super) ty: Type,
    /// For a field of `entity[C]`, the component the entity has to have.
    pub(super) needs: Option<usize>,
    pub(super) fixed: Option<Fixed>,
}

impl Place {
    /// One that can be assigned.
    fn new(ty: Type, slot: Slot) -> Place {
        Place {
            slot,
            ty,
            needs: None,
            fixed: None,
        }
    }

    pub(super) fn read(&self) -> Value {
        let ty = self.ty;
        let parts = match &self.slot {
            Slot::Local(id) => id.map(Mir::Local),
            Slot::Global(id) => id.map(Mir::Global),
            Slot::Element(id, index) => id.map(|id| Mir::Elem(id, Box::new(index.clone()))),
            Slot::Table(id, index) => id.map(|id| Mir::Table(id, Box::new(index.clone()))),
            Slot::Known(parts) => return Value::known_parts(ty, *parts),
        };
        Value { ty, parts }
    }

    pub(super) fn write(self, value: Parts<Mir>) -> Parts<Stmt> {
        match self.slot {
            Slot::Local(id) => id.zip(value).map(|(id, part)| Stmt::SetLocal(id, part)),
            Slot::Global(id) => id.zip(value).map(|(id, part)| Stmt::SetGlobal(id, part)),
            Slot::Element(id, index) => {
                let set = |(id, part)| Stmt::SetElem(id, index.clone(), part);
                id.zip(value).map(set)
            }
            Slot::Table(..) | Slot::Known(_) => unreachable!("`changeable` refused a constant"),
        }
    }

    /// Whether an expression reads one of the first `count` parts, or an element of
    /// their arrays.
    pub(super) fn is_read_by(&self, expr: &Mir, count: usize) -> bool {
        fold::any(expr, &mut |e| match (&self.slot, e) {
            (Slot::Local(ids), Mir::Local(read)) => {
                ids.into_iter().take(count).any(|id| id == *read)
            }
            (Slot::Global(ids), Mir::Global(read))
            | (Slot::Element(ids, _), Mir::Elem(read, _)) => {
                ids.into_iter().take(count).any(|id| id == *read)
            }
            _ => false,
        })
    }

    /// The place of one number of a `vec`.
    pub(super) fn part(self, axis: usize) -> Place {
        let slot = match self.slot {
            Slot::Local(id) => Slot::Local(only(id, axis)),
            Slot::Global(id) => Slot::Global(only(id, axis)),
            Slot::Element(id, index) => Slot::Element(only(id, axis), index),
            Slot::Table(id, index) => Slot::Table(only(id, axis), index),
            Slot::Known(parts) => Slot::Known(only(parts, axis)),
        };
        Place {
            slot,
            ty: Type::Fix,
            ..self
        }
    }
}

fn only<T>(parts: Parts<T>, axis: usize) -> Parts<T> {
    let part = parts.into_iter().nth(axis);
    Parts::One(part.expect("only a `vec` has fields"))
}

impl<'a> Lowerer<'_, 'a> {
    /// Comes right before a place is read or written: what happens in between
    /// could take the component from the entity.
    pub(super) fn require_component(&mut self, place: &Place) {
        if let (Some(component), Slot::Element(_, entity)) = (place.needs, &place.slot) {
            self.require(entity, component);
        }
    }

    pub(super) fn assign(
        &mut self,
        target: &'a Expr,
        op: Option<Binary>,
        value: &'a Expr,
    ) -> Checked<()> {
        let mut place = match self.stored(target)? {
            Some(Stored::Whole(whole)) => {
                return self.assign_struct(target.span, whole, op, value);
            }
            found => self.place_of(target, found)?,
        };
        let mark = self.out.len();
        let right = match op {
            None => self.typed(value, place.ty)?,
            Some(op) => {
                let shift = matches!(op, Binary::Shl | Binary::Shr);
                let hint = if shift {
                    Type::U16
                } else {
                    beside(place.ty, op)
                };
                self.expr(value, Some(hint))?
            }
        };
        if let Slot::Element(id, index) = place.slot {
            // The index is what it was before the value was computed, and
            // `op=` uses it twice.
            let mut index = self.keep(mark, Value::new(Type::U16, index));
            if (op.is_some() || place.ty == Type::Vec) && !is_simple(index.parts.as_ref().one()) {
                index = self.save(index);
            }
            place.slot = Slot::Element(id, index.one());
        }
        self.require_component(&place);
        let result = match op {
            None => right,
            Some(op) => self.combined(&place, op, right, value.span)?,
        };
        if result.ty == Type::Never {
            return Ok(());
        }
        let result = self.untangled(&place, result);
        self.out.extend(place.write(result.parts));
        Ok(())
    }

    /// Saves a value that is about to be written part by part, if one of its parts reads
    /// what is written before it.
    pub(super) fn untangled(&mut self, place: &Place, value: Value) -> Value {
        let parts = value.parts.as_ref().into_iter().zip(0..);
        let mut tangled = false;
        for (part, before) in parts {
            tangled |= place.is_read_by(part, before);
        }
        if tangled { self.save(value) } else { value }
    }

    /// What `place op= right` stores. `a += f()` adds to what `a` is after
    /// `f`, as in Rust.
    fn combined(&mut self, place: &Place, op: Binary, right: Value, span: Span) -> Checked<Value> {
        let left = place.read();
        let op = match op {
            Binary::Add => BinOp::Add,
            Binary::Sub => BinOp::Sub,
            Binary::Mul => BinOp::Mul,
            Binary::Div => BinOp::Div,
            Binary::Rem => BinOp::Rem,
            Binary::BitAnd => BinOp::And,
            Binary::BitOr => BinOp::Or,
            Binary::BitXor => BinOp::Xor,
            Binary::Shl => return self.shifted(BinOp::Shl, left, right, span),
            Binary::Shr => return self.shifted(BinOp::Shr, left, right, span),
            _ => return self.cx.error(span, "this operator cannot assign"),
        };
        self.arithmetic(span, op, left, right)
    }

    fn place(&mut self, target: &'a Expr) -> Checked<Place> {
        let found = self.stored(target)?;
        self.place_of(target, found)
    }

    /// The place to assign that `target` is, for which [`Lowerer::stored`] has `found` this.
    fn place_of(&mut self, target: &'a Expr, found: Option<Stored>) -> Checked<Place> {
        match (found, &target.kind) {
            (Some(Stored::One(place)), _) => {
                self.changeable(place.fixed.as_ref(), target.span)?;
                Ok(place)
            }
            (Some(Stored::Whole(whole)), _) => self.not_one(target.span, whole.strct),
            (None, ExprKind::Name(name)) => self.name_place(target.span, name),
            (None, ExprKind::Field(value, field)) => self.part_place(target.span, value, field),
            (None, ExprKind::Index(value, index)) => self.index_place(value, index),
            _ => self.cx.error(target.span, "this cannot be assigned"),
        }
    }

    /// Reports why something cannot be assigned, if it cannot.
    pub(super) fn changeable(&mut self, fixed: Option<&Fixed>, span: Span) -> Checked<()> {
        match fixed {
            None => Ok(()),
            Some(Fixed::Component) => self.cx.error_help(
                span,
                "this component is not mutable here",
                "name it `name: mut Component` in the query",
            ),
            Some(Fixed::Variable(name)) => {
                let message = format!("`{name}` cannot change");
                let help = format!("declare it with `let mut {name}`");
                self.cx.error_help(span, message, help)
            }
            Some(Fixed::Constant(name)) => self.cx.error(span, format!("`{name}` is a constant")),
        }
    }

    /// The variable that `target` is, and which element of it, for what is saved.
    pub(super) fn kept_place(&mut self, target: &'a Expr) -> Checked<(GlobalId, Option<Mir>)> {
        match self.place(target)?.slot {
            Slot::Global(Parts::One(id)) => Ok((id, None)),
            Slot::Element(Parts::One(id), index) => Ok((id, Some(index))),
            _ => self
                .cx
                .error(target.span, "only a variable of the game is saved"),
        }
    }

    /// `place.x`, a number of a `vec`.
    fn part_place(&mut self, span: Span, whole: &'a Expr, field: &Name) -> Checked<Place> {
        let holds = matches!(
            whole.kind,
            ExprKind::Name(_) | ExprKind::Field(..) | ExprKind::Index(..)
        );
        if let Some(axis) = axis(field).filter(|_| holds) {
            let whole = self.place(whole)?;
            if whole.ty == Type::Vec {
                return Ok(whole.part(axis));
            }
        }
        self.cx.error(span, "this cannot be assigned")
    }

    fn name_place(&mut self, span: Span, name: &str) -> Checked<Place> {
        match self.find(name) {
            Some(Local::Variable {
                id,
                ty,
                mutable: true,
            }) => return Ok(Place::new(ty, Slot::Local(id))),
            Some(Local::Variable { .. } | Local::Known(..)) => {
                self.changeable(Some(&Fixed::Variable(name.into())), span)?;
            }
            Some(Local::Component { .. } | Local::Struct { .. }) => {
                unreachable!("`stored` finds structs")
            }
            Some(Local::Broken) => return Err(Reported),
            None => {}
        }
        match self.cx.symbol(name) {
            Some(Symbol::Global(ty, id, None)) => Ok(Place::new(ty, Slot::Global(id))),
            Some(Symbol::Global(..) | Symbol::Instance(_)) => self
                .cx
                .error(span, "arrays are assigned one element at a time"),
            Some(Symbol::Const(_)) => {
                let message = format!("`{name}` cannot change");
                let help = format!("to change it, declare it with `let mut {name}`");
                self.cx.error_help(span, message, help)
            }
            Some(Symbol::Unknown) => self.without_value(),
            Some(_) => self.cx.error(span, format!("`{name}` cannot change")),
            None => self.not_here(span, name),
        }
    }

    /// `array[index]` of a variable.
    pub(super) fn index_place(&mut self, value: &'a Expr, index: &'a Expr) -> Checked<Place> {
        let array = match &value.kind {
            ExprKind::Name(name) if self.find(name).is_none() => match self.cx.symbol(name) {
                Some(Symbol::Global(ty, id, Some(len))) => Some((ty, id, len)),
                Some(Symbol::Const(_)) => {
                    return self.cx.error(value.span, format!("`{name}` is a constant"));
                }
                _ => None,
            },
            _ => self.array_field(value),
        };
        let Some((ty, id, len)) = array else {
            // A name that is not there is the mistake, rather than what it would be.
            self.expr(value, None)?;
            return self.cx.error(value.span, "this is not an array");
        };
        let index = self.array_index(index, len)?;
        Ok(Place::new(ty, Slot::Element(id, index)))
    }

    /// The array `global.field`, or one in a struct in it, such as `global.a.field`.
    pub(super) fn array_field(&self, value: &Expr) -> Option<(Type, Parts<GlobalId>, Size)> {
        let mut names = Vec::new();
        let mut root = value;
        while let ExprKind::Field(value, field) = &root.kind {
            names.push(field.text.as_str());
            root = value;
        }
        let ExprKind::Name(name) = &root.kind else {
            return None;
        };
        let Some(Symbol::Instance(id)) = self.cx.symbol(name).filter(|_| self.find(name).is_none())
        else {
            return None;
        };
        let instance = &self.cx.instances[id];
        names.reverse();
        let path = names.join(".");
        let info = instance.fields.iter().find(|f| f.name == path)?;
        // The length of an array of structs is not that of a field.
        let len = info.len.filter(|_| instance.len.is_none())?;
        Some((info.ty, info.global, len))
    }

    /// The variable of the prelude behind `object.field`, if it may be assigned.
    pub(super) fn object_place(&mut self, value: &Expr, field: &Name) -> Option<Place> {
        let object = self.object(value)?;
        let variable = builtins::object_variable(object, &field.text)?;
        match self.cx.symbol(variable) {
            Some(Symbol::Global(ty, id, None)) => Some(Place::new(ty, Slot::Global(id))),
            _ => None,
        }
    }
}

/// Whether to compute it twice costs no more than to save it.
pub(super) fn is_simple(index: &Mir) -> bool {
    matches!(index, Mir::Local(_) | Mir::Const(..))
}
