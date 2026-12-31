//! What is marked `@saved`: how each value is kept, in which order, and the function that
//! writes or reads them all.
//!
//! The order is that of the names, so that moving a declaration changes nothing. The mark
//! of a layout is made of all that a reader has to know. A saved game with another mark is
//! not read, so no change can be forgotten.

use std::collections::{HashMap, HashSet};

use rivet_mir::{BinOp, CmpOp, Expr as Mir, Func, FuncId, GlobalId, Kind, LocalId, Stmt, Ty};
use rivet_syntax::Span;
use rivet_syntax::ast::{ExprKind, Field, File, Item, Name, Saved, Variable};

use crate::context::{Checked, Context, Symbol};
use crate::fold;
use crate::parts::Parts;
use crate::tables::Size;
use crate::turns;
use crate::types::Type;

/// The function that writes or reads every value.
pub const ALL: &str = "__saved_all";

const NOT_WHOLE: &str = "a struct is not saved as a whole";
const MARK_ITS_FIELDS: &str = "write `@saved` before its fields";

/// What a slot has room for, without the mark: `__SAVE_COPY - __SAVE_HEAD` of the prelude,
/// less the four bytes of the mark.
fn room(kind: Kind) -> u32 {
    kind.save_copy() as u32 - 8 - 4
}

/// How a value is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// One byte, for the distance from the least it can be.
    Byte,
    /// Two bytes, as it is.
    Word,
    /// Two bytes, for the distance from the least.
    Half,
    /// Four bytes, as it is.
    Long,
    /// A bit.
    Flag,
}

impl Form {
    fn of(ty: Type, low: i32, high: i32) -> Form {
        let is_short = |n: i32| i16::try_from(n).is_ok();
        let is_short = is_short(low) && is_short(high);
        match i64::from(high) - i64::from(low) {
            _ if ty == Type::Bool => Form::Flag,
            0..=0xFF if is_short => Form::Byte,
            _ if is_short => Form::Word,
            0..=0xFFFF => Form::Half,
            _ => Form::Long,
        }
    }

    pub fn bits(self) -> u32 {
        match self {
            Form::Flag => 1,
            Form::Byte => 8,
            Form::Word | Form::Half => 16,
            Form::Long => 32,
        }
    }

    /// The function of the prelude that writes or reads one, and what that counts with.
    pub fn function(self) -> (&'static str, Ty) {
        match self {
            Form::Byte => ("__saved_byte", Ty::I16),
            Form::Word => ("__saved_word", Ty::I16),
            Form::Half => ("__saved_half", Ty::I32),
            Form::Long => ("__saved_long", Ty::I32),
            Form::Flag => ("__saved_flag", Ty::U8),
        }
    }
}

/// A variable that is marked, or a field of one.
pub struct Kept {
    name: String,
    span: Span,
    pub ty: Type,
    pub global: GlobalId,
    len: Option<Size>,
    pub form: Form,
    low: i32,
    high: i32,
    since: i32,
    /// The bit that it begins at, after the mark.
    pub at: u32,
}

impl Kept {
    /// What the function of its form is called with.
    pub fn args(&self, value: Mir) -> Vec<Mir> {
        let (_, ty) = self.form.function();
        let value = fold::cast(self.ty.mir(), ty, value);
        match self.form {
            Form::Flag => vec![value],
            _ => vec![value, Mir::Const(self.low, ty), Mir::Const(self.high, ty)],
        }
    }

    fn count(&self) -> u32 {
        self.len.map_or(1, |len| len.count().into())
    }

    /// All that has to be the same for a reader. The most it can be is not among it: what
    /// was in a smaller range is in a wider one too, if it is kept in the same way.
    fn described(&self, cx: &Context<'_>) -> String {
        let names = |ty: Type| match ty {
            Type::Enum(id) => cx.enums[usize::from(id)].members.join(","),
            _ => String::new(),
        };
        let indexes = match self.len {
            Some(Size::Each(id, _)) => names(Type::Enum(id)),
            _ => String::new(),
        };
        format!(
            "{} {} {:?} {} {} {} {indexes};",
            self.name,
            cx.show(self.ty),
            self.form,
            self.low,
            self.count(),
            names(self.ty),
        )
    }
}

/// All that a program marks.
#[derive(Default)]
pub struct Saving {
    /// In the order in which they are kept.
    pub values: Vec<Kept>,
    /// Whether anything is marked, also where that had a mistake.
    pub is_used: bool,
}

