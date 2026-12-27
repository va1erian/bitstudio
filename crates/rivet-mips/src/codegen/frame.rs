//! Where a function keeps its locals, and what it does first and last.
//!
//! From `sp` up, a frame has the arguments of calls behind the fourth, the locals
//! without a register, values of expressions that ran out of registers, and the
//! registers that the function has to put back.

use rivet_mir::liveness::Liveness;
use rivet_mir::{Func, LocalId};

use super::usage::Usage;
use crate::{Error, Immediate, Inst, Item, Memory, Reg};

/// The largest frame that every offset reaches.
const LARGEST: u32 = 0x7FF0;

/// Where a local is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    /// In a register, all the time.
    Register(Reg),
    /// In the word at this offset from `sp`.
    Stack(u32),
}

/// The plan of a function's frame.
#[derive(Debug)]
pub struct Frame {
    homes: Vec<Home>,
    /// Bytes for the arguments of calls and the locals.
    fixed: u32,
    /// Words in use for values of expressions, and the most there were.
    spilled: u32,
    most_spilled: u32,
    /// Whether the function calls anything.
    pub calls: bool,
    /// Where `return` goes.
    pub exit: String,
}

impl Frame {
    /// Gives each local a register or a place. Those that are used most come first,
    /// and those that are never needed at the same time may share.
    pub fn plan(func: &Func) -> Frame {
        let usage = Usage::of(func);
        let conflicts = Liveness::of(func).conflicts;
        let arguments = usage.arguments.saturating_sub(Reg::PARAMS.len()) as u32 * 4;
        let mut homes: Vec<Option<Home>> = vec![None; func.locals.len()];
        let mut registers = Reg::SAVED.to_vec();
        if !usage.calls {
            // Parameters stay where they come; what is left of these is free.
            for (home, reg) in homes.iter_mut().zip(Reg::PARAMS).take(func.params.into()) {
                *home = Some(Home::Register(reg));
            }
            registers.splice(0..0, Reg::PARAMS);
        }
        let mut order: Vec<usize> = (0..homes.len()).filter(|&i| homes[i].is_none()).collect();
        order.sort_by_key(|&local| std::cmp::Reverse(usage.weights[local]));
        let mut end = arguments;
        for local in order {
            let near = |other: &LocalId| homes[other.index()];
            let taken: Vec<Home> = conflicts[local].iter().filter_map(|o| near(&o)).collect();
            let places = (arguments..).step_by(4).map(Home::Stack);
            let all = registers.iter().copied().map(Home::Register).chain(places);
            let home = all.into_iter().find(|home| !taken.contains(home));
            if let Some(Home::Stack(at)) = home {
                end = end.max(at + 4);
            }
            homes[local] = home;
        }
        Frame {
            homes: homes.into_iter().flatten().collect(),
            fixed: end,
            spilled: 0,
            most_spilled: 0,
            calls: false,
            exit: String::new(),
        }
    }

    /// Where a local is.
    pub fn home(&self, local: LocalId) -> Home {
        self.homes[local.index()]
    }

    /// A place for one more value, until [`Frame::unspill`].
    pub fn spill(&mut self) -> u32 {
        let at = self.fixed + 4 * self.spilled;
        self.spilled += 1;
        self.most_spilled = self.most_spilled.max(self.spilled);
        at
    }

    /// Gives back the last place.
    pub fn unspill(&mut self) {
        self.spilled -= 1;
    }

    /// Puts a function around its body.
    ///
    /// # Errors
    ///
    /// If the frame is too large.
    pub fn wrap(
        &self,
        name: String,
        func: &Func,
        body: Vec<Item>,
        out: &mut Vec<Item>,
    ) -> Result<(), Error> {
        let kept = self.kept();
        let saved = self.fixed + 4 * self.most_spilled;
        let size = saved + 4 * kept.len() as u32;
        if size > LARGEST {
            let what = format!("`{}` has too many variables", func.name);
            return Err(Error::Invalid(what));
        }
        let keep = |op, out: &mut Vec<Item>| {
            for (reg, at) in kept.iter().zip((saved..).step_by(4)) {
                out.push(Item::Inst(on_stack(op, *reg, at)));
            }
        };
        out.push(Item::Label(name));
        move_stack(-(size as i32), out);
        keep(Memory::Sw, out);
        self.fetch_parameters(func.params, size, out);
        // Without anything to put back, each `return` is one itself.
        let bare = |item| match item {
            Item::Inst(Inst::Jump(to)) if size == 0 && to == self.exit => {
                Item::Inst(Inst::JumpReg(Reg::RA))
            }
            other => other,
        };
        out.extend(body.into_iter().map(bare));
        out.push(Item::Label(self.exit.clone()));
        keep(Memory::Lw, out);
        move_stack(size as i32, out);
        out.push(Item::Inst(Inst::JumpReg(Reg::RA)));
        Ok(())
    }

    /// The registers that the caller wants back.
    fn kept(&self) -> Vec<Reg> {
        let used = |reg: &Reg| self.homes.contains(&Home::Register(*reg));
        let mut kept: Vec<Reg> = Reg::SAVED.into_iter().filter(used).collect();
        kept.extend(self.calls.then_some(Reg::RA));
        kept
    }

    /// Brings the parameters from where the caller has put them.
    fn fetch_parameters(&self, params: u16, size: u32, out: &mut Vec<Item>) {
        for param in 0..params {
            let home = self.home(LocalId(param));
            let inst = match (Reg::PARAMS.get(usize::from(param)), home) {
                (Some(from), Home::Register(to)) if *from == to => continue,
                (Some(from), Home::Register(to)) => Inst::copy(to, *from),
                (Some(from), Home::Stack(at)) => on_stack(Memory::Sw, *from, at),
                (None, home) => {
                    let from = size + 4 * (u32::from(param) - Reg::PARAMS.len() as u32);
                    let (to, stored) = match home {
                        Home::Register(to) => (to, None),
                        Home::Stack(at) => (Reg::AT, Some(at)),
                    };
                    out.push(Item::Inst(on_stack(Memory::Lw, to, from)));
                    match stored {
                        Some(at) => on_stack(Memory::Sw, to, at),
                        None => continue,
                    }
                }
            };
            out.push(Item::Inst(inst));
        }
    }
}

fn move_stack(by: i32, out: &mut Vec<Item>) {
    if by != 0 {
        let (op, sp) = (Immediate::Addiu, Reg::SP);
        out.push(Item::Inst(Inst::Immediate(op, sp, sp, by.into())));
    }
}

/// Loads or stores a word of the frame.
pub fn on_stack(op: Memory, value: Reg, at: u32) -> Inst {
    Inst::Memory(op, value, (at as i32).into(), Reg::SP)
}
