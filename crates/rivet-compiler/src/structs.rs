//! Structs and global variables. A struct is only a list of fields until it is
//! used: by entities, which makes it a component, or as the value of a global,
//! which makes a global of each of its fields. An array of structs is an array for
//! each field, so that the machines know nothing of structs.

use rivet_mir::TableId;
use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, ExprKind, Field, Name, Saved, Variable};

use crate::context::{
    Checked, ComponentInfo, Context, FieldInfo, MAX_CONSTANT_CHAIN, Reported, Symbol,
};
use crate::limits::numbers;
use crate::parts::Parts;
use crate::tables::Size;
use crate::types::{NO_ENTITY, Type};

/// Component masks have 32 bits, one of which means "alive".
const MAX_COMPONENTS: usize = 31;

/// The most fields of a struct that has others in it, theirs included. Few lines could
/// otherwise make any number of them.
const MAX_FIELDS: usize = 256;

/// A declared struct.
pub struct StructInfo<'a> {
    pub name: &'a Name,
    /// The fields as they are written.
    pub written: &'a [Field],
    /// Filled by [`Context::resolve_struct`]. A field that is a struct is not among them, but
    /// has its own here, one after the other.
    pub fields: Vec<StructField<'a>>,
    /// Those that are structs.
    inner: Vec<Inner<'a>>,
    state: State,
    /// Its number as a component, once entities use it; or that it cannot
    /// be one, which has then been reported.
    pub component: Option<Checked<usize>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Waiting,
    Resolving,
    Done,
}

pub struct StructField<'a> {
    /// `x`, or `home.x` for the `x` of a field `home` that is a struct.
    pub name: String,
    pub ty: Type,
    /// The length of an array.
    pub len: Option<Size>,
    /// The default: one value, or an array's elements; empty means zeros.
    /// Never empty for an `Entity`, as 0 is one.
    pub init: Parts<Vec<i32>>,
    /// Whether a saved game keeps it, where the struct is a variable.
    pub saved: Option<&'a Saved>,
}

/// A field that is a struct.
struct Inner<'a> {
    name: &'a str,
    member: Member,
}

/// What the name of a field stands for.
#[derive(Clone, Copy)]
pub enum Member {
    /// The field at this place among [`StructInfo::fields`].
    Field(usize),
    /// A struct, and where its fields begin.
    Struct { strct: usize, at: usize },
}

/// A variable that is a struct or an array of them: a global for each field.
pub struct Instance {
    pub strct: usize,
    /// How many structs an array has.
    pub len: Option<Size>,
    pub fields: Vec<FieldInfo>,
}

/// A constant array of structs: a table for each field.
pub struct StructTable {
    pub strct: usize,
    pub len: Size,
    pub fields: Vec<Parts<TableId>>,
}

/// The type, the length and the elements that a variable begins with.
type Initial = (Type, Option<Size>, Parts<Vec<i32>>);

/// The elements that each field of a struct begins with, in their order.
pub type Fields = Vec<Parts<Vec<i32>>>;

impl<'a> StructInfo<'a> {
    pub fn new(name: &'a Name, written: &'a [Field]) -> StructInfo<'a> {
        StructInfo {
            name,
            written,
            fields: Vec::new(),
            inner: Vec::new(),
            state: State::Waiting,
            component: None,
        }
    }

    /// The names of its own fields.
    pub fn names(&self) -> impl Iterator<Item = &'a str> + use<'a> {
        self.written.iter().map(|field| field.name.text.as_str())
    }

    pub fn member(&self, name: &str) -> Option<Member> {
        if let Some(inner) = self.inner.iter().find(|inner| inner.name == name) {
            return Some(inner.member);
        }
        let at = self.fields.iter().position(|field| field.name == name)?;
        Some(Member::Field(at))
    }
}

/// Works out the fields of every struct, used or not, so that each is checked.
pub fn resolve(cx: &mut Context<'_>) {
    for id in 0..cx.structs.len() {
        let _ = cx.resolve_struct(id, cx.structs[id].name.span);
    }
}

