//! Structs that are variables, elements of arrays or components, as a whole and by their
//! fields. Each field has a place of its own, so what is done with a struct is done with
//! each of them here.

use rivet_mir::{Expr as Mir, TableId};
use rivet_syntax::Span;
use rivet_syntax::ast::{Binary, Expr, ExprKind, Name};

use super::place::{Fixed, Place, Slot, is_simple};
use super::vector::axis;
use super::{Local, Lowerer, Value};
use crate::context::{Checked, Reported, Symbol};
use crate::fold;
use crate::parts::Parts;
use crate::structs::Member;
use crate::types::Type;

/// How many fields of a struct cost a step of a computed array, which goes through all of
/// them to get one.
pub(super) const FIELDS_PER_STEP: usize = 16;

/// A struct that is stored somewhere.
pub(super) struct Whole {
    pub(super) strct: usize,
    /// What messages call it.
    shown: String,
    /// One for each of its fields, as in [`crate::structs::StructInfo::fields`]. All of an
    /// element have the same index.
    slots: Vec<Slot>,
    needs: Option<usize>,
    fixed: Option<Fixed>,
}

/// What names, fields and indexes lead to.
pub(super) enum Stored {
    Whole(Whole),
    One(Place),
    /// What a field that is stored has itself, such as the width of a map.
    Value(Value),
}

/// The value of a `let`.
pub(super) enum Given {
    One(Value),
    /// The struct and the values of its fields.
    Struct(usize, Vec<Value>),
}

impl Whole {
    fn place(&self, slot: Slot, ty: Type) -> Place {
        Place {
            slot,
            ty,
            needs: self.needs,
            fixed: self.fixed.clone(),
        }
    }

    fn index(&self) -> Option<&Mir> {
        self.slots.first()?.index()
    }

    fn at(mut self, index: &Mir) -> Whole {
        self.slots = self.slots.into_iter().map(|slot| slot.at(index)).collect();
        self
    }
}

