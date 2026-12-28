//! The interpreter loop. All of its state is data, so it can stop at any
//! hardware operation and resume later.

use rivet_mir::HalOp;

use crate::image::Image;
use crate::math;
use crate::op::{MessageId, Op, RegionId, Slot};

/// The deepest call chain. Rivet forbids recursion, so only a hand-made image
/// can reach it.
const MAX_DEPTH: usize = 4096;

/// A hardware operation the program is waiting for.
pub(crate) struct HalCall {
    pub op: HalOp,
    pub dst: Slot,
    pub args: Slot,
}

/// Why execution cannot continue.
pub(crate) enum Fault {
    Index {
        region: RegionId,
        index: i32,
    },
    /// The program stopped itself.
    Failed(MessageId),
    Budget,
    Depth,
    EntryReturned,
    BadPc,
}

/// Watches the program run, one instruction at a time.
pub(crate) trait Probe {
    /// Whether [`Probe::before`] is called at all. When not, the interpreter
    /// is compiled without it and loses no speed.
    const ACTIVE: bool;

    /// Called before the instruction at `pc` runs, `depth` calls deep. When it
    /// returns true the machine stops there, with the instruction still to run.
    fn before(&mut self, pc: usize, depth: usize, memory: &[i32]) -> bool;
}

/// The probe of a machine nobody debugs.
pub(crate) struct Unwatched;

impl Probe for Unwatched {
    const ACTIVE: bool = false;

    fn before(&mut self, _: usize, _: usize, _: &[i32]) -> bool {
        false
    }
}

/// Where a call returns to.
struct Frame {
    pc: usize,
    dst: Slot,
}

/// Where a program goes on: all of it that is not in the memory, so that several can
/// share that.
pub(crate) struct Thread {
    pc: usize,
    stack: Vec<Frame>,
}

impl Thread {
    /// One that begins with the instruction at `pc`.
    pub(crate) fn at(pc: u32) -> Thread {
        Thread {
            pc: pc as usize,
            stack: Vec::new(),
        }
    }
}

/// The registers of a running program. `memory` is indexed by validated slots
/// only, see [`Image`].
pub(crate) struct Vm {
    pub memory: Vec<i32>,
    pc: usize,
    stack: Vec<Frame>,
}

impl Vm {
    pub(crate) fn new(image: &Image) -> Vm {
        Vm {
            memory: image.initial_memory(),
            pc: image.entry as usize,
            stack: Vec::new(),
        }
    }

    /// Goes on with `other`, and leaves there what ran until now.
    pub(crate) fn switch(&mut self, other: &mut Thread) {
        std::mem::swap(&mut self.pc, &mut other.pc);
        std::mem::swap(&mut self.stack, &mut other.stack);
    }

    /// The index of the instruction last started.
    pub(crate) fn last_pc(&self) -> usize {
        self.pc.saturating_sub(1)
    }

    /// The index of the next instruction.
    pub(crate) fn pc(&self) -> usize {
        self.pc
    }

    /// Where the open calls return to, the innermost last. Their number is the
    /// depth a [`Probe`] is told.
    pub(crate) fn returns(&self) -> impl DoubleEndedIterator<Item = usize> + ExactSizeIterator {
        self.stack.iter().map(|frame| frame.pc)
    }

