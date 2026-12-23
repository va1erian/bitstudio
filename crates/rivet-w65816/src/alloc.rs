//! Where everything lives in bank `$7E`.
//!
//! | range | use |
//! |---|---|
//! | `$0000-$000F` | hardware layer arguments |
//! | `$0010-$002F` | arithmetic routines |
//! | `$0030-$005F` | runtime routines and variables |
//! | `$0060-$009F` | expression temporaries |
//! | `$00A0-$00FF` | the most used locals and scalar globals |
//! | `$0100-$1AFF` | the other locals |
//! | `$1B00-$1FFF` | stack |
//! | `$2000-$47FF` | the runtime's buffers |
//! | `$4800-$FFFF` | globals |
//!
//! Without recursion every local can have a fixed address. Two functions may
//! share one when neither can be active while the other is.

mod locals;

use rivet_mir::{FuncId, GlobalId, LocalId, Program, Ty};

pub(crate) const HAL_ARGS: u16 = 0x00;
pub(crate) const MATH_A: u16 = 0x10;
pub(crate) const MATH_B: u16 = 0x14;
pub(crate) const MATH_R: u16 = 0x18;
pub(crate) const TEMPS: u16 = 0x60;
/// Bytes of temporaries.
pub(crate) const TEMPS_SIZE: u16 = 0x40;
/// Where global arrays and the remaining scalars start.
pub(crate) const GLOBALS: u16 = 0x4800;

/// The addresses of a program's variables.
pub(crate) struct Allocation {
    globals: Vec<u16>,
    locals: Vec<Vec<u16>>,
    /// The first address above the last global.
    pub globals_end: u32,
}

/// Work RAM a scalar of type `ty` takes: whole words.
pub(crate) fn words(ty: Ty) -> u16 {
    if ty == Ty::I32 { 4 } else { 2 }
}

impl Allocation {
    pub fn global(&self, id: GlobalId) -> u16 {
        self.globals[id.index()]
    }

    pub fn local(&self, func: FuncId, id: LocalId) -> u16 {
        self.locals[func.index()][id.index()]
    }

    /// Places every variable, or says why it cannot.
    pub fn new(program: &Program) -> Result<Allocation, String> {
        let mut globals = vec![0u16; program.globals.len()];
        // Scalar globals compete with locals for the direct page.
        let placed = locals::place(program)?;
        let mut next = u32::from(GLOBALS);
        for (i, global) in program.globals.iter().enumerate() {
            if let Some(at) = placed.globals[i] {
                globals[i] = at;
                continue;
            }
            let size = u32::from(words(global.ty)) * u32::from(global.len.unwrap_or(1));
            globals[i] = next as u16;
            next += size;
            if next > 0x1_0000 {
                return Err("global variables do not fit in bank $7E".into());
            }
        }
        Ok(Allocation {
            globals,
            locals: placed.locals,
            globals_end: next,
        })
    }
}