impl<'a> Lowerer<'_, 'a> {
    /// The struct that `expr` is, or the field of one. For anything else it is `None`, and
    /// then nothing of `expr` has been computed yet.
    pub(super) fn stored(&mut self, expr: &'a Expr) -> Checked<Option<Stored>> {
        match &expr.kind {
            ExprKind::Name(name) => Ok(self.variable(name)?.map(Stored::Whole)),
            ExprKind::Index(value, index) => Ok(self.element(value, index)?.map(Stored::Whole)),
            ExprKind::Field(value, field) => match self.stored(value)? {
                Some(Stored::Whole(whole)) => self.member(whole, field).map(Some),
                Some(Stored::One(place)) => match axis(field).filter(|_| place.ty == Type::Vec) {
                    Some(axis) => Ok(Some(Stored::One(place.part(axis)))),
                    None => {
                        self.require_component(&place);
                        let field = self.value_field(place.read(), field)?;
                        Ok(Some(Stored::Value(field)))
                    }
                },
                Some(Stored::Value(value)) => {
                    let field = self.value_field(value, field)?;
                    Ok(Some(Stored::Value(field)))
                }
                None => Ok(self.object_place(value, field).map(Stored::One)),
            },
            _ => Ok(None),
        }
    }

    /// The value of what is no struct.
    pub(super) fn one_stored(&mut self, span: Span, found: Stored) -> Checked<Value> {
        match found {
            Stored::Whole(whole) => self.not_one(span, whole.strct),
            Stored::One(place) => {
                self.require_component(&place);
                Ok(place.read())
            }
            Stored::Value(value) => Ok(value),
        }
    }

    /// Reports a struct where a single value has to be.
    pub(super) fn not_one<T>(&mut self, span: Span, strct: usize) -> Checked<T> {
        let message = format!(
            "`{}` is a struct, not a single value",
            self.cx.name_of(strct)
        );
        let help = "use one of its fields; only a `let` and an assignment take all of it, and \
                    `spawn` and `add` take a `Name { .. }`";
        self.cx.error_help(span, message, help)
    }

    /// The struct that the variable `name` is, or the component that a query calls so.
    fn variable(&mut self, name: &str) -> Checked<Option<Whole>> {
        match self.find(name) {
            Some(Local::Struct { strct, at, mutable }) => Ok(Some(Whole {
                strct,
                shown: name.into(),
                slots: self.structs[at].iter().copied().map(Slot::Local).collect(),
                needs: None,
                fixed: (!mutable).then(|| Fixed::Variable(name.into())),
            })),
            Some(Local::Component {
                entity,
                component,
                mutable,
            }) => {
                let mut whole = self.component_whole(component, Mir::Local(entity));
                whole.fixed = (!mutable).then_some(Fixed::Component);
                Ok(Some(whole))
            }
            Some(Local::Broken) => Err(Reported),
            Some(Local::Variable { .. } | Local::Known(..)) => Ok(None),
            None => match self.cx.symbol(name) {
                Some(Symbol::Instance(id)) if self.cx.instances[id].len.is_none() => {
                    let instance = &self.cx.instances[id];
                    let slots = instance.fields.iter().map(|f| Slot::Global(f.global));
                    Ok(Some(Whole {
                        strct: instance.strct,
                        shown: name.into(),
                        slots: slots.collect(),
                        needs: None,
                        fixed: None,
                    }))
                }
                _ => Ok(None),
            },
        }
    }

    /// Whether `value` is a global array, or one in a global that is a struct.
    fn is_array(&mut self, value: &Expr) -> Checked<bool> {
        if self.array_field(value).is_some() {
            return Ok(true);
        }
        let ExprKind::Name(name) = &value.kind else {
            return Ok(false);
        };
        if self.find(name).is_some() {
            return Ok(false);
        }
        Ok(match self.global_symbol(name)? {
            Some(Symbol::Global(_, _, len)) => len.is_some(),
            Some(Symbol::Instance(id)) => self.cx.instances[id].len.is_some(),
            Some(Symbol::Table(..) | Symbol::StructTable(_)) => true,
            _ => false,
        })
    }

    /// `array[index]` of an array of structs, or `entity[Component]`.
    pub(super) fn element(&mut self, value: &'a Expr, index: &'a Expr) -> Checked<Option<Whole>> {
        if let ExprKind::Name(name) = &index.kind
            && let Some(Symbol::Struct(id)) = self.cx.symbol(name)
            // A variable may have the name of a struct, and an array has no components.
            && (self.find(name).is_none() || !self.is_array(value)?)
        {
            let component = self.component_of(id, index.span)?;
            let entity = self.number(value, Type::Entity)?;
            let mut whole = self.component_whole(component, entity);
            whole.needs = Some(component);
            return Ok(Some(whole));
        }
        let ExprKind::Name(name) = &value.kind else {
            return Ok(None);
        };
        if self.find(name).is_some() {
            return Ok(None);
        }
        let symbol = self.global_symbol(name)?;
        let (strct, len) = match symbol {
            Some(Symbol::Instance(id)) => (self.cx.instances[id].strct, self.cx.instances[id].len),
            Some(Symbol::StructTable(id)) => {
                let table = &self.cx.struct_tables[id];
                (table.strct, Some(table.len))
            }
            _ => return Ok(None),
        };
        let Some(len) = len else {
            return Ok(None);
        };
        let index_span = index.span;
        let index = self.array_index(index, len)?;
        let (slots, fixed) = match symbol {
            Some(Symbol::StructTable(id)) => {
                let fixed = Fixed::Constant(name.into());
                (self.table_slots(id, &index), Some(fixed))
            }
            Some(Symbol::Instance(id)) => (self.instance_slots(id, &index), None),
            _ => unreachable!("it is an array of structs"),
        };
        self.work(slots.len() / FIELDS_PER_STEP, index_span)?;
        Ok(Some(Whole {
            strct,
            shown: self.cx.name_of(strct).into(),
            slots,
            needs: None,
            fixed,
        }))
    }

    /// The fields of a variable that is an array of structs, at `index`.
    fn instance_slots(&self, id: usize, index: &Mir) -> Vec<Slot> {
        let fields = self.cx.instances[id].fields.iter();
        let slots = fields.map(|field| Slot::Element(field.global, index.clone()));
        slots.collect()
    }

    /// The same for a constant, whose elements may be known.
    fn table_slots(&self, id: usize, index: &Mir) -> Vec<Slot> {
        let at = fold::constant(index);
        let slot = |tables: &Parts<TableId>| match at {
            Some(at) => Slot::Known(tables.map(|id| self.cx.tables[id.index()].data[at as usize])),
            None => Slot::Table(*tables, index.clone()),
        };
        let fields = self.cx.struct_tables[id].fields.iter();
        fields.map(slot).collect()
    }

    fn component_whole(&self, component: usize, entity: Mir) -> Whole {
        let info = &self.cx.components[component];
        let slots = info.fields.iter();
        let slots = slots.map(|f| Slot::Element(f.global, entity.clone()));
        Whole {
            strct: info.strct,
            shown: info.name.into(),
            slots: slots.collect(),
            needs: None,
            fixed: None,
        }
    }

    /// `whole.field`
    fn member(&mut self, mut whole: Whole, field: &Name) -> Checked<Stored> {
        let info = &self.cx.structs[whole.strct];
        match info.member(&field.text) {
            Some(Member::Field(at)) if info.fields[at].len.is_some() => {
                let message = format!(
                    "`{}.{1}` is an array; use an index",
                    whole.shown, field.text
                );
                self.cx.error(field.span, message)
            }
            Some(Member::Field(at)) => {
                let slot = whole.slots.swap_remove(at);
                Ok(Stored::One(whole.place(slot, info.fields[at].ty)))
            }
            Some(Member::Struct { strct, at }) => {
                let count = self.cx.structs[strct].fields.len();
                Ok(Stored::Whole(Whole {
                    strct,
                    shown: self.cx.name_of(strct).into(),
                    slots: whole.slots.drain(at..at + count).collect(),
                    ..whole
                }))
            }
            None => {
                let help = self.cx.meant(&field.text, info.names());
                let message = format!("`{}` has no field `{}`", whole.shown, field.text);
                self.cx.error_maybe_help(field.span, message, help)
            }
        }
    }

    /// The value of a `let` that does not name its type.
    pub(super) fn given_value(&mut self, value: &'a Expr) -> Checked<Given> {
        if let ExprKind::Struct(init) = &value.kind {
            let strct = self.cx.struct_called(&init.name)?;
            let values = self.struct_value(value, strct)?;
            return Ok(Given::Struct(strct, values));
        }
        match self.stored(value)? {
            Some(Stored::Whole(whole)) => {
                let strct = whole.strct;
                let values = self.fields_of(value.span, whole)?;
                Ok(Given::Struct(strct, values))
            }
            Some(found) => self.one_stored(value.span, found).map(Given::One),
            None => self.expr(value, None).map(Given::One),
        }
    }

    /// The fields of `value`, which has to be the struct `strct`.
    pub(super) fn struct_value(&mut self, value: &'a Expr, strct: usize) -> Checked<Vec<Value>> {
        if let ExprKind::Struct(init) = &value.kind {
            let found = self.cx.struct_called(&init.name)?;
            self.cx.same_struct(found, strct, value)?;
            self.can_be_copied(strct, value.span)?;
            return self.literal(strct, &init.fields);
        }
        let found = match self.stored(value)? {
            Some(Stored::Whole(whole)) => {
                self.cx.same_struct(whole.strct, strct, value)?;
                return self.fields_of(value.span, whole);
            }
            Some(found) => self.one_stored(value.span, found)?,
            None => self.expr(value, None)?,
        };
        let [wanted, found] = [self.cx.name_of(strct).to_owned(), self.cx.show(found.ty)];
        let message = format!("expected `{wanted}`, found `{found}`");
        self.cx.error(value.span, message)
    }

    /// The values of all fields of `Name { field: value, .. }`, defaults included.
    pub(super) fn literal(
        &mut self,
        strct: usize,
        given: &'a [(Name, Expr)],
    ) -> Checked<Vec<Value>> {
        self.cx.check_given(strct, given)?;
        let fields = self.cx.structs[strct].fields.iter();
        let default = |init: &Vec<i32>| init.first().copied().unwrap_or(0);
        let mut all: Vec<Value> = fields
            .map(|field| Value::known_parts(field.ty, field.init.as_ref().map(default)))
            .collect();
        let mut places = Vec::new();
        let values = self.operand_lists(given, |l, (name, value)| {
            // One whose type is wrong is not there, which was reported.
            match l.cx.structs[strct].member(&name.text).ok_or(Reported)? {
                Member::Field(at) => {
                    places.push(at);
                    let ty = l.cx.structs[strct].fields[at].ty;
                    Ok(vec![l.typed(value, ty)?])
                }
                Member::Struct { strct, at } => {
                    let values = l.struct_value(value, strct)?;
                    places.extend(at..at + values.len());
                    Ok(values)
                }
            }
        })?;
        for (at, value) in places.into_iter().zip(values) {
            all[at] = value;
        }
        Ok(all)
    }

    /// Reads all fields of a struct. What its index costs is paid once.
    fn fields_of(&mut self, span: Span, whole: Whole) -> Checked<Vec<Value>> {
        self.can_be_copied(whole.strct, span)?;
        let whole = self.with_simple_index(whole);
        self.require_whole(&whole);
        let places = self.places(whole).into_iter();
        Ok(places.map(|place| place.read()).collect())
    }

    /// The places of all fields.
    fn places(&self, mut whole: Whole) -> Vec<Place> {
        let slots = std::mem::take(&mut whole.slots).into_iter();
        let fields = self.cx.structs[whole.strct].fields.iter();
        let places = slots
            .zip(fields)
            .map(|(slot, field)| whole.place(slot, field.ty));
        places.collect()
    }

    /// Saves an index that more than one read or write needs.
    fn with_simple_index(&mut self, whole: Whole) -> Whole {
        // A `vec` alone is three numbers.
        let is_single = self.cx.numbers_in(whole.strct) <= 1;
        match whole.index().cloned() {
            Some(index) if !is_single && !is_simple(&index) => {
                let index = self.save(Value::new(Type::U16, index)).one();
                whole.at(&index)
            }
            _ => whole,
        }
    }

    fn require_whole(&mut self, whole: &Whole) {
        if let (Some(component), Some(entity)) = (whole.needs, whole.index()) {
            self.require(entity, component);
        }
    }

    /// Only what has as many locals as fields can be copied, if there is room for them.
    fn can_be_copied(&mut self, strct: usize, span: Span) -> Checked<()> {
        if self.cx.has_array(strct) {
            let message = format!(
                "`{}` has an array, so it cannot be copied as a whole",
                self.cx.name_of(strct)
            );
            return self.cx.error(span, message);
        }
        self.room_for_locals(self.cx.numbers_in(strct), span)
    }

    /// `to = value;` where `to`, written at `span`, is a struct.
    pub(super) fn assign_struct(
        &mut self,
        span: Span,
        to: Whole,
        op: Option<Binary>,
        value: &'a Expr,
    ) -> Checked<()> {
        self.changeable(to.fixed.as_ref(), span)?;
        if op.is_some() {
            return self.not_one(span, to.strct);
        }
        self.can_be_copied(to.strct, span)?;
        let mark = self.out.len();
        let values = self.struct_value(value, to.strct)?;
        let to = match to.index().cloned() {
            // It is what it was before the value was computed.
            Some(index) => {
                let index = self.keep(mark, Value::new(Type::U16, index)).one();
                self.with_simple_index(to.at(&index))
            }
            None => to,
        };
        self.require_whole(&to);
        let places = self.places(to);
        let values = self.apart(&places, values);
        for (place, value) in places.into_iter().zip(values) {
            self.out.extend(place.write(value.parts));
        }
        Ok(())
    }

    /// Saves each value that reads what is written before it.
    fn apart(&mut self, places: &[Place], values: Vec<Value>) -> Vec<Value> {
        let mut settled = Vec::new();
        for (at, value) in values.into_iter().enumerate() {
            let reads = |part: &Mir| places[..at].iter().any(|before| before.is_read_by(part, 3));
            let is_late = value.parts.as_ref().into_iter().any(reads);
            settled.push(if is_late {
                self.save(value)
            } else {
                self.untangled(&places[at], value)
            });
        }
        settled
    }
}