/// What a field without a value of its own starts as.
fn unwritten(ty: Type, len: Option<Size>) -> Parts<Vec<i32>> {
    Parts::of(ty, || match ty {
        Type::Entity => vec![NO_ENTITY; len.map_or(1, |len| usize::from(len.count()))],
        _ => Vec::new(),
    })
}

/// The initial elements of `name`, a field or a variable whose type is known.
pub fn values<'a>(
    cx: &mut Context<'a>,
    name: &str,
    value: &'a Expr,
    ty: Type,
    len: Option<Size>,
) -> Checked<Parts<Vec<i32>>> {
    match len {
        None => Ok(cx.eval_parts(value, ty)?.map(|v| vec![v])),
        Some(len) => cx.eval_array(name, value, ty, len),
    }
}

/// Declares `let mut name = value;`.
pub fn variable<'a>(cx: &mut Context<'a>, variable: &'a Variable) {
    let symbol = global(cx, variable).unwrap_or(Symbol::Unknown);
    cx.declare(&variable.name, symbol);
}

fn global<'a>(cx: &mut Context<'a>, variable: &'a Variable) -> Checked<Symbol> {
    let name = &variable.name;
    if let Some((strct, len, init)) = structs_of(cx, variable)? {
        cx.room_for(cx.numbers_in(strct), name.span)?;
        return Ok(instance(cx, &name.text, strct, len, init));
    }
    let (ty, len, init) = cx.initial(variable)?;
    cx.room_for(numbers(ty), name.span)?;
    let global = cx.add_globals(&name.text, ty, len, init);
    Ok(Symbol::Global(ty, global, len))
}

/// The struct that a variable is or has an array of, the length of that and what it begins
/// with; `None` for one that has nothing to do with structs.
fn structs_of<'a>(
    cx: &mut Context<'a>,
    variable: &'a Variable,
) -> Checked<Option<(usize, Option<Size>, Fields)>> {
    let value = &variable.value;
    if let ExprKind::Struct(init) = &value.kind {
        let strct = cx.struct_called(&init.name)?;
        if let Some(ty) = &variable.ty
            && (ty.name.text != init.name.text || ty.len.is_some())
        {
            let message = format!("the value is a `{}`, not what is written", init.name.text);
            let _ = cx.error::<()>(ty.name.span, message);
        }
        return Ok(Some((strct, None, cx.known_struct(strct, value)?)));
    }
    let Some(ty) = &variable.ty else {
        return Ok(None);
    };
    let Some(strct) = cx.struct_named(&ty.name) else {
        return Ok(None);
    };
    let Some(len) = &ty.len else {
        return Ok(Some((strct, None, cx.known_struct(strct, value)?)));
    };
    let len = cx.size(len)?;
    let init = cx.known_structs(variable, &ty.name, strct, len)?;
    Ok(Some((strct, Some(len), init)))
}

/// Adds the globals of a variable that is a struct or, with `len`, an array of them.
fn instance(
    cx: &mut Context<'_>,
    variable: &str,
    strct: usize,
    len: Option<Size>,
    init: Fields,
) -> Symbol {
    let mut fields = Vec::new();
    for (index, start) in init.into_iter().enumerate() {
        let field = &cx.structs[strct].fields[index];
        let (name, ty, len) = (field.name.clone(), field.ty, len.or(field.len));
        let global = cx.add_globals(&format!("{variable}.{name}"), ty, len, start);
        fields.push(FieldInfo {
            name,
            ty,
            len,
            global,
        });
    }
    cx.instances.push(Instance { strct, len, fields });
    Symbol::Instance(cx.instances.len() - 1)
}

