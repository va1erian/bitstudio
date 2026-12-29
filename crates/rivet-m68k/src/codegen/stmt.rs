//! Statements, calls and function bodies.

use rivet_mir::{Expr, FuncId, HalOp, LocalId, Stmt, Ty};

use super::Gen;
use super::operand::{absolute, move_size};
use super::regs::Kept;

/// The runtime routine of an operation; `Log` has none on a console.
fn routine(op: HalOp) -> Option<&'static str> {
    Some(match op {
        HalOp::EndFrame => "hal_end_frame",
        HalOp::Sprite => "hal_sprite",
        HalOp::SpriteOver => "hal_sprite_over",
        HalOp::SetCell => "hal_set_cell",
        HalOp::GetCell => "hal_get_cell",
        HalOp::MapLine => "hal_map_line",
        HalOp::Scroll => "hal_scroll",
        HalOp::SetColor => "hal_set_color",
        HalOp::Fade => "hal_fade",
        HalOp::Stage => "hal_stage",
        HalOp::Pad => "hal_pad",
        HalOp::Voice => "hal_voice",
        HalOp::DrawLetter => "hal_draw_letter",
        HalOp::ClearCanvas => "hal_clear_canvas",
        HalOp::CanvasEdge => "hal_canvas_edge",
        HalOp::FillCanvas => "hal_fill_canvas",
        HalOp::FlipCanvas => "hal_flip_canvas",
        HalOp::ShowCanvas => "hal_show_canvas",
        HalOp::CanvasLeft => "hal_canvas_left",
        HalOp::Lines => "hal_lines",
        HalOp::ReadSave => "hal_read_save",
        HalOp::WriteSave => "hal_write_save",
        // `rom::build` refuses programs with the others.
        HalOp::Log | HalOp::Effect | HalOp::Song | HalOp::Volume | HalOp::Card => return None,
        HalOp::Letter
        | HalOp::Transform
        | HalOp::Mesh
        | HalOp::Lens
        | HalOp::Light
        | HalOp::Backdrop
        | HalOp::Fog
        | HalOp::Picture
        | HalOp::Paint
        | HalOp::Lamp
        | HalOp::Glow
        | HalOp::Sides
        | HalOp::Spans
        | HalOp::Spotlight
        | HalOp::Stick
        | HalOp::Lack
        | HalOp::TestTurn
        | HalOp::TestValue
        | HalOp::TestFail => return None,
    })
}

