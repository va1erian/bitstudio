//! Calls of functions and of the hardware layer.

use rivet_mir::{Expr, FuncId, HalOp, LocalId, Ty};

use super::{Gen, Operand, label};
use crate::alloc::HAL_ARGS;

impl Gen<'_> {
    pub(super) fn call(&mut self, result: Option<LocalId>, callee: FuncId, args: &[Expr]) {
        let types = &self.program.funcs[callee.index()].locals;
        for (i, (arg, ty)) in args.iter().zip(types).enumerate() {
            let at = self.alloc.local(callee, LocalId(i as u16));
            let mark = self.mark();
            self.set_scalar(at, *ty, arg);
            self.release(mark);
        }
        self.out.call(&label(callee));
        if let Some(result) = result {
            let at = self.alloc.local(self.id, result);
            self.out.with("sta", &Operand::Mem(at));
            if self.func.locals[result.index()] == Ty::I32 {
                self.out.with("stx", &Operand::Mem(at.wrapping_add(2)));
            }
        }
    }

    /// Arguments go into fixed words; the result comes back in A.
    pub(super) fn hal(&mut self, result: Option<LocalId>, op: HalOp, args: &[Expr]) {
        let routine = match op {
            HalOp::EndFrame => "rt_end_frame",
            HalOp::Sprite => "rt_sprite",
            HalOp::SpriteOver => "rt_sprite_over",
            HalOp::SetCell => "rt_set_cell",
            HalOp::GetCell => "rt_get_cell",
            HalOp::MapLine => "rt_map_line",
            HalOp::Scroll => "rt_scroll",
            HalOp::SetColor => "rt_set_color",
            HalOp::Fade => "rt_fade",
            HalOp::Stage => "rt_stage",
            HalOp::Pad => "rt_pad",
            HalOp::Effect => "rt_effect",
            HalOp::Song => "rt_song",
            HalOp::Volume => "rt_volume",
            HalOp::DrawLetter => "rt_draw_letter",
            HalOp::ClearCanvas => "rt_clear_canvas",
            HalOp::CanvasEdge => "rt_canvas_edge",
            HalOp::FillCanvas => "rt_fill_canvas",
            HalOp::FlipCanvas => "rt_flip_canvas",
            HalOp::ShowCanvas => "rt_show_canvas",
            HalOp::CanvasLeft => "rt_canvas_left",
            HalOp::ReadSave => "rt_read_save",
            HalOp::WriteSave => "rt_write_save",
            // Nothing to print on: the argument is pure, so skip it too. `validate`
            // refuses programs with the others.
            HalOp::Log | HalOp::Voice | HalOp::Card => return,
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
            | HalOp::Stick
            | HalOp::Lack
            | HalOp::TestTurn
            | HalOp::TestValue
            | HalOp::TestFail => return,
            // Only runs of no lines are in range, and the runtime lacks it.
            HalOp::Lines if self.program.assets.lines.is_empty() => return,
            HalOp::Lines => "rt_lines",
            HalOp::Spans => "rt_spans",
            HalOp::Spotlight => "rt_spotlight",
        };
        for (i, arg) in args.iter().enumerate() {
            let mark = self.mark();
            self.assign16(&Operand::Mem(HAL_ARGS + 2 * i as u16), arg);
            self.release(mark);
        }
        let has_sa1 = self.alloc.cartridge.has_sa1();
        self.out
            .call(if has_sa1 { asked(routine) } else { routine });
        if let Some(result) = result {
            let at = self.alloc.local(self.id, result);
            self.out.with("sta", &Operand::Mem(at));
        }
    }
}

/// The routine to call for `routine` on the SA-1: another one if only the console's
/// processor can do that (runtime/sa1.s).
fn asked(routine: &'static str) -> &'static str {
    match routine {
        "rt_stage" => "ask_stage",
        "rt_effect" => "ask_effect",
        "rt_song" => "ask_song",
        "rt_volume" => "ask_volume",
        "rt_show_canvas" => "ask_show_canvas",
        "rt_canvas_left" => "ask_canvas_left",
        _ => routine,
    }
}
