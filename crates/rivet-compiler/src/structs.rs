//! Structs and global variables. A struct is only a list of fields until it is
//! used: by entities, which makes it a component, or as the value of a global,
//! which makes a global of each of its fields.

use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, ExprKind, Field, Name, StructInit, Variable};

use crate::context::{Checked, ComponentInfo, Context, FieldInfo, Reported, Symbol};
use crate::nearest::Wanted;
use crate::parts::Parts;
use crate::tables::Size;
use crate::types::{NO_ENTITY, Type};

/// Component masks have 32 bits, one of which means "alive".
const MAX_COMPONENTS: usize = 31;

/// A declared struct.
pub struct StructInfo<'a> {
    pub name: &'a Name,
    /// The fields as they are written.
    pub written: &'a [Field],
    /// Filled by [`resolve`].
    pub fields: Vec<StructField<'a>>,
    /// Its number as a component, once entities use it; or that it cannot
    /// be one, which has then been reported.
    pub component: Option<Checked<usize>>,
}

pub struct StructField<'a> {
    pub name: &'a str,
    pub ty: Type,
    /// The length of an array.
    pub len: Option<Size>,
    /// The default: one value, or an array's elements; empty means zeros.
    /// Never empty for an `Entity`, as 0 is one.
    pub init: Parts<Vec<i32>>,
}

/// The type, the length and the elements that a variable begins with.
type Initial = (Type, Option<Size>, Parts<Vec<i32>>);

/// Works out the fields of every struct, used or not, so that each is checked.
pub fn resolve(cx: &mut Context<'_>) {
    for id in 0..cx.structs.len() {
        let written = cx.structs[id].written;
        let mut fields: Vec<StructField> = Vec::new();
        for field in written {
            let Ok((ty, len)) = cx.type_ref(&field.ty) else {
                continue;
            };
            let name = field.name.text.as_str();
            if fields.iter().any(|f| f.name == name) {
                let message = format!("the field `{name}` is there twice");
                let _ = cx.error::<()>(field.name.span, message);
            }
            let init = match &field.value {
                Some(value) => cx
                    .within(field.name.span.file, |cx| values(cx, name, value, ty, len))
                    .unwrap_or(Parts::of(ty, Vec::new)),
                None => unwritten(ty, len),
            };
            fields.push(StructField {
                name,
                ty,
                len,
                init,
            });
        }
        cx.structs[id].fields = fields;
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
fn values<'a>(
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
    if let ExprKind::Struct(init) = &variable.value.kind {
        instance(cx, variable, init);
        return;
    }
    if let Some(ty) = &variable.ty
        && matches!(cx.symbol(&ty.name.text), Some(Symbol::Struct(_)))
        && ty.len.is_none()
    {
        let message = format!("a `{}` is written `{0} {{ .. }}`", ty.name.text);
        let _ = cx.error::<()>(variable.value.span, message);
        return;
    }
    let Ok((ty, len, init)) = cx.initial(variable) else {
        cx.declare(&variable.name, Symbol::Unknown);
        return;
    };
    let global = cx.add_globals(&variable.name.text, ty, len, init);
    cx.declare(&variable.name, Symbol::Global(ty, global, len));
}

/// A global whose value is a struct: one global for each field.
fn instance<'a>(cx: &mut Context<'a>, variable: &'a Variable, init: &'a StructInit) {
    let Some(Symbol::Struct(id)) = cx.symbol(&init.name.text) else {
        let message = format!("there is no struct `{}`", init.name.text);
        let _ = cx.unknown::<()>(&init.name.text, init.name.span, Wanted::Struct, message);
        return;
    };
    if let Some(ty) = &variable.ty
        && (ty.name.text != init.name.text || ty.len.is_some())
    {
        let message = format!("the value is a `{}`, not what is written", init.name.text);
        let _ = cx.error::<()>(ty.name.span, message);
    }
    let _ = cx.check_given(id, &init.fields);
    let mut fields = Vec::new();
    for index in 0..cx.structs[id].fields.len() {
        let field = &cx.structs[id].fields[index];
        let (name, ty, len) = (field.name, field.ty, field.len);
        let default = field.init.clone();
        let given = init.fields.iter().find(|(given, _)| given.text == name);
        let start = match given {
            Some((_, value)) => values(cx, name, value, ty, len).unwrap_or(Parts::of(ty, Vec::new)),
            None => default,
        };
        let path = format!("{}.{name}", variable.name.text);
        let global = cx.add_globals(&path, ty, len, start);
        fields.push(FieldInfo {
            name,
            ty,
            len,
            default: Parts::of(ty, || 0),
            global,
        });
    }
    cx.instances.push(fields);
    let symbol = Symbol::Instance(cx.instances.len() - 1);
    cx.declare(&variable.name, symbol);
}

impl<'a> Context<'a> {
    /// Requires every given field to be one of the struct's, and given once.
    pub fn check_given(&mut self, id: usize, given: &[(Name, Expr)]) -> Checked<()> {
        let mut result = Ok(());
        for (index, (name, _)) in given.iter().enumerate() {
            let info = &self.structs[id];
            let mut help = None;
            let message = if !info.fields.iter().any(|f| f.name == name.text) {
                help = self.meant(&name.text, info.fields.iter().map(|f| f.name));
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
            let (field_name, ty) = (field.name, field.ty);
            let default = field.init.as_ref();
            let default = default.map(|init| init.first().copied().unwrap_or(0));
            let path = format!("{name}.{field_name}");
            let nothing = Parts::of(ty, Vec::new);
            let global = self.add_globals(&path, ty, Some(Size::Count(self.entities)), nothing);
            fields.push(FieldInfo {
                name: field_name,
                ty,
                len: None,
                default,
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
            ExprKind::Array(_) | ExprKind::Table(_) | ExprKind::Repeat(..)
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