    /// Runs until the next hardware operation, taking the instructions it
    /// executes out of `budget`. `None` means that `probe` stopped it first.
    pub(crate) fn run<P: Probe>(
        &mut self,
        image: &Image,
        budget: &mut u32,
        probe: &mut P,
    ) -> Result<Option<HalCall>, Fault> {
        let code = image.code.as_slice();
        let mem = self.memory.as_mut_slice();
        let mut pc = self.pc;
        let mut left = *budget;

        macro_rules! get {
            ($slot:expr) => {
                mem[$slot.at()]
            };
        }
        macro_rules! jump_if {
            ($cond:expr, $to:expr) => {
                if $cond {
                    pc = $to.0 as usize;
                }
            };
        }

        let outcome = loop {
            let Some(&op) = code.get(pc) else {
                pc += 1;
                break Err(Fault::BadPc);
            };
            if P::ACTIVE && probe.before(pc, self.stack.len(), mem) {
                break Ok(None);
            }
            pc += 1;
            if left == 0 {
                break Err(Fault::Budget);
            }
            left -= 1;
            match op {
                Op::Const { dst, imm } => get!(dst) = imm,
                Op::Move { dst, src } => get!(dst) = get!(src),
                Op::Wrap { ty, dst, src } => get!(dst) = ty.wrap(i64::from(get!(src))),
                Op::Neg { ty, dst, src } => get!(dst) = math::sub(ty, 0, get!(src)),
                Op::Not { ty, dst, src } => get!(dst) = ty.wrap(i64::from(!get!(src))),
                Op::IsZero { dst, src } => get!(dst) = i32::from(get!(src) == 0),
                Op::Add { ty, dst, a, b } => get!(dst) = math::add(ty, get!(a), get!(b)),
                Op::Sub { ty, dst, a, b } => get!(dst) = math::sub(ty, get!(a), get!(b)),
                Op::Mul { ty, dst, a, b } => get!(dst) = math::mul(ty, get!(a), get!(b)),
                Op::Div { ty, dst, a, b } => get!(dst) = math::div(ty, get!(a), get!(b)),
                Op::Rem { dst, a, b } => get!(dst) = math::rem(get!(a), get!(b)),
                Op::And { dst, a, b } => get!(dst) = get!(a) & get!(b),
                Op::Or { dst, a, b } => get!(dst) = get!(a) | get!(b),
                Op::Xor { dst, a, b } => get!(dst) = get!(a) ^ get!(b),
                Op::Shl { ty, dst, a, b } => get!(dst) = math::shl(ty, get!(a), get!(b)),
                Op::Shr { dst, a, b } => get!(dst) = math::shr(get!(a), get!(b)),
                Op::FixMul { dst, a, b } => get!(dst) = math::fix_mul(get!(a), get!(b)),
                Op::FixDiv { dst, a, b } => get!(dst) = math::fix_div(get!(a), get!(b)),
                Op::AddImm { ty, dst, a, imm } => get!(dst) = math::add(ty, get!(a), imm),
                Op::MulImm { ty, dst, a, imm } => get!(dst) = math::mul(ty, get!(a), imm),
                Op::DivImm { ty, dst, a, imm } => get!(dst) = math::div(ty, get!(a), imm),
                Op::RemImm { dst, a, imm } => get!(dst) = math::rem(get!(a), imm),
                Op::AndImm { dst, a, imm } => get!(dst) = get!(a) & imm,
                Op::OrImm { dst, a, imm } => get!(dst) = get!(a) | imm,
                Op::XorImm { dst, a, imm } => get!(dst) = get!(a) ^ imm,
                Op::ShlImm { ty, dst, a, imm } => get!(dst) = math::shl(ty, get!(a), imm),
                Op::ShrImm { dst, a, imm } => get!(dst) = math::shr(get!(a), imm),
                Op::Set { cmp, dst, a, b } => {
                    get!(dst) = i32::from(math::compare(cmp, get!(a), get!(b)));
                }
                Op::Jump { to } => pc = to.0 as usize,
                Op::JEq { a, b, to } => jump_if!(get!(a) == get!(b), to),
                Op::JNe { a, b, to } => jump_if!(get!(a) != get!(b), to),
                Op::JLt { a, b, to } => jump_if!(get!(a) < get!(b), to),
                Op::JLe { a, b, to } => jump_if!(get!(a) <= get!(b), to),
                Op::JEqImm { a, imm, to } => jump_if!(get!(a) == imm, to),
                Op::JNeImm { a, imm, to } => jump_if!(get!(a) != imm, to),
                Op::JLtImm { a, imm, to } => jump_if!(get!(a) < imm, to),
                Op::JLeImm { a, imm, to } => jump_if!(get!(a) <= imm, to),
                Op::JGtImm { a, imm, to } => jump_if!(get!(a) > imm, to),
                Op::JGeImm { a, imm, to } => jump_if!(get!(a) >= imm, to),
                Op::Load { dst, region, index } => {
                    let index = get!(index);
                    match image.element(region, index) {
                        Some(slot) => get!(dst) = get!(slot),
                        None => break Err(Fault::Index { region, index }),
                    }
                }
                Op::Store { region, index, src } => {
                    let index = get!(index);
                    match image.element(region, index) {
                        Some(slot) => get!(slot) = get!(src),
                        None => break Err(Fault::Index { region, index }),
                    }
                }
                Op::Fail { message } => break Err(Fault::Failed(message)),
                Op::Call { to, dst } => {
                    if self.stack.len() >= MAX_DEPTH {
                        break Err(Fault::Depth);
                    }
                    self.stack.push(Frame { pc, dst });
                    pc = to.0 as usize;
                }
                Op::Ret { src } => {
                    let Some(frame) = self.stack.pop() else {
                        break Err(Fault::EntryReturned);
                    };
                    get!(frame.dst) = get!(src);
                    pc = frame.pc;
                }
                Op::Hal { op, dst, args } => break Ok(Some(HalCall { op, dst, args })),
            }
        };
        self.pc = pc;
        *budget = left;
        outcome
    }
}
