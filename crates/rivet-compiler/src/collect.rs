//! The first passes over a program: every declaration gets its symbol, so
//! that functions can be lowered in any order.

use rivet_mir::FuncId;
use rivet_syntax::ast::{File, Item, Name, Param};

use crate::context::{ConstState, Constant, Context, EnumInfo, EventInfo, FunctionInfo, Symbol};
use crate::declared;
use crate::nearest::Wanted;
use crate::saved;
use crate::structs::{self, StructInfo};
use crate::things;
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
                cx.structs.push(StructInfo::new(name, fields));
                cx.declare(name, symbol);
            }
            // Assets are loaded in the order they are written, which decides
            // the stages: `assets::load` declares them.
            Item::Let(variable) if !variable.mutable && declared::asset(item).is_none() => {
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

/// Declares the functions and events, before all that evaluates constants, so that
/// those can name any function. Returns the number of the next function, as
/// `program::lower` will emit them.
pub fn functions<'a>(cx: &mut Context<'a>, files: &'a [File]) -> u16 {
    let next = names(cx, files);
    signatures(cx, files);
    next
}

/// Declares the functions and the assets for who reads constants without compiling the
/// program: a struct that one of them holds may name any. No file is read, so of the assets
/// nothing is known, and what is wrong with either is not told.
pub fn mentioned<'a>(cx: &mut Context<'a>, files: &'a [File]) {
    let told = cx.problems.len();
    functions(cx, files);
    for asset in files
        .iter()
        .flat_map(|f| &f.items)
        .filter_map(declared::asset)
    {
        cx.declare(&asset.variable.name, Symbol::Unknown);
    }
    cx.problems.truncate(told);
}

/// Declares everything else that has a type: fields and variables. `next` is what
/// [`functions`] gave.
pub fn values<'a>(cx: &mut Context<'a>, files: &'a [File], next: u16) {
    // One frame of the program, which `program::lower` adds after the others.
    cx.functions.push(FunctionInfo {
        params: Vec::new(),
        ret: Type::Unit,
        id: FuncId(next),
    });
    let step = Symbol::Function(cx.functions.len() - 1);
    cx.symbols.insert(STEP, (step, crate::PRELUDE_FILE));
    // And the one that makes a thing, which it adds next.
    cx.functions.push(FunctionInfo {
        params: things::maker_params(cx.target.kind()),
        ret: Type::Entity,
        id: FuncId(next.wrapping_add(1)),
    });
    let make = Symbol::Function(cx.functions.len() - 1);
    cx.symbols.insert(things::MAKE, (make, crate::PRELUDE_FILE));
    // And the one that saves or loads what is marked, which comes after that.
    cx.functions.push(FunctionInfo {
        params: Vec::new(),
        ret: Type::Unit,
        id: FuncId(next.wrapping_add(2)),
    });
    let all = Symbol::Function(cx.functions.len() - 1);
    cx.symbols.insert(saved::ALL, (all, crate::PRELUDE_FILE));
    handlers(cx, files);
    system_names(cx, files);
    // Only now, so that a value that wrongly calls a function finds it.
    structs::resolve(cx);
    library_components(cx);
    for item in files.iter().flat_map(|f| &f.items) {
        if let Item::Let(variable) = item
            && variable.mutable
        {
            cx.using(&variable.name, |cx| structs::variable(cx, variable));
        }
    }
    saved::declare(cx, files);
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

/// Declares the functions, and those without a body as events. Their types
/// are not resolved yet, but how many values they take and whether they give
/// one is already right. Returns the number of the next function.
fn names<'a>(cx: &mut Context<'a>, files: &'a [File]) -> u16 {
    let mut next: u16 = 0;
    for item in files.iter().flat_map(|f| &f.items) {
        if let Item::Function(function) = item {
            let params = vec![Type::Never; function.params.len()];
            let symbol = if function.body.is_some() {
                let written = function.ret.as_ref();
                cx.functions.push(FunctionInfo {
                    params,
                    ret: written.map_or(Type::Unit, |_| Type::Never),
                    id: FuncId(next),
                });
                Symbol::Function(cx.functions.len() - 1)
            } else {
                cx.events.push(EventInfo {
                    params,
                    handlers: Vec::new(),
                });
                Symbol::Event(cx.events.len() - 1)
            };
            cx.declare(&function.name, symbol);
        }
        next = next.wrapping_add(is_function(item).into());
    }
    next
}

/// Resolves the types of what `names` declared, in the same order.
fn signatures<'a>(cx: &mut Context<'a>, files: &'a [File]) {
    let (mut functions, mut events) = (0, 0);
    for item in files.iter().flat_map(|f| &f.items) {
        let Item::Function(function) = item else {
            continue;
        };
        let params = signature(cx, &function.params);
        if function.body.is_some() {
            let ret = function
                .ret
                .as_ref()
                .map_or(Ok(Type::Unit), |ty| cx.plain_type(ty));
            cx.functions[functions].params = params;
            cx.functions[functions].ret = ret.unwrap_or(Type::Unit);
            functions += 1;
        } else {
            if let Some(ty) = &function.ret {
                let message = "a function without a body gives no result";
                let _ = cx.error::<()>(ty.name.span, message);
            }
            cx.events[events].params = params;
            events += 1;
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
    match item {
        Item::Function(function) => function.body.is_some(),
        Item::System(..) | Item::Handler(..) | Item::Test(..) => true,
        _ => false,
    }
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
        let id = match cx.within(event.span.file, |cx| cx.symbol(&event.text)) {
            Some(Symbol::Event(id)) => id,
            Some(Symbol::Function(_)) => {
                let name = &event.text;
                let message = format!("`{name}` already has a body, so `on` cannot add one");
                let help = format!("declare it without one: `fn {name}(..);`");
                let _ = cx.error_help::<()>(event.span, message, help);
                continue;
            }
            _ => {
                let message = format!("there is no event `{}`", event.text);
                let _ = cx.unknown::<()>(&event.text, event.span, Wanted::Event, message);
                continue;
            }
        };
        let wanted = cx.events[id].params.len();
        if params.len() != wanted {
            let message = format!("`{}` has {wanted} values, not {}", event.text, params.len());
            let _ = cx.error::<()>(event.span, message);
        }
        cx.events[id].handlers.push(FuncId(index as u16));
    }
}
