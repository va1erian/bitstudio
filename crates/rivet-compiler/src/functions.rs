//! Lowers the functions of a program, in the order they are numbered.

use rivet_mir::Func;
use rivet_mir::debug::FuncKind;
use rivet_syntax::LineIndex;
use rivet_syntax::ast::{File, Item, Name};

use crate::collect;
use crate::context::{Context, Symbol};
use crate::debug::{FunctionRecorder, Recorded};
use crate::lower::Lowerer;
use crate::program::span_of;
use crate::types::Type;

/// The functions, and when debugging what is recorded of each: nothing of the
/// prelude's.
pub struct Lowered {
    pub funcs: Vec<Func>,
    pub records: Vec<Option<Recorded>>,
}

/// Lowers every function of `trees`, the first of which is the prelude.
pub fn functions<'a>(
    cx: &mut Context<'a>,
    trees: &'a [File],
    lines: &[LineIndex],
    debugging: bool,
) -> Lowered {
    let lower = |cx: &mut Context<'a>, trees: &'a [File], recorded: bool| {
        let items = trees
            .iter()
            .flat_map(|f| &f.items)
            .filter(|item| collect::is_function(item));
        let lowered = items.map(|item| {
            let file = span_of(item).file;
            cx.within(file, |cx| function(cx, item, lines, recorded))
        });
        lowered.unzip::<_, _, Vec<_>, Vec<_>>()
    };
    // The prelude comes first in the program but is lowered last, when it is
    // known whether lines have values of their own: if none do, it has no code
    // for them.
    let (prelude, own) = trees.split_at(1);
    let (own, own_records) = lower(cx, own, debugging);
    for (name, used) in [
        ("__COLORS", cx.raster.colored),
        ("__BANDS", cx.raster.scrolled),
        ("__SPOTLIGHT", cx.raster.spotlit),
    ] {
        let symbol = Symbol::number(Type::Bool, i32::from(used));
        cx.symbols.insert(name, (symbol, crate::PRELUDE_FILE));
    }
    let (mut funcs, mut records) = lower(cx, prelude, false);
    funcs.extend(own);
    records.extend(own_records);
    Lowered { funcs, records }
}

fn function<'a>(
    cx: &mut Context<'a>,
    item: &'a Item,
    lines: &[LineIndex],
    recorded: bool,
) -> (Func, Option<Recorded>) {
    let mut recorder = recorded.then(FunctionRecorder::default);
    let (func, name, kind) = match item {
        Item::Function(function) => {
            let Some(body) = &function.body else {
                unreachable!("an event is not a function of its own");
            };
            // A name declared twice still gets its own, correct signature.
            let types: Vec<Type> = function
                .params
                .iter()
                .map(|p| scalar_or_never(cx, &p.ty.name))
                .collect();
            let ret = function
                .ret
                .as_ref()
                .map_or(Type::Unit, |ty| scalar_or_never(cx, &ty.name));
            let params: Vec<_> = function.params.iter().map(|p| &p.name).zip(types).collect();
            let func = cx.using(&function.name, |cx| {
                let lowerer = lowerer(cx, lines, ret, recorder.as_mut());
                lowerer.function(&function.name.text, &params, None, body)
            });
            (func, &function.name, FuncKind::Function)
        }
        Item::Handler(event, names, body) => {
            let types = match cx.symbol(&event.text) {
                Some(Symbol::Event(id)) => cx.events[id].params.clone(),
                _ => Vec::new(),
            };
            let params: Vec<(&Name, Type)> = names.iter().zip(types).collect();
            let name = format!("on {}", event.text);
            let lowerer = lowerer(cx, lines, Type::Unit, recorder.as_mut());
            let func = lowerer.function(&name, &params, None, body);
            (func, event, FuncKind::Handler)
        }
        Item::System(name, condition, body) => {
            let lowerer = lowerer(cx, lines, Type::Unit, recorder.as_mut());
            let func = lowerer.function(&name.text, &[], condition.as_ref(), body);
            (func, name, FuncKind::System)
        }
        Item::Test(name, body) => {
            let lowerer = lowerer(cx, lines, Type::Unit, recorder.as_mut());
            let func = lowerer.function(&name.text, &[], None, body);
            (func, name, FuncKind::Function)
        }
        _ => unreachable!("not a function"),
    };
    let at = Lowerer::new(cx, lines, Type::Unit).source_line(name.span);
    let record = recorder.zip(at);
    let record = record.map(|(recorder, at)| recorder.finish(&name.text, kind, at));
    (func, record)
}

fn lowerer<'c, 'a>(
    cx: &'c mut Context<'a>,
    lines: &'c [LineIndex],
    ret: Type,
    recorder: Option<&'c mut FunctionRecorder>,
) -> Lowerer<'c, 'a> {
    let lowerer = Lowerer::new(cx, lines, ret);
    match recorder {
        Some(recorder) => lowerer.record(recorder),
        None => lowerer,
    }
}

/// The type a signature names; its problems were reported by `collect`.
fn scalar_or_never(cx: &mut Context<'_>, name: &Name) -> Type {
    let known = cx.problems.len();
    let ty = cx.scalar(name).unwrap_or(Type::Never);
    cx.problems.truncate(known);
    ty
}