/// Collects what is marked, and tells the prelude the marks of the layouts.
pub fn declare<'a>(cx: &mut Context<'a>, files: &'a [File]) {
    let mut values = Vec::new();
    for item in files.iter().flat_map(|f| &f.items) {
        if let Item::Let(variable) = item {
            // The variable itself uses what its mark names: being saved is no use of it.
            cx.using(&variable.name, |cx| marked(cx, variable, &mut values));
        }
    }
    let _ = without_variable(cx, files);
    values.sort_by(|a, b| {
        let key = |kept: &Kept| (kept.since, kept.form == Form::Flag);
        key(a).cmp(&key(b)).then_with(|| a.name.cmp(&b.name))
    });
    let marks = lay_out(cx, &mut values);
    cx.saving.values = values;
    let count = Symbol::number(Type::U16, marks.len() as i32);
    let own = Symbol::number(Type::I32, marks[marks.len() - 1]);
    let len = marks.len() as u16;
    let table = cx.table("__SAVED_MARKS".into(), Ty::I32, marks);
    for (name, symbol) in [
        ("__SAVED_LAYOUTS", count),
        ("__SAVED_MARK", own),
        ("__SAVED_MARKS", Symbol::table(Type::I32, table, len)),
    ] {
        cx.symbols.insert(name, (symbol, crate::PRELUDE_FILE));
    }
}

/// What is marked of a variable.
fn marked<'a>(cx: &mut Context<'a>, variable: &'a Variable, values: &mut Vec<Kept>) {
    if let Some(saved) = &variable.saved {
        let _ = alone(cx, &variable.name, variable.mutable, saved, values);
    }
    if let Some(Symbol::Instance(instance)) = cx.symbol(&variable.name.text) {
        fields(cx, &variable.name, instance, values);
    }
}

/// `@saved let mut name = value;`
fn alone<'a>(
    cx: &mut Context<'a>,
    name: &Name,
    mutable: bool,
    saved: &'a Saved,
    values: &mut Vec<Kept>,
) -> Checked<()> {
    cx.saving.is_used = true;
    if !mutable {
        let message = format!("`{}` never changes, so there is nothing to save", name.text);
        let help = format!("to change it, declare it with `let mut {}`", name.text);
        return cx.error_help(saved.span, message, help);
    }
    match cx.symbol(&name.text) {
        Some(Symbol::Global(ty, global, len)) => {
            let kept = kept(cx, name.text.clone(), saved, (ty, global, len))?;
            values.push(kept);
            Ok(())
        }
        Some(Symbol::Instance(_)) => cx.error_help(saved.span, NOT_WHOLE, MARK_ITS_FIELDS),
        // What is wrong with it was reported.
        _ => Ok(()),
    }
}

/// The marked fields of a variable that is a struct or an array of them.
fn fields(cx: &mut Context<'_>, name: &Name, instance: usize, values: &mut Vec<Kept>) {
    let strct = cx.instances[instance].strct;
    for at in 0..cx.instances[instance].fields.len() {
        let Some(saved) = cx.structs[strct].fields[at].saved else {
            continue;
        };
        cx.saving.is_used = true;
        let info = &cx.instances[instance].fields[at];
        let path = format!("{}.{}", name.text, info.name);
        if let Ok(kept) = kept(cx, path, saved, (info.ty, info.global, info.len)) {
            values.push(kept);
        }
    }
}

/// Only variables are saved, and not what entities have: a mark that comes to nothing is
/// a mistake.
fn without_variable<'a>(cx: &mut Context<'a>, files: &'a [File]) -> Checked<()> {
    let items = || files.iter().flat_map(|f| &f.items);
    let variables = in_variables(files);
    for item in items() {
        let Item::Struct(name, fields) = item else {
            continue;
        };
        let Some(saved) = fields.iter().find_map(|field| field.saved.as_ref()) else {
            continue;
        };
        cx.saving.is_used = true;
        for field in fields {
            if let Some(saved) = &field.saved
                && cx.struct_named(&field.ty.name).is_some()
            {
                return cx.error_help(saved.span, NOT_WHOLE, MARK_ITS_FIELDS);
            }
        }
        if !variables.contains(name.text.as_str()) {
            let message = format!("no variable is a `{}`, so this is not saved", name.text);
            let help = "only variables are saved, and not what entities have";
            return cx.error_help(saved.span, message, help);
        }
    }
    Ok(())
}

/// The names of the types of all variables, and of the fields of those that are structs.
fn in_variables(files: &[File]) -> HashSet<&str> {
    let items = || files.iter().flat_map(|f| &f.items);
    let mut left: Vec<&str> = Vec::new();
    for item in items() {
        if let Item::Let(variable) = item
            && variable.mutable
        {
            left.extend(variable.ty.as_ref().map(|ty| ty.name.text.as_str()));
            if let ExprKind::Struct(init) = &variable.value.kind {
                left.push(&init.name.text);
            }
        }
    }
    let structs = items().filter_map(|item| match item {
        Item::Struct(name, fields) => Some((name.text.as_str(), fields)),
        _ => None,
    });
    let structs: HashMap<&str, &Vec<Field>> = structs.collect();
    let mut found = HashSet::new();
    while let Some(name) = left.pop() {
        if found.insert(name) {
            let fields = structs.get(name).into_iter().copied().flatten();
            left.extend(fields.map(|field| field.ty.name.text.as_str()));
        }
    }
    found
}

