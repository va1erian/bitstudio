//! Entities: queries, spawning and components.
//!
//! An entity is a slot number. Every component field is an array with one
//! element per slot, and `__mask` holds which components a slot has: bit 0
//! means that the slot is in use, the others stand for components. Programs
//! with more than fifteen components continue in `__more`.
//!
//! Slots come in groups of [`GROUP`]. For each, `__group_mask` and `__group_more` have the
//! components that some slot of it may have, so a query steps over a whole group in the
//! time of one slot. That is what makes entities cheap that a query does not want.

use rivet_mir::{BinOp, CmpOp, Expr as Mir, GlobalId, Kind, LocalId, LogicOp, Stmt, Ty};
use rivet_syntax::Span;
use rivet_syntax::ast::{Block, Expr, ExprKind, Name, Query};

use super::{Local, Lowerer, Value};
use crate::context::{Checked, Symbol};
use crate::fold;
use crate::nearest::Wanted;
use crate::parts::Parts;
use crate::types::{NO_ENTITY, Type};

/// The slots of a group, a power of two.
pub const GROUP: u16 = 8;

/// The arrays with the masks of the slots, and those with the masks of the groups.
const SLOT_MASKS: [&str; 2] = ["__mask", "__more"];
const GROUP_MASKS: [&str; 2] = ["__group_mask", "__group_more"];

/// The bits of the first and of the second mask word.
fn words(mask: u32) -> [u16; 2] {
    [mask as u16, (mask >> 16) as u16]
}

/// The group of a slot.
fn group_of(slot: Mir) -> Mir {
    let shift = fold::u16(GROUP.trailing_zeros() as u16);
    fold::binary(BinOp::Shr, Ty::U16, slot, shift)
}

