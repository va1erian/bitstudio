//! Calls: functions, hardware operations and events.

use rivet_mir::{Expr as Mir, FuncId, HalOp, Kind, Stmt};
use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, Name};

use super::{Lowerer, Value};
use crate::builtins;
use crate::context::{Checked, START, Symbol};
use crate::declared;
use crate::nearest::Wanted;
use crate::space;
use crate::types::Type;

pub(super) const START_IS_NOT_YOURS: &str =
    "`start` happens once, when the program begins; a program cannot call it";

impl<'a> Lowerer<'_, 'a> {
    pub(super) fn call(&mut self, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        if let Some(done) = self.test_word(name, args) {
            return done;
        }
        if name.text == "color" {
            return self.color(name, args);
        }
        let kind = self.cx.target.kind();
        let missing = space::missing(kind, "", &name.text);
        if Type::named(kind, &name.text).is_some()
            && let Some(message) = missing
        {
            return self.cx.error(name.span, message);
        }
        if missing.is_none() && declared::CONSTRUCTORS.contains(&name.text.as_str()) {
            return self.misplaced_asset(name);
        }
        if name.text == "movement" && kind == Kind::Space {
            return self.movement(name, args);
        }
        if name.text == "vec" && kind == Kind::Space {
            return self.vec(name, args);
        }
        if name.text == "spawn" {
            return self.spawn(name.span, args);
        }
        if name.text == "gradient" {
            let at = self.gradient(name, args)?;
            return Ok(Value::constant(Type::Gradient, at));
        }
        if name.text == "wave" {
            let at = self.wave(name, args)?;
            return Ok(Value::constant(Type::Wave, at));
        }
        if name.text == "spotlight" {
            let at = self.spotlight(name, args)?;
            return Ok(Value::constant(Type::Spotlight, at));
        }
        match self.cx.symbol(&name.text) {
            Some(Symbol::Function(id)) => self.call_with(name, id, Vec::new(), args),
            Some(Symbol::Event(_)) if self.is_start(&name.text, name.span) => {
                self.cx.error(name.span, START_IS_NOT_YOURS)
            }
            Some(Symbol::Event(id)) => self.emit(name, id, args),
            _ if name.text == "rgb" => {
                let message = "there is no `rgb`; write `color(..)`";
                self.cx.error(name.span, message)
            }
            _ => {
                let message = format!("there is no function `{}`", name.text);
                self.cx
                    .unknown(&name.text, name.span, Wanted::Function, message)
            }
        }
    }

    /// `warp(Area::Village, 21)` as a value of type `script`, which makes this call when it
    /// runs. Its values are constants. `call` is all of it.
    pub fn script_call(&mut self, call: &'a Expr, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let text = &name.text;
        let Some(runs) = self.cx.symbol(text) else {
            return self.typed(call, Type::Script);
        };
        let params = match runs {
            Symbol::Event(_) if self.is_start(text, name.span) => {
                return self.cx.error(name.span, START_IS_NOT_YOURS);
            }
            Symbol::Event(id) => self.cx.events[id].params.clone(),
            Symbol::Function(id) if self.cx.functions[id].ret == Type::Unit => {
                self.cx.functions[id].params.clone()
            }
            Symbol::Function(_) => {
                let message = format!("`{text}` gives a value, so it is not a `script`");
                return self.cx.error(name.span, message);
            }
            _ => return self.typed(call, Type::Script),
        };
        let values = self.arguments(name.span, text, &params, args)?;
        let mut with = Vec::new();
        for (value, arg) in values.iter().zip(args) {
            let parts = self.cx.known(arg.span, value)?;
            with.extend(parts.map(|part| (part, value.ty.mir())));
        }
        let value = self.cx.script(runs, with);
        Ok(Value::constant(Type::Script, value))
    }

    /// Whether the program names the event that only its entry may call, or a test, which
    /// begins without it.
    pub(super) fn is_start(&self, name: &str, span: Span) -> bool {
        name == START && span.file != crate::PRELUDE_FILE && !self.cx.is_test(span)
    }

    /// Calls a function with some arguments already known.
    pub(super) fn call_with(
        &mut self,
        name: &Name,
        id: usize,
        known: Vec<Value>,
        args: &'a [Expr],
    ) -> Checked<Value> {
        let info = &self.cx.functions[id];
        let (params, ret, func) = (info.params[known.len()..].to_vec(), info.ret, info.id);
        let values = self.arguments(name.span, &name.text, &params, args)?;
        let all = known.into_iter().chain(values);
        let args = all.flat_map(|v| v.parts).collect();
        self.emit_call(name.span, func, ret, args)
    }

    /// Calls `__part` of the prelude for `front.part` or `front.part_over`. The sheet may
    /// be a tile to count from or a painting, whose cells are in a table.
    pub(super) fn call_part(
        &mut self,
        name: &Name,
        id: usize,
        layer: Option<u8>,
        args: &'a [Expr],
    ) -> Checked<Value> {
        let info = &self.cx.functions[id];
        let (params, ret, func) = (info.params[1..].to_vec(), info.ret, info.id);
        if params.len() != args.len() {
            let (wanted, given) = (params.len(), args.len());
            let message = format!("`{}` takes {wanted} values, not {given}", name.text);
            return self.cx.error(name.span, message);
        }
        let mut painted = false;
        let last = args.len() - 1;
        let values = self.operands(args.iter().zip(params).enumerate(), |l, (i, (arg, ty))| {
            if i < last {
                return l.typed(arg, ty);
            }
            // Not wanted as `tiles`, as a branch would then give a sheet's place, not
            // its first cell.
            let sheet = l.expr(arg, None)?;
            painted = sheet.ty == Type::Sheet;
            if painted || sheet.ty == Type::Tile {
                Ok(sheet)
            } else {
                let found = l.cx.show(sheet.ty);
                l.cx.error(arg.span, format!("expected `tiles`, found `{found}`"))
            }
        })?;
        let bit = |on: bool, bit: i32| if on { bit } else { 0 };
        let how = bit(layer == Some(1), 1) | bit(painted, 4) | bit(name.text == "part_over", 8);
        let how = Value::constant(Type::U8, how);
        let all = [how].into_iter().chain(values).flat_map(|v| v.parts);
        self.emit_call(name.span, func, ret, all.collect())
    }

    pub(super) fn arguments(
        &mut self,
        span: Span,
        name: &str,
        params: &[Type],
        args: &'a [Expr],
    ) -> Checked<Vec<Value>> {
        if params.len() != args.len() {
            let message = format!("`{name}` takes {} values, not {}", params.len(), args.len());
            return self.cx.error(span, message);
        }
        self.operands(args.iter().zip(params), |l, (arg, ty)| l.typed(arg, *ty))
    }

    fn emit_call(&mut self, span: Span, func: FuncId, ret: Type, args: Vec<Mir>) -> Checked<Value> {
        if ret == Type::Unit {
            self.out.push(Stmt::Call(None, func, args));
            return Ok(Value::unit());
        }
        let result = self.local(ret.mir());
        self.out.push(Stmt::Call(Some(result), func, args));
        match ret {
            Type::Vec => self.given(Mir::Local(result), span),
            _ => Ok(Value::new(ret, Mir::Local(result))),
        }
    }

    /// The function of the prelude that `name` stands for. Sounds and
    /// instruments are read before functions are declared, where there is none.
    pub(super) fn prelude_function(&mut self, name: &str, span: Span) -> Checked<usize> {
        match self.cx.symbol(name) {
            Some(Symbol::Function(id)) => Ok(id),
            _ => {
                let message = "this must be known when the program is compiled";
                self.cx.error(span, message)
            }
        }
    }

    /// Calls a function of the prelude with checked arguments.
    pub(super) fn call_prelude(
        &mut self,
        name: &str,
        span: Span,
        args: Vec<Mir>,
    ) -> Checked<Value> {
        let id = self.prelude_function(name, span)?;
        let info = &self.cx.functions[id];
        debug_assert_eq!(info.params.len(), args.len());
        self.emit_call(span, info.id, info.ret, args)
    }

    fn misplaced_asset(&mut self, name: &Name) -> Checked<Value> {
        let word = &name.text;
        let message = format!(
            "`{word}(..)` declares an asset, so it can only be the whole value of a top-level `let`"
        );
        let help = format!("write `let NAME = {word}(..);` at the top of a file, and use `NAME`");
        self.cx.error_help(name.span, message, help)
    }

    /// `color(red, green, blue)` with constants.
    fn color(&mut self, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let parts = self.color_parts(name.span, args)?;
        Ok(Value::constant(
            Type::Color,
            i32::from(self.cx.target.color(parts)),
        ))
    }

    /// `hal::operation(..)`, which only the prelude may write.
    pub(super) fn hal(&mut self, owner: &Name, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let op = builtins::hal(&name.text).filter(|_| owner.text == "hal");
        let Some(op) = op.filter(|_| owner.span.file == crate::PRELUDE_FILE) else {
            let message = format!("there is no function `{}::{}`", owner.text, name.text);
            return self.cx.error(owner.span.to(name.span), message);
        };
        let values = self.operands(args, |l, arg| l.expr(arg, None))?;
        debug_assert!(
            values
                .iter()
                .flat_map(|v| v.parts.as_ref().map(|_| v.ty.mir()))
                .eq(op.params().iter().copied()),
            "wrong types for {op:?} in the prelude"
        );
        Ok(self.emit_hal(op, values.into_iter().flat_map(|v| v.parts).collect()))
    }

    fn emit_hal(&mut self, op: HalOp, args: Vec<Mir>) -> Value {
        let result = op.result().map(|ty| self.local(ty));
        self.out.push(Stmt::Hal(result, op, args));
        // Every operation that has a result gives a `U16`.
        result.map_or_else(Value::unit, |id| Value::new(Type::U16, Mir::Local(id)))
    }

    /// Runs the handlers of an event, which gives no value.
    fn emit(&mut self, event: &Name, id: usize, args: &'a [Expr]) -> Checked<Value> {
        let params = self.cx.events[id].params.clone();
        let mut values = self.arguments(event.span, &event.text, &params, args)?;
        let handlers = self.cx.events[id].handlers.clone();
        if handlers.len() > 1 {
            // A handler may change what the arguments were computed from.
            values = values.into_iter().map(|v| self.save(v)).collect();
        }
        for handler in handlers {
            let args = values.iter().flat_map(|v| v.parts.clone()).collect();
            self.out.push(Stmt::Call(None, handler, args));
        }
        Ok(Value::unit())
    }
}
