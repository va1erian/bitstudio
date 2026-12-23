//! The first passes over a program: every declaration gets its symbol, so
//! that functions can be lowered in any order.

use rivet_mir::FuncId;
use rivet_syntax::ast::{Field, File, Item, Name, Param, Variable};

use crate::context::{
    ComponentInfo, ConstState, Constant, Context, EnumInfo, EventInfo, FieldInfo, FunctionInfo,
    Symbol,
};
use crate::types::Type;

/// Component masks have 32 bits, one of which means "alive".
const MAX_COMPONENTS: usize = 31;

/// The components that the prelude declares.
const LIBRARY_COMPONENTS: usize = 3;

/// The function that runs one frame.
pub const STEP: &str = "__turn";

/// Declares the types, so that every other declaration can use them.
pub fn types<'a>(cx: &mut Context<'a>, files: &'a [File]) {
    for item in files.iter().flat_map(|f| &f.items) {
        match item {
            Item::Enum(name, members) => declare_enum(cx, name, members),
            Item::Const(variable) => {
                cx.constants.push(Constant {
                    variable,
                    state: ConstState::Waiting,
                });
                let symbol = Symbol::Const(cx.constants.len() - 1);
                cx.declare(&variable.name, symbol);
            }
            _ => {}
        }
    }
}

fn declare_enum<'a>(cx: &mut Context<'a>, name: &'a Name, members: &'a [Name]) {
    let mut texts: Vec<&str> = Vec::new();
    for member in members {
        if texts.contains(&member.text.as_str()) {
            let _ = cx.error::<()>(member.span, format!("`{}` is there twice", member.text));
        }
        texts.push(&member.text);
    }
    if members.is_empty() || members.len() > 256 {
        let _ = cx.error::<()>(name.span, "an enum has between 1 and 256 names");
    }
    cx.enums.push(EnumInfo {
        name: &name.text,
        members: texts,
    });
    let symbol = Symbol::Enum((cx.enums.len() - 1) as u16);
    cx.declare(name, symbol);
}

/// Declares everything that has a type: resources, components, events and
/// functions. `next` numbers the functions as `program::lower` will emit them.
pub fn values<'a>(cx: &mut Context<'a>, files: &'a [File]) {
    scripts(cx, files);
    let mut next = 0;
    for item in files.iter().flat_map(|f| &f.items) {
        match item {
            Item::Component(name, fields) => component(cx, name, fields),
            Item::Resource(variable) => resource(cx, variable),
            Item::ResourceGroup(name, fields) => group(cx, name, fields),
            Item::Event(name, params) => {
                let params = signature(cx, params);
                cx.events.push(EventInfo {
                    params,
                    handlers: Vec::new(),
                });
                let symbol = Symbol::Event(cx.events.len() - 1);
                cx.declare(name, symbol);
            }
            Item::Function(function) => {
                let params = signature(cx, &function.params);
                let ret = function
                    .ret
                    .as_ref()
                    .map_or(Ok(Type::Unit), |ty| cx.plain_type(ty));
                let ret = ret.unwrap_or(Type::Unit);
                cx.functions.push(FunctionInfo {
                    params,
                    ret,
                    id: FuncId(next),
                });
                let symbol = Symbol::Function(cx.functions.len() - 1);
                cx.declare(&function.name, symbol);
            }
            _ => {}
        }
        next = next.wrapping_add(is_function(item).into());
    }
    // One frame of the program, which `program::lower` adds after the others.
    cx.functions.push(FunctionInfo {
        params: Vec::new(),
        ret: Type::Unit,
        id: FuncId(next),
    });
    let step = Symbol::Function(cx.functions.len() - 1);
    cx.symbols.insert(STEP, (step, crate::PRELUDE_FILE));
    handlers(cx, files);
    system_names(cx, files);
    // Unused constants are checked too.
    for id in 0..cx.constants.len() {
        let _ = cx.constant(id);
    }
}

/// Declares the scripts, before the constants and defaults that name them.
fn scripts<'a>(cx: &mut Context<'a>, files: &'a [File]) {
    let functions = files
        .iter()
        .flat_map(|f| &f.items)
        .filter(|item| is_function(item));
    let mut value = 0;
    for (index, item) in functions.enumerate() {
        if let Item::Script(name, _) = item {
            value += 1;
            cx.declare(name, Symbol::Script(value, FuncId(index as u16)));
        }
    }
}

/// Nothing refers to a system by its name, but two of one name are a mistake.
fn system_names(cx: &mut Context<'_>, files: &[File]) {
    let mut seen = std::collections::HashSet::new();
    for item in files.iter().flat_map(|f| &f.items) {
        if let Item::System(name, ..) = item
            && !seen.insert(&name.text)
        {
            let message = format!("there is already a system `{}`", name.text);
            let _ = cx.error::<()>(name.span, message);
        }
    }
}