impl<'a> Lowerer<'_, 'a> {
    pub(super) fn component(&mut self, name: &Name) -> Checked<usize> {
        match self.cx.symbol(&name.text) {
            Some(Symbol::Struct(id)) => self.component_of(id, name.span),
            _ => {
                let message = format!("there is no component `{}`", name.text);
                self.cx
                    .unknown(&name.text, name.span, Wanted::Struct, message)
            }
        }
    }

    /// The component that entities make of a struct. Values that are known
    /// when the program is compiled have no entities.
    pub(super) fn component_of(&mut self, id: usize, span: Span) -> Checked<usize> {
        if self.cx.symbol("__mask").is_none() {
            let message = "this must be known when the program is compiled";
            return self.cx.error(span, message);
        }
        self.cx.component(id, span)
    }

    fn bit(&self, component: usize) -> u32 {
        1 << self.cx.components[component].bit
    }

    /// An element of one of the mask arrays.
    fn mask_word(&self, array: &str, entity: Mir) -> Mir {
        match self.cx.symbol(array) {
            Some(Symbol::Global(_, Parts::One(id), _)) => Mir::Elem(id, Box::new(entity)),
            _ => unreachable!("the prelude declares {array}"),
        }
    }

    /// Whether `entity` has all of `with` and none of `without`.
    fn has_exactly(&self, entity: &Mir, with: u32, without: u32) -> Mir {
        self.masks_match(SLOT_MASKS, entity, with, without)
    }

    /// Whether the masks at `index` have all of `with` and none of `without`.
    fn masks_match(&self, arrays: [&str; 2], index: &Mir, with: u32, without: u32) -> Mir {
        let mut test = fold::bool(true);
        let parts = words(with).into_iter().zip(words(without));
        for (array, (with, without)) in arrays.into_iter().zip(parts) {
            if with | without != 0 {
                let word = self.mask_word(array, index.clone());
                let bits = fold::binary(BinOp::And, Ty::U16, word, fold::u16(with | without));
                let matches = fold::compare(CmpOp::Eq, Ty::U16, bits, fold::u16(with));
                test = fold::logic(LogicOp::And, test, matches);
            }
        }
        test
    }

    /// Before `entity[C]`: on the PC an entity that does not have `C`, or is
    /// gone, stops the program. `none` is left to the check of the index, and
    /// consoles check nothing.
    pub(super) fn require(&mut self, entity: &Mir, component: usize) {
        if self.cx.target.is_console() {
            return;
        }
        let limit = fold::u16(self.cx.entities);
        let inside = fold::compare(CmpOp::Lt, Ty::U16, entity.clone(), limit);
        let missing = self.has_exactly(entity, 0, self.bit(component));
        let test = fold::logic(LogicOp::And, inside, missing);
        let name = &self.cx.components[component].name;
        let fail = Stmt::Fail(format!("the entity has no `{name}`"));
        self.out.push(Stmt::If(test, vec![fail], Vec::new()));
    }

    pub(super) fn query(&mut self, at: Span, query: &'a Query, body: &'a Block) -> Checked<()> {
        // Before the body, which may use again any local that is free by then.
        let [entity, group, end] = std::array::from_fn(|_| self.local(Ty::U16));
        if let Some(name) = &query.entity {
            let variable = Local::Variable {
                id: Parts::One(entity),
                ty: Type::Entity,
                mutable: false,
            };
            self.bind(&name.text, variable);
        }
        let filter = self.bind_query(query, body, entity);
        let body = self.loop_body(body);
        let (with, without) = filter?;
        self.record_query(at, query);
        let body = leaving_groups(body, group);
        let matches = self.has_exactly(&Mir::Local(entity), with, without);
        let visit = Stmt::If(matches, body, Vec::new());
        self.each_slot([entity, group, end], with, visit);
        Ok(())
    }

    /// Runs `visit` for each slot of every group in use that may have all of `with`. The
    /// locals are for the slot, its group and the end of that.
    fn each_slot(&mut self, [entity, group, end]: [LocalId; 3], with: u32, visit: Stmt) {
        let Some(Symbol::Global(_, Parts::One(groups), _)) = self.cx.symbol("__groups") else {
            unreachable!("the prelude declares __groups");
        };
        let below = |local, limit| fold::compare(CmpOp::Lt, Ty::U16, Mir::Local(local), limit);
        let next = |local| {
            let next = fold::binary(BinOp::Add, Ty::U16, Mir::Local(local), fold::u16(1));
            vec![Stmt::SetLocal(local, next)]
        };
        let shift = fold::u16(GROUP.trailing_zeros() as u16);
        let first = fold::binary(BinOp::Shl, Ty::U16, Mir::Local(group), shift);
        let past = fold::binary(BinOp::Add, Ty::U16, first.clone(), fold::u16(GROUP));
        let slots = vec![
            Stmt::SetLocal(end, past),
            // Right before the loop, which is where a backend looks for the start of one.
            Stmt::SetLocal(entity, first),
            Stmt::Loop {
                cond: Some(below(entity, Mir::Local(end))),
                body: vec![visit],
                step: next(entity),
            },
        ];
        let wanted = self.masks_match(GROUP_MASKS, &Mir::Local(group), with, 0);
        self.out.push(Stmt::SetLocal(group, fold::u16(0)));
        self.out.push(Stmt::Loop {
            cond: Some(below(group, Mir::Global(groups))),
            body: vec![Stmt::If(wanted, slots, Vec::new())],
            step: next(group),
        });
    }

    /// Binds a query's names; the result is the masks to test.
    fn bind_query(
        &mut self,
        query: &'a Query,
        body: &Block,
        entity: LocalId,
    ) -> Checked<(u32, u32)> {
        let names = query.with.iter().filter_map(|b| b.name.as_ref());
        self.distinct(query.entity.iter().chain(names));
        let mut with = 1;
        let mut without = 0;
        let mut result = Ok(());
        for binding in &query.with {
            let component = self.component(&binding.component);
            if let Ok(id) = component {
                with |= self.bit(id);
            }
            if let Some(name) = &binding.name {
                let mutable = binding.mutable;
                let local = component.map_or(Local::Broken, |component| Local::Component {
                    entity,
                    component,
                    mutable,
                });
                self.bind(&name.text, local);
            }
            result = result.and(component.map(|_| ()));
        }
        for name in &query.without {
            let component = self.component(name);
            if let Ok(id) = component {
                without |= self.bit(id);
            }
            result = result.and(component.map(|_| ()));
        }
        result?;
        if query.with.is_empty() {
            let span = query.without.first().or(query.entity.as_ref());
            let span = span.map_or(body.span, |name| name.span);
            return self
                .cx
                .error(span, "a query needs a component that must be there");
        }
        if with & without != 0 {
            let span = query.without[0].span;
            return self
                .cx
                .error(span, "no entity can both have and not have a component");
        }
        Ok((with, without))
    }

    /// Checks the picture in the `@place` of a function with these parameters, which
    /// only an editor uses.
    pub fn check_look(mut self, params: &[(&'a Name, Type)], look: &'a [Expr]) -> Checked<()> {
        for (name, ty) in params {
            let id = Parts::of(*ty, || self.local(ty.mir()));
            let (ty, mutable) = (*ty, false);
            self.bind(&name.text, Local::Variable { id, ty, mutable });
        }
        let wanted: &[Type] = match self.cx.target.kind() {
            Kind::Flat => &[Type::Image, Type::U8, Type::I16, Type::I16],
            Kind::Space => {
                let Some(first) = look.first() else {
                    return Ok(());
                };
                match self.expr(first, None)?.ty {
                    Type::Texture => &[Type::Texture, Type::U8, Type::Fix],
                    Type::Figure => &[Type::Figure, Type::U16],
                    _ => &[Type::Mesh, Type::U16],
                }
            }
        };
        if let Some(more) = look.get(wanted.len()) {
            let message = "`@place` takes a life, and then a mesh or a figure and a yaw, \
                           or a texture, a frame and a size";
            return self.cx.error(more.span, message);
        }
        for (value, ty) in look.iter().zip(wanted) {
            self.typed(value, *ty)?;
        }
        Ok(())
    }

    /// `spawn(Component { .. }, Tag)`: a new entity, or `none`.
    pub(super) fn spawn(&mut self, at: Span, args: &'a [Expr]) -> Checked<Value> {
        let mut mask = 1;
        let mut fields = Vec::new();
        for arg in args {
            let (name, span, given) = match &arg.kind {
                ExprKind::Struct(init) => (&init.name.text, init.name.span, init.fields.as_slice()),
                ExprKind::Name(name) => (name, arg.span, [].as_slice()),
                _ => {
                    return self.cx.error_help(
                        arg.span,
                        "expected a component",
                        "write `Component { field: value }` or `Component`",
                    );
                }
            };
            let id = self.component(&Name {
                text: name.clone(),
                span,
            })?;
            if mask & self.bit(id) != 0 {
                return self.cx.error(span, format!("`{name}` is there twice"));
            }
            mask |= self.bit(id);
            fields.push((id, given));
        }
        let values = self.operands_of(&fields)?;
        // The new entity may reuse the slot that the values are read from.
        let values = self.settled(values);
        let [low, high] = words(mask);
        let args = vec![fold::u16(low), fold::u16(high)];
        let entity = self.call_prelude("__spawn", at, args)?;
        let slot = entity.parts.clone().one();
        let stmts = Self::store_fields(&slot, values);
        if !stmts.is_empty() {
            let none = Mir::Const(NO_ENTITY, Ty::U16);
            let created = fold::compare(CmpOp::Ne, Ty::U16, slot, none);
            self.out.push(Stmt::If(created, stmts, Vec::new()));
        }
        Ok(entity)
    }

    /// The values of every field of the given components, defaults included.
    fn operands_of(
        &mut self,
        inits: &[(usize, &'a [(Name, Expr)])],
    ) -> Checked<Vec<(Parts<GlobalId>, Value)>> {
        let mut given = Vec::new();
        let mut defaults = Vec::new();
        for &(id, written) in inits {
            self.cx.check_given(self.cx.components[id].strct, written)?;
            let fields = &self.cx.components[id].fields;
            for (name, value) in written {
                let field = fields.iter().find(|f| f.name == name.text);
                let field = field.expect("`check_given` found it");
                given.push((field.global, field.ty, value));
            }
            let missing = fields
                .iter()
                .filter(|f| !written.iter().any(|(name, _)| name.text == f.name));
            defaults.extend(missing.map(|f| (f.global, Value::known_parts(f.ty, f.default))));
        }
        let globals: Vec<_> = given.iter().map(|(global, ..)| *global).collect();
        let values = self.operands(given, |l, (_, ty, value)| l.typed(value, ty))?;
        let all: Vec<_> = globals.into_iter().zip(values).chain(defaults).collect();
        for &(id, written) in inits {
            self.check_movement(id, written, &all);
        }
        Ok(all)
    }

    /// Makes values independent of the components that are about to change.
    fn settled(&mut self, values: Vec<(Parts<GlobalId>, Value)>) -> Vec<(Parts<GlobalId>, Value)> {
        let settle = |(global, value): (_, Value)| {
            let reads = value.any(|e| matches!(e, Mir::Elem(..)));
            (global, if reads { self.save(value) } else { value })
        };
        values.into_iter().map(settle).collect()
    }

    /// Whether `entity` is one that exists.
    fn exists(&self, entity: &Mir) -> Mir {
        let limit = fold::u16(self.cx.entities);
        let inside = fold::compare(CmpOp::Lt, Ty::U16, entity.clone(), limit);
        fold::logic(LogicOp::And, inside, self.has_exactly(entity, 1, 0))
    }

    fn store_fields(entity: &Mir, values: Vec<(Parts<GlobalId>, Value)>) -> Vec<Stmt> {
        let parts = values.into_iter();
        let parts = parts.flat_map(|(global, value)| global.zip(value.parts));
        let store = |(global, part)| Stmt::SetElem(global, entity.clone(), part);
        parts.map(store).collect()
    }

    /// `entity.has(C)`, `add`, `remove`, `alive` and `despawn`; `None` for
    /// other names.
    pub(super) fn entity_method(
        &mut self,
        entity: Value,
        name: &Name,
        args: &'a [Expr],
    ) -> Checked<Option<Value>> {
        if name.text == "alive" && args.is_empty() {
            return self
                .call_prelude("__alive", name.span, vec![entity.one()])
                .map(Some);
        }
        if name.text == "despawn" && args.is_empty() {
            return self
                .call_prelude("__despawn", name.span, vec![entity.one()])
                .map(Some);
        }
        if !matches!(name.text.as_str(), "has" | "add" | "remove") {
            return Ok(None);
        }
        let [arg] = args else {
            return self
                .cx
                .error(name.span, format!("`{}` takes one component", name.text));
        };
        let entity = self.save(entity).one();
        if name.text == "add" {
            return self.add(entity, arg).map(Some);
        }
        let ExprKind::Name(component) = &arg.kind else {
            return self.cx.error(arg.span, "expected the name of a component");
        };
        let id = self.component(&Name {
            text: component.clone(),
            span: arg.span,
        })?;
        let bit = self.bit(id);
        if name.text == "has" {
            // `none` is not an index.
            let limit = fold::u16(self.cx.entities);
            let inside = fold::compare(CmpOp::Lt, Ty::U16, entity.clone(), limit);
            let has = self.has_exactly(&entity, bit, 0);
            let test = fold::logic(LogicOp::And, inside, has);
            return Ok(Some(Value::new(Type::Bool, test)));
        }
        let change = self.changed_mask(&entity, bit, |word, bits| {
            fold::binary(BinOp::And, Ty::U16, word, fold::u16(!bits))
        });
        self.out
            .push(Stmt::If(self.exists(&entity), change, Vec::new()));
        Ok(Some(Value::unit()))
    }

    fn add(&mut self, entity: Mir, arg: &'a Expr) -> Checked<Value> {
        let (id, values) = match &arg.kind {
            ExprKind::Struct(init) => {
                let id = self.component(&init.name)?;
                (id, self.operands_of(&[(id, &init.fields)])?)
            }
            ExprKind::Name(name) => (self.tag(name, arg.span)?, Vec::new()),
            _ => return self.cx.error(arg.span, "expected a component"),
        };
        let values = self.settled(values);
        let mut change = Self::store_fields(&entity, values);
        let set = |word, bits| fold::binary(BinOp::Or, Ty::U16, word, fold::u16(bits));
        let bit = self.bit(id);
        change.extend(self.changed_mask(&entity, bit, set));
        let group = group_of(entity.clone());
        change.extend(self.changed_word(GROUP_MASKS, group, bit, set));
        self.out
            .push(Stmt::If(self.exists(&entity), change, Vec::new()));
        Ok(Value::unit())
    }

    /// A component written without values, which must have no fields.
    fn tag(&mut self, name: &str, span: Span) -> Checked<usize> {
        let id = self.component(&Name {
            text: name.into(),
            span,
        })?;
        if self.cx.components[id].fields.is_empty() {
            return Ok(id);
        }
        let help = format!("write `{name} {{ .. }}`");
        self.cx
            .error_help(span, format!("`{name}` has fields"), help)
    }

    /// Statements that change the mask word that holds `bit`.
    fn changed_mask(&self, entity: &Mir, bit: u32, change: impl Fn(Mir, u16) -> Mir) -> Vec<Stmt> {
        self.changed_word(SLOT_MASKS, entity.clone(), bit, change)
    }

    fn changed_word(
        &self,
        arrays: [&str; 2],
        index: Mir,
        bit: u32,
        change: impl Fn(Mir, u16) -> Mir,
    ) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        for (array, bits) in arrays.into_iter().zip(words(bit)) {
            if bits != 0 {
                let word = self.mask_word(array, index.clone());
                let Mir::Elem(global, _) = &word else {
                    unreachable!("built above")
                };
                let global = *global;
                stmts.push(Stmt::SetElem(global, index.clone(), change(word, bits)));
            }
        }
        stmts
    }
}

/// The body of a query, in which every `break` out of the slots of a group leaves the
/// groups too.
fn leaving_groups(body: Vec<Stmt>, group: LocalId) -> Vec<Stmt> {
    let mut changed = Vec::with_capacity(body.len());
    for stmt in body {
        let stmt = match stmt {
            Stmt::Break => {
                // More than there are groups, and still so after a step.
                changed.push(Stmt::SetLocal(group, fold::u16(u16::MAX - 1)));
                Stmt::Break
            }
            Stmt::If(cond, then, other) => {
                let [then, other] = [then, other].map(|part| leaving_groups(part, group));
                Stmt::If(cond, then, other)
            }
            other => other,
        };
        changed.push(stmt);
    }
    changed
}
