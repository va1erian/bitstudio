//! Things that can be assigned.

use rivet_mir::{BinOp, Expr as Mir, GlobalId, LocalId, Stmt};
use rivet_syntax::Span;
use rivet_syntax::ast::{Binary, Expr, ExprKind, Name};

use super::{Local, Lowerer, Value};
use crate::context::{Checked, Reported, Symbol};
use crate::types::Type;

enum Slot {
    Local(LocalId),
    Global(GlobalId),
    Element(GlobalId, Mir),
}

/// A variable, a field or an element.
pub(super) struct Place {
    slot: Slot,
    ty: Type,
    /// For a field of `entity[C]`, the component the entity has to have.
    needs: Option<usize>,
}

impl Place {
    pub(super) fn read(&self) -> Value {
        let expr = match &self.slot {
            Slot::Local(id) => Mir::Local(*id),
            Slot::Global(id) => Mir::Global(*id),
            Slot::Element(id, index) => Mir::Elem(*id, Box::new(index.clone())),
        };
        Value::new(self.ty, expr)
    }

    fn write(self, value: Mir) -> Stmt {
        match self.slot {
            Slot::Local(id) => Stmt::SetLocal(id, value),
            Slot::Global(id) => Stmt::SetGlobal(id, value),
            Slot::Element(id, index) => Stmt::SetElem(id, index, value),
        }
    }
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
        let mut place = self.place(target)?;
        let mark = self.out.len();
        let right = match op {
            None => Value::new(place.ty, self.typed(value, place.ty)?),
            Some(op) => {
                let shift = matches!(op, Binary::Shl | Binary::Shr);
                let hint = if shift || place.ty == Type::Tile {
                    Type::U16
                } else {
                    place.ty
                };
                self.expr(value, Some(hint))?
            }
        };
        if let Slot::Element(id, index) = place.slot {
            // The index is what it was before the value was computed, and
            // `op=` uses it twice.
            let mut index = self.keep(mark, Value::new(Type::U16, index));
            if op.is_some() && !matches!(index.expr, Mir::Local(_) | Mir::Const(..)) {
                index = self.save(index);
            }
            place.slot = Slot::Element(id, index.expr);
        }
        self.require_component(&place);
        let result = match op {
            None => right.expr,
            Some(op) => self.combined(&place, op, right, value.span)?,
        };
        self.out.push(place.write(result));
        Ok(())
    }

    /// What `place op= right` stores. `a += f()` adds to what `a` is after
    /// `f`, as in Rust.
    fn combined(&mut self, place: &Place, op: Binary, right: Value, span: Span) -> Checked<Mir> {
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
            Binary::Shl => return Ok(self.shifted(BinOp::Shl, left, right, span)?.expr),
            Binary::Shr => return Ok(self.shifted(BinOp::Shr, left, right, span)?.expr),
            _ => return self.cx.error(span, "this operator cannot assign"),
        };
        Ok(self.arithmetic(span, op, left, right)?.expr)
    }

    fn place(&mut self, target: &'a Expr) -> Checked<Place> {
        match &target.kind {
            ExprKind::Name(name) => self.name_place(target.span, name),
            ExprKind::Field(value, field) => match self.field_place(value, field)? {
                Some((place, true)) => Ok(place),
                Some((_, false)) => self.cx.error_help(
                    target.span,
                    "this component is not mutable here",
                    "name it `name: mut Component` in the query",
                ),
                None => self.cx.error(target.span, "this cannot be assigned"),
            },
            ExprKind::Index(value, index) => self.index_place(value, index),
            _ => self.cx.error(target.span, "this cannot be assigned"),
        }
    }

    fn name_place(&mut self, span: Span, name: &str) -> Checked<Place> {
        match self.find(name) {
            Some(Local::Variable {
                id,
                ty,
                mutable: true,
            }) => {
                return Ok(Place {
                    slot: Slot::Local(id),
                    ty,
                    needs: None,
                });
            }
            Some(Local::Variable { .. }) => {
                let message = format!("`{name}` cannot change");
                let help = format!("declare it with `let mut {name}`");
                return self.cx.error_help(span, message, help);
            }
            Some(Local::Component { .. }) => {
                return self.cx.error(span, "assign the component's fields instead");
            }
            Some(Local::Broken) => return Err(Reported),
            None => {}
        }
        match self.cx.symbol(name) {
            Some(Symbol::Global(ty, id, None)) => Ok(Place {
                slot: Slot::Global(id),
                ty,
                needs: None,
            }),
            Some(Symbol::Global(..)) => self
                .cx
                .error(span, "arrays are assigned one element at a time"),
            Some(Symbol::Instance(_)) => self.cx.error(span, "assign the struct's fields instead"),
            Some(Symbol::Const(_)) => {
                let message = format!("`{name}` cannot change");
                let help = format!("to change it, declare it with `let mut {name}`");
                self.cx.error_help(span, message, help)
            }
            Some(Symbol::Unknown) => self.without_value(),
            Some(_) => self.cx.error(span, format!("`{name}` cannot change")),
            None => self.cx.error(span, format!("there is no `{name}` here")),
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
                Some(Symbol::Unknown) => return self.without_value(),
                _ => None,
            },
            ExprKind::Field(global, field) => self.instance_array(global, field),
            _ => None,
        };
        let Some((ty, id, len)) = array else {
            return self.cx.error(value.span, "this is not an array");
        };
        let index = self.array_index(index, len)?;
        Ok(Place {
            slot: Slot::Element(id, index),
            ty,
            needs: None,
        })
    }

    /// The array `global.field`.
    pub(super) fn instance_array(
        &self,
        global: &Expr,
        field: &Name,
    ) -> Option<(Type, GlobalId, u16)> {
        let ExprKind::Name(name) = &global.kind else {
            return None;
        };
        let Some(Symbol::Instance(id)) = self.cx.symbol(name) else {
            return None;
        };
        let info = self.cx.instances[id]
            .iter()
            .find(|f| f.name == field.text)?;
        Some((info.ty, info.global, info.len?))
    }

    /// `value.field` when it is a component's or a struct global's field, and whether
    /// it may be assigned.
    pub(super) fn field_place(
        &mut self,
        value: &'a Expr,
        field: &Name,
    ) -> Checked<Option<(Place, bool)>> {
        if let ExprKind::Name(name) = &value.kind {
            match self.find(name) {
                Some(Local::Component {
                    entity,
                    component,
                    mutable,
                }) => {
                    let place = self.component_field(component, Mir::Local(entity), field)?;
                    return Ok(Some((place, mutable)));
                }
                Some(Local::Broken) => return Err(Reported),
                Some(Local::Variable { .. }) => return Ok(None),
                None => {}
            }
            if let Some(Symbol::Instance(id)) = self.cx.symbol(name) {
                return self
                    .instance_field(id, name, field)
                    .map(|place| Some((place, true)));
            }
        }
        if let ExprKind::Index(entity, component) = &value.kind
            && let ExprKind::Name(name) = &component.kind
            && let Some(Symbol::Struct(id)) = self.cx.symbol(name)
        {
            let id = self.component_of(id, component.span)?;
            let entity = self.typed(entity, Type::Entity)?;
            let mut place = self.component_field(id, entity, field)?;
            place.needs = Some(id);
            return Ok(Some((place, true)));
        }
        Ok(None)
    }

    fn instance_field(&mut self, id: usize, global: &str, field: &Name) -> Checked<Place> {
        let info = self.cx.instances[id].iter().find(|f| f.name == field.text);
        match info.map(|f| (f.ty, f.global, f.len)) {
            Some((ty, global, None)) => Ok(Place {
                slot: Slot::Global(global),
                ty,
                needs: None,
            }),
            Some(_) => {
                let message = format!("`{global}.{0}` is an array; use an index", field.text);
                self.cx.error(field.span, message)
            }
            None => self.cx.error(
                field.span,
                format!("`{global}` has no field `{}`", field.text),
            ),
        }
    }

    fn component_field(&mut self, id: usize, entity: Mir, field: &Name) -> Checked<Place> {
        let info = &self.cx.components[id];
        let Some(found) = info.fields.iter().find(|f| f.name == field.text) else {
            let message = format!("`{}` has no field `{}`", info.name, field.text);
            return self.cx.error(field.span, message);
        };
        Ok(Place {
            slot: Slot::Element(found.global, entity),
            ty: found.ty,
            needs: None,
        })
    }
}