/// A constant whose type is an array of structs, if `variable` is one.
pub fn constant<'a>(cx: &mut Context<'a>, variable: &'a Variable) -> Checked<Option<Symbol>> {
    let Some((strct, len, init)) = structs_of(cx, variable)? else {
        return Ok(None);
    };
    let name = &variable.name.text;
    let Some(len) = len else {
        let written = &cx.structs[strct].name.text;
        let help = format!("write `let mut {name} = {written} {{}};`");
        let message = "a global that is a struct must be `let mut`";
        return cx.error_help(variable.name.span, message, help);
    };
    let mut fields = Vec::new();
    cx.room_for(cx.numbers_in(strct), variable.name.span)?;
    for (index, data) in init.into_iter().enumerate() {
        let field = &cx.structs[strct].fields[index];
        let ty = field.ty;
        let named = Parts::named(ty, &format!("{name}.{}", field.name)).zip(data);
        let tables = named.map(|(name, data)| cx.table(name, ty.mir(), data));
        for table in tables {
            cx.filled(table, variable.name.span);
        }
        fields.push(tables);
    }
    cx.struct_tables.push(StructTable { strct, len, fields });
    Ok(Some(Symbol::StructTable(cx.struct_tables.len() - 1)))
}

impl<'a> Context<'a> {
    /// Fills in the fields of a struct, which something at `span` needs. A value may need
    /// one before all are known, as constants are evaluated when they are used.
    pub fn resolve_struct(&mut self, id: usize, span: Span) -> Checked<()> {
        let info = &self.structs[id];
        match info.state {
            State::Done => return Ok(()),
            State::Resolving => {
                let message = format!("`{}` is defined by itself", info.name.text);
                return self.error(span, message);
            }
            State::Waiting => {}
        }
        if self.evaluating == MAX_CONSTANT_CHAIN {
            return self.error(span, "too many structs are in one another");
        }
        self.structs[id].state = State::Resolving;
        self.evaluating += 1;
        self.unbound(|cx| {
            for field in cx.structs[id].written {
                let _ = cx.resolve_field(id, field);
            }
        });
        self.evaluating -= 1;
        self.structs[id].state = State::Done;
        Ok(())
    }

    fn resolve_field(&mut self, id: usize, field: &'a Field) -> Checked<()> {
        let name = field.name.text.as_str();
        let strct = self.struct_named(&field.ty.name);
        let one = match strct {
            Some(_) => None,
            None => Some(self.type_ref(&field.ty)?),
        };
        if self.structs[id].member(name).is_some() {
            let message = format!("the field `{name}` is there twice");
            return self.error(field.name.span, message);
        }
        let Some((ty, len)) = one else {
            let strct = strct.expect("it is one or the other");
            return self.inner_struct(id, field, strct);
        };
        let init = match &field.value {
            Some(value) => self
                .within(field.name.span.file, |cx| values(cx, name, value, ty, len))
                .unwrap_or(Parts::of(ty, Vec::new)),
            None => unwritten(ty, len),
        };
        self.structs[id].fields.push(StructField {
            name: name.into(),
            ty,
            len,
            init,
            saved: field.saved.as_ref(),
        });
        Ok(())
    }

    /// Adds the fields of `strct`, which the field `field` of the struct `id` is.
    fn inner_struct(&mut self, id: usize, field: &'a Field, strct: usize) -> Checked<()> {
        let (name, ty) = (field.name.text.as_str(), &field.ty.name);
        if field.ty.len.is_some() {
            let message = "a field cannot be an array of structs";
            let help = format!(
                "declare it by itself: `let mut {name}: [{}; ..] = ..`",
                ty.text
            );
            return self.error_help(ty.span, message, help);
        }
        self.resolve_struct(strct, ty.span)?;
        let init = match &field.value {
            Some(value) => self.within(field.name.span.file, |cx| cx.known_struct(strct, value))?,
            None => self.defaults(strct),
        };
        let at = self.structs[id].fields.len();
        if at + init.len() > MAX_FIELDS {
            let message = format!("with the structs in it, this has more than {MAX_FIELDS} fields");
            return self.error(field.name.span, message);
        }
        self.few_elements(&self.defaults(id), &init, &field.name)?;
        let of = self.structs[strct].fields.iter().zip(init);
        let fields: Vec<_> = of
            .map(|(field, init)| StructField {
                name: format!("{name}.{}", field.name),
                ty: field.ty,
                len: field.len,
                init,
                saved: field.saved,
            })
            .collect();
        let info = &mut self.structs[id];
        info.fields.extend(fields);
        info.inner.push(Inner {
            name,
            member: Member::Struct { strct, at },
        });
        Ok(())
    }