impl Gen<'_> {
    pub(super) fn function_body(&mut self) {
        let func = self.function();
        self.calls = 0;
        self.walks.enter();
        self.place(&format!("fn{}", self.func.0));
        self.out
            .push_str(&format!("; {}\n", func.name.escape_default()));
        for local in 0..func.params {
            if let Some(r) = self.register_of(LocalId(local)) {
                self.reload(LocalId(local), r);
            }
        }
        self.block(&func.body);
        if !matches!(func.body.last(), Some(Stmt::Return(_))) {
            self.asm("rts");
        }
    }

    /// Loads a register local from its address.
    fn reload(&mut self, local: LocalId, r: u8) {
        let size = move_size(self.function().locals[local.index()]);
        let at = absolute(self.layout.locals[self.func.index()][local.index()]);
        self.asm(format_args!("move.{size} {at},d{r}"));
    }

    fn block(&mut self, body: &[Stmt]) {
        for stmt in body {
            self.statement(stmt);
        }
    }

    fn statement(&mut self, stmt: &Stmt) {
        match stmt {
            // Only the PC's lowering makes it: a console checks nothing.
            Stmt::Fail(_) => {}
            Stmt::Line(at) => {
                let file = self.program.files.get(usize::from(at.file));
                let file = file.map_or("?", String::as_str).escape_default();
                self.out.push_str(&format!("; {file}:{}\n", at.line));
            }
            Stmt::SetLocal(id, value) => self.set_local(*id, value),
            Stmt::SetGlobal(id, value) => self.set_global(*id, value),
            Stmt::SetElem(id, index, value) => self.set_element(*id, index, value),
            Stmt::Call(dst, callee, args) => self.call(*dst, *callee, args),
            Stmt::Hal(dst, op, args) => self.hardware(*dst, *op, args),
            Stmt::If(cond, then, other) => self.choice(cond, then, other),
            Stmt::Loop { cond, body, step } => self.repeat(cond.as_ref(), body, step),
            Stmt::Break => {
                if let Some((_, end)) = self.loops.last() {
                    let end = end.clone();
                    self.asm(format_args!("bra {end}"));
                }
            }
            Stmt::Continue => {
                if let Some((next, _)) = self.loops.last() {
                    let next = next.clone();
                    self.asm(format_args!("bra {next}"));
                }
            }
            Stmt::Return(value) => {
                if let Some(value) = value {
                    self.free &= !1;
                    self.eval(value, 0);
                    self.free |= 1;
                }
                self.asm("rts");
            }
        }
    }

    fn choice(&mut self, cond: &Expr, then: &[Stmt], other: &[Stmt]) {
        let no = self.label();
        self.branch(cond, &no, false);
        self.block(then);
        if other.is_empty() {
            self.place(&no);
            return;
        }
        let end = self.label();
        self.asm(format_args!("bra {end}"));
        self.place(&no);
        self.block(other);
        self.place(&end);
    }

    /// The condition sits after the step, so an iteration has one branch.
    fn repeat(&mut self, cond: Option<&Expr>, body: &[Stmt], step: &[Stmt]) {
        let (top, test) = (self.label(), self.label());
        let (next, end) = (self.label(), self.label());
        self.start_walk();
        if cond.is_some() {
            self.asm(format_args!("bra {test}"));
        }
        self.place(&top);
        self.loops.push((next.clone(), end.clone()));
        self.block(body);
        self.place(&next);
        self.block(step);
        self.finish_walk();
        self.loops.pop();
        self.place(&test);
        match cond {
            Some(cond) => self.branch(cond, &top, true),
            None => self.asm(format_args!("bra {top}")),
        }
        self.place(&end);
    }

    fn call(&mut self, dst: Option<LocalId>, callee: FuncId, args: &[Expr]) {
        for (i, arg) in args.iter().enumerate() {
            let ty = self.program.funcs[callee.index()].locals[i];
            let address = self.layout.locals[callee.index()][i];
            self.set_memory(address, ty, arg, |_| false);
        }
        let kept = self.registers.kept[self.func.index()][self.calls].clone();
        self.calls += 1;
        for Kept {
            local, register, ..
        } in kept.iter().filter(|kept| kept.store)
        {
            let size = move_size(self.function().locals[local.index()]);
            let at = absolute(self.layout.locals[self.func.index()][local.index()]);
            self.asm(format_args!("move.{size} d{register},{at}"));
        }
        self.asm(format_args!("jsr fn{}", callee.0));
        for kept in &kept {
            self.reload(kept.local, kept.register);
        }
        self.result(dst);
    }

    /// Stores `d0`, the result of a call, into `dst`.
    fn result(&mut self, dst: Option<LocalId>) {
        let Some(dst) = dst else { return };
        let size = move_size(self.function().locals[dst.index()]);
        let target = self.local_source(dst, size).text();
        self.asm(format_args!("move.{size} d0,{target}"));
    }

    /// Arguments go to the runtime's argument words, in order.
    fn hardware(&mut self, dst: Option<LocalId>, op: HalOp, args: &[Expr]) {
        let Some(routine) = routine(op) else { return };
        if op == HalOp::Lines && self.program.assets.lines.is_empty() {
            // Only runs of no lines are in range, and the runtime lacks it.
            return;
        }
        for (i, (arg, &ty)) in args.iter().zip(op.params()).enumerate() {
            debug_assert!(ty != Ty::I32);
            let address = super::HIGH + 2 * i as u32;
            // A whole word, so the runtime need not know the type.
            let size = if ty == Ty::U8 { Ty::U16 } else { ty };
            self.set_memory(address, size, arg, |_| false);
        }
        self.asm(format_args!("jsr {routine}"));
        self.result(dst);
    }
}