/// Whether `program::lower` emits a function for `item`.
pub fn is_function(item: &Item) -> bool {
    matches!(
        item,
        Item::Function(_)
            | Item::System(..)
            | Item::Script(..)
            | Item::Start(..)
            | Item::Handler(..)
    )
}

fn signature<'a>(cx: &mut Context<'a>, params: &'a [Param]) -> Vec<Type> {
    params
        .iter()
        .map(|p| cx.plain_type(&p.ty).unwrap_or(Type::Never))
        .collect()
}

fn handlers<'a>(cx: &mut Context<'a>, files: &'a [File]) {
    let functions = files
        .iter()
        .flat_map(|f| &f.items)
        .filter(|item| is_function(item));
    for (index, item) in functions.enumerate() {
        let Item::Handler(event, params, _) = item else {
            continue;
        };
        let Some(Symbol::Event(id)) = cx.symbol(&event.text) else {
            let _ = cx.error::<()>(event.span, format!("there is no event `{}`", event.text));
            continue;
        };
        let wanted = cx.events[id].params.len();
        if params.len() != wanted {
            let message = format!("`{}` has {wanted} values, not {}", event.text, params.len());
            let _ = cx.error::<()>(event.span, message);
        }
        cx.events[id].handlers.push(FuncId(index as u16));
    }
}

fn component<'a>(cx: &mut Context<'a>, name: &'a Name, fields: &'a [Field]) {
    if cx.components.len() == MAX_COMPONENTS {
        let own = MAX_COMPONENTS - LIBRARY_COMPONENTS;
        let message = format!("a program has at most {own} components of its own");
        let _ = cx.error::<()>(name.span, message);
        return;
    }
    let len = Some(cx.entities);
    let mut infos = Vec::new();
    for field in fields {
        let Ok(ty) = cx.plain_type(&field.ty) else {
            continue;
        };
        let default = field
            .value
            .as_ref()
            .map_or(Ok(0), |value| cx.eval(value, ty));
        let global = cx.global(path(name, field), ty.mir(), len, Vec::new());
        let default = default.unwrap_or(0);
        push_field(
            cx,
            &mut infos,
            field,
            FieldInfo {
                name: "",
                ty,
                len: None,
                default,
                global,
            },
        );
    }
    let bit = cx.components.len() as u32 + 1;
    cx.components.push(ComponentInfo {
        name: &name.text,
        fields: infos,
        bit,
    });
    let symbol = Symbol::Component(cx.components.len() - 1);
    cx.declare(name, symbol);
}

fn path(owner: &Name, field: &Field) -> String {
    format!("{}.{}", owner.text, field.name.text)
}

fn push_field<'a>(
    cx: &mut Context<'a>,
    fields: &mut Vec<FieldInfo<'a>>,
    field: &'a Field,
    info: FieldInfo<'a>,
) {
    let name = field.name.text.as_str();
    if fields.iter().any(|f| f.name == name) {
        let _ = cx.error::<()>(
            field.name.span,
            format!("the field `{name}` is there twice"),
        );
    }
    fields.push(FieldInfo { name, ..info });
}

fn resource<'a>(cx: &mut Context<'a>, variable: &'a Variable) {
    let Ok((ty, len)) = cx.type_ref(&variable.ty) else {
        return;
    };
    let init = match len {
        None => cx.eval(&variable.value, ty).map(|v| vec![v]),
        Some(len) => cx.eval_array(&variable.value, ty, len),
    };
    let global = cx.global(
        variable.name.text.clone(),
        ty.mir(),
        len,
        init.unwrap_or_default(),
    );
    cx.declare(&variable.name, Symbol::Resource(ty, global, len));
}

fn group<'a>(cx: &mut Context<'a>, name: &'a Name, fields: &'a [Field]) {
    let mut infos = Vec::new();
    for field in fields {
        let Ok((ty, len)) = cx.type_ref(&field.ty) else {
            continue;
        };
        let init = match (&field.value, len) {
            (None, _) => Ok(Vec::new()),
            (Some(value), None) => cx.eval(value, ty).map(|v| vec![v]),
            (Some(value), Some(len)) => cx.eval_array(value, ty, len),
        };
        let global = cx.global(path(name, field), ty.mir(), len, init.unwrap_or_default());
        push_field(
            cx,
            &mut infos,
            field,
            FieldInfo {
                name: "",
                ty,
                len,
                default: 0,
                global,
            },
        );
    }
    cx.groups.push(infos);
    let symbol = Symbol::Group(cx.groups.len() - 1);
    cx.declare(name, symbol);
}
