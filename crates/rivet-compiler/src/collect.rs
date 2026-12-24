//! The first passes over a program: every declaration gets its symbol, so
//! that functions can be lowered in any order.

use rivet_mir::FuncId;
use rivet_syntax::ast::{File, Item, Name, Param};

use crate::context::{ConstState, Constant, Context, EnumInfo, EventInfo, FunctionInfo, Symbol};
use crate::structs::{self, StructInfo};
use crate::types::Type;

/// The function that runs one frame.
pub const STEP: &str = "__turn";

/// Declares the types, so that every other declaration can use them.
pub fn types<'a>(cx: &mut Context<'a>, files: &'a [File]) {
    for item in files.first().into_iter().flat_map(|prelude| &prelude.items) {
        match item {
            Item::Function(function) => cx.library.insert(&function.name.text),
            Item::Let(variable) if variable.mutable => cx.library.insert(&variable.name.text),
            _ => false,
        };
    }
    for item in files.iter().flat_map(|f| &f.items) {
        match item {
            Item::Enum(name, members) => declare_enum(cx, name, members),
            Item::Struct(name, fields) => {
                let symbol = Symbol::Struct(cx.structs.len());
                cx.structs.push(StructInfo {
                    name,
                    written: fields,
                    fields: Vec::new(),
                    component: None,
                });
                cx.declare(name, symbol);
            }
            Item::Let(variable) if !variable.mutable => {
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

/// Declares everything that has a type: fields, variables, events and
/// functions. `next` numbers the functions as `program::lower` will emit them.
pub fn values<'a>(cx: &mut Context<'a>, files: &'a [File]) {
    scripts(cx, files);
    let mut next = 0;
    for item in files.iter().flat_map(|f| &f.items) {
        match item {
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
    // Only now, so that a value that wrongly calls a function finds it.
    structs::resolve(cx);
    library_components(cx);
    for item in files.iter().flat_map(|f| &f.items) {
        if let Item::Let(variable) = item
            && variable.mutable
        {
            structs::variable(cx, variable);
        }
    }
    // Unused constants are checked too.
    for id in 0..cx.constants.len() {
        let _ = cx.constant(id);
    }
}

/// The prelude's structs are components from the start: their bits come
/// first, and none can run out of them in code of the language's own.
fn library_components(cx: &mut Context<'_>) {
    for id in 0..cx.structs.len() {
        let name = cx.structs[id].name;
        if name.span.file == crate::PRELUDE_FILE {
            let _ = cx.component(id, name.span);
        }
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
