//! Shared helpers for building MIR programs by hand.

#![allow(dead_code, reason = "each test binary uses its own part")]

use rivet_machine::{Machine, Pad};
use rivet_mir::assets::Assets;
use rivet_mir::{
    BinOp, CmpOp, Expr, Func, FuncId, Global, GlobalId, HalOp, LocalId, Program, Stmt, Table,
    Target, Ty,
};
use rivet_pc::{Image, PcMachine, build};

/// A small deterministic generator (xorshift64*).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number below `limit`.
    pub fn below(&mut self, limit: usize) -> usize {
        (self.next_u64() % limit as u64) as usize
    }

    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}

pub fn c(value: i32, ty: Ty) -> Expr {
    Expr::Const(value, ty)
}

pub fn int(value: i32) -> Expr {
    c(value, Ty::I32)
}

pub fn local(id: u16) -> Expr {
    Expr::Local(LocalId(id))
}

pub fn global(id: u16) -> Expr {
    Expr::Global(GlobalId(id))
}

pub fn set(id: u16, value: Expr) -> Stmt {
    Stmt::SetLocal(LocalId(id), value)
}

pub fn bin(op: BinOp, ty: Ty, a: Expr, b: Expr) -> Expr {
    Expr::Binary(op, ty, Box::new(a), Box::new(b))
}

pub fn cmp(op: CmpOp, ty: Ty, a: Expr, b: Expr) -> Expr {
    Expr::Compare(op, ty, Box::new(a), Box::new(b))
}

pub fn cast(ty: Ty, a: Expr) -> Expr {
    Expr::Cast(ty, Box::new(a))
}

pub fn hal(op: HalOp, args: &[i32]) -> Stmt {
    let args = args.iter().zip(op.params()).map(|(&v, &ty)| c(v, ty));
    Stmt::Hal(None, op, args.collect())
}

pub fn log(value: Expr) -> Stmt {
    Stmt::Hal(None, HalOp::Log, vec![value])
}

pub fn end_frame() -> Stmt {
    hal(HalOp::EndFrame, &[])
}

/// `for (;;) body`.
pub fn forever(body: Vec<Stmt>) -> Stmt {
    Stmt::Loop {
        cond: None,
        body,
        step: Vec::new(),
    }
}

/// `for (l = 0; l < count; l += 1) body` over a `U16` local.
pub fn count(l: u16, count: i32, body: Vec<Stmt>) -> [Stmt; 2] {
    let step = bin(BinOp::Add, Ty::U16, local(l), c(1, Ty::U16));
    [
        set(l, c(0, Ty::U16)),
        Stmt::Loop {
            cond: Some(cmp(CmpOp::Lt, Ty::U16, local(l), c(count, Ty::U16))),
            body,
            step: vec![set(l, step)],
        },
    ]
}

pub fn func(name: &str, params: u16, locals: &[Ty], ret: Option<Ty>, body: Vec<Stmt>) -> Func {
    Func {
        name: name.into(),
        params,
        locals: locals.to_vec(),
        ret,
        body,
    }
}

pub fn scalar(name: &str, ty: Ty, value: i32) -> Global {
    Global {
        name: name.into(),
        ty,
        len: None,
        init: vec![value],
    }
}

pub fn array(name: &str, ty: Ty, len: u16, init: &[i32]) -> Global {
    Global {
        name: name.into(),
        ty,
        len: Some(len),
        init: init.to_vec(),
    }
}

pub fn table(name: &str, ty: Ty, data: &[i32]) -> Table {
    Table {
        name: name.into(),
        ty,
        data: data.to_vec(),
    }
}

/// A program whose first function is its entry.
pub fn program(funcs: Vec<Func>) -> Program {
    Program {
        target: Target::Pc,
        title: "Test".into(),
        files: vec!["file.rv".into()],
        globals: Vec::new(),
        tables: Vec::new(),
        funcs,
        entry: FuncId(0),
        at_blank: None,
        assets: Assets::default(),
    }
}

/// A program that runs `body` once and then only ends frames.
pub fn once(locals: &[Ty], mut body: Vec<Stmt>) -> Program {
    body.push(forever(vec![end_frame()]));
    program(vec![func("main", 0, locals, None, body)])
}

pub fn machine(program: &Program) -> PcMachine {
    PcMachine::new(build(program).expect("the program builds"))
}

/// Runs one frame with no buttons held.
pub fn step(machine: &mut PcMachine) {
    machine.step([Pad::default(); 2]).expect("the program runs");
}

/// The message of the error the first frame fails with.
pub fn failure(program: &Program) -> String {
    let mut machine = machine(program);
    let error = machine.step([Pad::default(); 2]);
    error.expect_err("the program fails").0
}

/// What the program logs in its first frame.
pub fn logged(program: &Program) -> Vec<i32> {
    let mut machine = machine(program);
    step(&mut machine);
    let lines = machine.take_log();
    lines.iter().map(|l| l.parse().expect("a number")).collect()
}

/// Loads damaged copies of images and runs those that are accepted, which must not
/// panic. Returns how many there were.
pub fn run_mutants(seeds: &[Vec<u8>], rounds: usize) -> usize {
    let mut rng = Rng::new(0x5EED);
    let mut accepted = 0;
    for round in 0..rounds {
        let mut bytes = seeds[round % seeds.len()].clone();
        mutate(&mut rng, &mut bytes);
        let Ok(image) = Image::from_bytes(&bytes) else {
            continue;
        };
        accepted += 1;
        let _ = image.to_bytes();
        let mut vm = PcMachine::new(image);
        vm.set_budget(2000);
        for _ in 0..3 {
            if vm.step([Pad(u16::MAX); 2]).is_err() {
                break;
            }
        }
    }
    accepted
}

fn mutate(rng: &mut Rng, bytes: &mut Vec<u8>) {
    for _ in 0..1 + rng.below(4) {
        if bytes.is_empty() {
            return;
        }
        let at = rng.below(bytes.len());
        match rng.below(6) {
            0 => bytes[at] ^= 1 << rng.below(8),
            1 => bytes[at] = rng.next_u64() as u8,
            // Extreme words, for lengths, slots and targets.
            2 => {
                let word = rng.pick(&[0, 1, u32::MAX, i32::MAX as u32, 1 << 22, 255]);
                for (i, byte) in word.to_le_bytes().into_iter().enumerate() {
                    if let Some(out) = bytes.get_mut(at + i) {
                        *out = byte;
                    }
                }
            }
            // Small changes keep references plausible but wrong.
            3 => bytes[at] = bytes[at].wrapping_add(1),
            4 => {
                let from = rng.below(bytes.len());
                let chunk: Vec<u8> = bytes[from..].iter().copied().take(17).collect();
                for (out, byte) in bytes[at..].iter_mut().zip(chunk) {
                    *out = byte;
                }
            }
            _ => {
                bytes.remove(at);
            }
        }
    }
}
