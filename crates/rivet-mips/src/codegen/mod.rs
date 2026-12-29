//! From MIR to instructions.
//!
//! In a register, a value is always as wide as the register: narrow types are
//! extended by their own sign or by zeros, and results that may leave the range of
//! their type are wrapped at once ([`Need::Exact`]), unless nobody looks at the bits
//! above it ([`Need::Low`]).
//!
//! Functions get their first four arguments in `a0` to `a3` and the others from
//! `0(sp)` on, and return in `v0`. They keep `s0` to `s8`, `gp` and `sp`.

mod binary;
mod cond;
mod data;
mod expr;
mod frame;
mod muldiv;
mod stmt;
mod usage;

use rivet_mir::{Expr, Func, FuncId, HalOp, Program, Ty};

use crate::{Error, Inst, Item, Reg, Section};
use frame::Frame;

/// Which bits of a value count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Need {
    /// Those that its type has. The others may be anything.
    Low,
    /// All 32: the value is in the range of its type.
    Exact,
}

/// The routine of the runtime that does a hardware operation. It gets its arguments
/// like a compiled function, and may change what one may.
pub const fn routine(op: HalOp) -> &'static str {
    match op {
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
        HalOp::Stick => "hal_stick",
        HalOp::Voice => "hal_voice",
        HalOp::Log => "hal_log",
        HalOp::Letter => "hal_letter",
        HalOp::DrawLetter => "hal_draw_letter",
        HalOp::Lines => "hal_lines",
        HalOp::Spans => "hal_spans",
        HalOp::Spotlight => "hal_spotlight",
        HalOp::ClearCanvas => "hal_clear_canvas",
        HalOp::CanvasEdge => "hal_canvas_edge",
        HalOp::FillCanvas => "hal_fill_canvas",
        HalOp::FlipCanvas => "hal_flip_canvas",
        HalOp::ShowCanvas => "hal_show_canvas",
        HalOp::CanvasLeft => "hal_canvas_left",
        HalOp::Effect => "hal_effect",
        HalOp::Song => "hal_song",
        HalOp::Volume => "hal_volume",
        HalOp::ReadSave => "hal_read_save",
        HalOp::WriteSave => "hal_write_save",
        HalOp::Card => "hal_card",
        HalOp::Transform => "hal_transform",
        HalOp::Mesh => "hal_mesh",
        HalOp::Lens => "hal_lens",
        HalOp::Light => "hal_light",
        HalOp::Backdrop => "hal_backdrop",
        HalOp::Fog => "hal_fog",
        HalOp::Picture => "hal_picture",
        HalOp::Paint => "hal_paint",
        HalOp::Lamp => "hal_lamp",
        HalOp::Glow => "hal_glow",
        HalOp::Sides => "hal_sides",
        // Only a program for the PC has these.
        HalOp::Lack => "hal_lack",
        HalOp::TestTurn | HalOp::TestValue | HalOp::TestFail => "hal_test",
    }
}

/// Compiles a program. The label of function `n` is `fn<n>`, that of global `n` is
/// `g<n>`, `game_entry` is where it begins and `game_at_blank` what the runtime calls at
/// each vertical blank.
///
/// These items have to come before those of a runtime, which has to have the
/// [`routine`] of each operation in use and [`MATH`](crate::MATH).
///
/// # Errors
///
/// [`Error::Invalid`] if a function has more variables than one can reach.
pub fn generate(program: &Program) -> Result<Vec<Item>, Error> {
    let near = data::near(program);
    let mut out = vec![
        Item::Section(Section::Text),
        Item::Label("game_entry".into()),
        Item::Inst(Inst::Jump(function_label(program.entry))),
        Item::Label("game_at_blank".into()),
        Item::Inst(match program.at_blank {
            Some(id) => Inst::Jump(function_label(id)),
            None => Inst::JumpReg(Reg::RA),
        }),
    ];
    let mut labels = 0;
    for (id, func) in program.funcs.iter().enumerate() {
        let mut generator = Gen::new(program, func, &near, labels);
        generator.function();
        labels = generator.labels;
        let name = function_label(FuncId(id as u16));
        generator.frame.wrap(name, func, generator.out, &mut out)?;
    }
    data::tables(program, &mut out);
    data::globals(program, &mut out);
    Ok(out)
}

fn function_label(id: FuncId) -> String {
    format!("fn{}", id.0)
}

/// Compiles one function.
struct Gen<'p> {
    program: &'p Program,
    func: &'p Func,
    /// The globals that one instruction reaches.
    near: &'p [bool],
    frame: Frame,
    out: Vec<Item>,
    /// How many labels there are so far, in the whole program.
    labels: u32,
    /// Which of [`Reg::TEMPS`] hold nothing, a bit each.
    free: u8,
    /// Where `continue` and `break` go, the innermost loop last.
    loops: Vec<(String, String)>,
}

impl<'p> Gen<'p> {
    fn new(program: &'p Program, func: &'p Func, near: &'p [bool], labels: u32) -> Self {
        Gen {
            program,
            func,
            near,
            frame: Frame::plan(func),
            out: Vec::new(),
            labels,
            free: u8::MAX,
            loops: Vec::new(),
        }
    }

    fn type_of(&self, expr: &Expr) -> Ty {
        self.program.type_of(self.func, expr)
    }

    fn emit(&mut self, inst: Inst) {
        self.out.push(Item::Inst(inst));
    }

    fn label(&mut self) -> String {
        self.labels += 1;
        format!("L{}", self.labels)
    }

    fn place(&mut self, label: String) {
        self.out.push(Item::Label(label));
    }

    /// Calls a routine. The function then has to keep where it returns to.
    fn call_label(&mut self, label: String) {
        self.frame.calls = true;
        self.emit(Inst::Call(label));
    }

    /// Takes a register for a value of an expression. [`Gen::pair`] sees to it that
    /// there is one.
    fn take(&mut self) -> Reg {
        let first = self.free.trailing_zeros() as usize;
        self.free &= self.free.wrapping_sub(1);
        Reg::TEMPS[first]
    }

    /// Gives back a register from [`Gen::take`]; does nothing with others.
    fn release(&mut self, reg: Reg) {
        if let Some(at) = Reg::TEMPS.iter().position(|temp| *temp == reg) {
            self.free |= 1 << at;
        }
    }
}