/// Checks a mark.
fn kept<'a>(
    cx: &mut Context<'a>,
    name: String,
    saved: &'a Saved,
    (ty, global, len): (Type, Parts<GlobalId>, Option<Size>),
) -> Checked<Kept> {
    let (low, high) = range(cx, saved, ty)?;
    let since = match &saved.since {
        Some(since) => cx.eval(since, Type::U8)?,
        None => 1,
    };
    if since == 0 {
        return cx.error(saved.span, "the first layout is `since 1`");
    }
    Ok(Kept {
        name,
        span: saved.span,
        ty,
        global: global.one(),
        len,
        form: Form::of(ty, low, high),
        low,
        high,
        since,
        at: 0,
    })
}

/// The least and the most that a marked value can be.
fn range<'a>(cx: &mut Context<'a>, saved: &'a Saved, ty: Type) -> Checked<(i32, i32)> {
    let all = match ty {
        Type::Bool => (0, 1),
        Type::Enum(id) => (0, cx.enums[usize::from(id)].members.len() as i32 - 1),
        Type::Fix => (i32::MIN, i32::MAX),
        _ if ty.is_int() => {
            let range = ty.int_range();
            (*range.start() as i32, *range.end() as i32)
        }
        _ => {
            let message = format!("a `{}` cannot be saved", cx.show(ty));
            let help = "save a number or a name that says which it is";
            return cx.error_help(saved.span, message, help);
        }
    };
    let Some(range) = &saved.range else {
        return Ok(all);
    };
    let (low, high) = range.as_ref();
    if !ty.is_number() {
        let message = format!("a `{}` has no range", cx.show(ty));
        return cx.error(low.span, message);
    }
    let span = low.span.to(high.span);
    let (low, high) = (cx.eval(low, ty)?, cx.eval(high, ty)?);
    if low > high {
        return cx.error(span, "nothing is in this range");
    }
    Ok((low, high))
}

/// Gives each value its place, and the mark of every layout: this one, and each that ends
/// before a `since`.
fn lay_out(cx: &mut Context<'_>, values: &mut [Kept]) -> Vec<i32> {
    let room = room(cx.target.kind());
    let mut marks = Vec::new();
    let mut mark = Mark::NEW;
    let mut at = 0;
    for part in values.chunk_by_mut(|a, b| a.since == b.since) {
        for kept in part {
            kept.at = at;
            at += kept.form.bits() * kept.count();
            mark.add(&kept.described(cx));
            if at.div_ceil(8) > room {
                let message = format!("a slot has room for {room} bytes, and this is beyond them");
                let _ = cx.error::<()>(kept.span, message);
                return vec![0];
            }
        }
        at = at.next_multiple_of(8);
        // Where the flags of a layout end, the next one begins with a new byte.
        mark.add("|");
        marks.push(mark.0 as i32);
    }
    if marks.is_empty() {
        marks.push(0);
    }
    marks
}

/// A hash that is the same on every machine and with every compiler: FNV-1a, as in
/// <http://www.isthe.com/chongo/tech/comp/fnv/>.
struct Mark(u32);

impl Mark {
    const NEW: Mark = Mark(0x811C_9DC5);

    fn add(&mut self, text: &str) {
        for byte in text.bytes() {
            self.0 = (self.0 ^ u32::from(byte)).wrapping_mul(0x0100_0193);
        }
    }
}

/// The locals of [`ALL`], after which there is one for the result of each form.
const INDEX: LocalId = LocalId(0);

/// `__saved_all()`: writes every value, or reads it, whichever was begun.
pub fn all(cx: &Context<'_>) -> Func {
    let mut body = Vec::new();
    for part in cx.saving.values.chunk_by(|a, b| a.since == b.since) {
        for kept in part {
            body.extend(one(cx, kept));
        }
        let end = turns::prelude(cx, "__saved_flags_end");
        body.push(Stmt::Call(None, end, Vec::new()));
    }
    Func {
        name: ALL.into(),
        params: 0,
        locals: vec![Ty::U16, Ty::U8, Ty::I16, Ty::I32],
        ret: None,
        body,
    }
}

/// Writes or reads a value, or each element of an array.
fn one(cx: &Context<'_>, kept: &Kept) -> Vec<Stmt> {
    let index = || Mir::Local(INDEX);
    let (function, ty) = kept.form.function();
    let result = match ty {
        Ty::I16 => LocalId(2),
        Ty::I32 => LocalId(3),
        _ => LocalId(1),
    };
    let function: FuncId = turns::prelude(cx, function);
    let value = match kept.len {
        Some(_) => Mir::Elem(kept.global, Box::new(index())),
        None => Mir::Global(kept.global),
    };
    let call = Stmt::Call(Some(result), function, kept.args(value));
    let result = fold::cast(ty, kept.ty.mir(), Mir::Local(result));
    let Some(len) = kept.len else {
        return vec![call, Stmt::SetGlobal(kept.global, result)];
    };
    let next = fold::binary(BinOp::Add, Ty::U16, index(), fold::u16(1));
    let end = fold::u16(len.count());
    vec![
        Stmt::SetLocal(INDEX, fold::u16(0)),
        Stmt::Loop {
            cond: Some(fold::compare(CmpOp::Lt, Ty::U16, index(), end)),
            body: vec![call, Stmt::SetElem(kept.global, index(), result)],
            step: vec![Stmt::SetLocal(INDEX, next)],
        },
    ]
}