    /// Requires every given field to be one of the struct's, and given once.
    pub fn check_given(&mut self, id: usize, given: &[(Name, Expr)]) -> Checked<()> {
        let mut result = Ok(());
        for (index, (name, _)) in given.iter().enumerate() {
            let info = &self.structs[id];
            let mut help = None;
            let message = if !info.names().any(|field| field == name.text) {
                help = self.meant(&name.text, info.names());
                format!("`{}` has no field `{}`", info.name.text, name.text)
            } else if given[..index].iter().any(|(o, _)| o.text == name.text) {
                format!("`{}` is given twice", name.text)
            } else {
                continue;
            };
            result = self.error_maybe_help(name.span, message, help);
        }
        result
    }

    /// The component that the struct is, which its first use with entities
    /// makes of it: an array for each field and a bit in the masks.
    pub fn component(&mut self, id: usize, span: Span) -> Checked<usize> {
        if let Some(component) = self.structs[id].component {
            return component;
        }
        // Only a mistake asks for one that is not known yet.
        self.resolve_struct(id, span)?;
        let component = self.new_component(id, span);
        self.structs[id].component = Some(component);
        component
    }

    fn new_component(&mut self, id: usize, span: Span) -> Checked<usize> {
        let name = self.structs[id].name.text.as_str();
        if self.components.len() == MAX_COMPONENTS {
            let file = |known: &&ComponentInfo| self.structs[known.strct].name.span.file;
            let is_own = |known: &&ComponentInfo| file(known) != crate::PRELUDE_FILE;
            let own = self.components.iter().filter(is_own).count();
            let message = format!("a program has at most {own} components of its own");
            return self.error(span, message);
        }
        if self.structs[id].fields.iter().any(|f| f.len.is_some()) {
            let message = format!("`{name}` has an array, so it cannot be a component");
            return self.error(span, message);
        }
        let mut fields = Vec::new();
        for index in 0..self.structs[id].fields.len() {
            let field = &self.structs[id].fields[index];
            let (field_name, ty) = (field.name.clone(), field.ty);
            let path = format!("{name}.{field_name}");
            let nothing = Parts::of(ty, Vec::new);
            let global = self.add_globals(&path, ty, Some(Size::Count(self.entities)), nothing);
            fields.push(FieldInfo {
                name: field_name,
                ty,
                len: None,
                global,
            });
        }
        let bit = self.components.len() as u32 + 1;
        self.components.push(ComponentInfo {
            name,
            strct: id,
            fields,
            bit,
        });
        Ok(self.components.len() - 1)
    }

    /// The type, length and elements that a variable begins with.
    pub fn initial(&mut self, variable: &'a Variable) -> Checked<Initial> {
        if let Some(written) = &variable.ty {
            let (ty, len) = self.type_ref(written)?;
            return Ok((
                ty,
                len,
                values(self, &variable.name.text, &variable.value, ty, len)?,
            ));
        }
        if matches!(
            variable.value.kind,
            ExprKind::Array(_) | ExprKind::Table(_) | ExprKind::Repeat(..) | ExprKind::Computed(_)
        ) {
            let message = "an array needs its type";
            let help = format!(
                "write `{}: [u8; 4] = ..` with the elements' type and number",
                variable.name.text
            );
            return self.error_help(variable.value.span, message, help);
        }
        let (ty, value) = self.eval_any(&variable.value)?;
        if matches!(ty, Type::Unit | Type::Never) {
            let _ = self.error::<()>(variable.value.span, "this has no value");
            return Err(Reported);
        }
        Ok((ty, None, value.map(|part| vec![part])))
    }
}
