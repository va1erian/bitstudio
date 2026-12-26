//! Random MIR programs without hardware operations.

#[path = "rng.rs"]
mod rng;

use rivet_mir::assets::Assets;
use rivet_mir::{
    BinOp, CmpOp, Expr, Func, FuncId, Global, GlobalId, LocalId, LogicOp, Program, Stmt, Table,
    TableId, Target, Ty, UnOp,
};

use rng::Rng;

const TYPES: [Ty; 4] = [Ty::U8, Ty::U16, Ty::I16, Ty::I32];
/// Array lengths are powers of two or not, to vary how indices are built.
const LENGTHS: [u16; 3] = [8, 13, 16];
/// Locals `0..4*PER_TYPE` hold values; the rest are loop counters.
const PER_TYPE: usize = 2;
const VALUES: usize = 4 * PER_TYPE;
const COUNTERS: usize = 3;

struct Gen<'r> {
    rng: &'r mut Rng,
    globals: Vec<Global>,
    tables: Vec<Table>,
    funcs: Vec<Func>,
    /// Loop nesting, which picks the counter.
    depth: usize,
    /// Some programs have deep expressions, which run out of registers.
    deeper: u32,
}

fn local_type(index: usize) -> Ty {
    if index < VALUES {
        TYPES[index / PER_TYPE]
    } else {
        Ty::U16
    }
}

fn type_index(ty: Ty) -> usize {
    TYPES.iter().position(|&t| t == ty).unwrap_or(0)
}

impl Gen<'_> {
    fn local_of(&mut self, ty: Ty) -> LocalId {
        let slot = self.rng.below(PER_TYPE as u64) as usize;
        LocalId((type_index(ty) * PER_TYPE + slot) as u16)
    }

    fn global_of(&mut self, ty: Ty, array: bool) -> GlobalId {
        let fits: Vec<usize> = (0..self.globals.len())
            .filter(|&i| self.globals[i].ty == ty && self.globals[i].len.is_some() == array)
            .collect();
        GlobalId(fits[self.rng.below(fits.len() as u64) as usize] as u16)
    }

    /// The counter of a loop around this place. Loops end before the length of
    /// the shortest array.
    fn counter(&mut self) -> Option<LocalId> {
        let loops = self.depth as u64;
        (loops > 0).then(|| LocalId((VALUES as u64 + self.rng.below(loops)) as u16))
    }

    fn index(&mut self, len: u16, depth: u32) -> Expr {
        if self.rng.below(2) == 0
            && let Some(counter) = self.counter()
        {
            return Expr::Local(counter);
        }
        if depth == 0 || self.rng.below(3) == 0 {
            return Expr::Const(self.rng.below(u64::from(len)) as i32, Ty::U16);
        }
        let from = self.rng.pick(&TYPES);
        let value = self.expr(from, depth - 1);
        Expr::Binary(
            BinOp::Rem,
            Ty::U16,
            Box::new(Expr::Cast(Ty::U16, Box::new(value))),
            Box::new(Expr::Const(i32::from(len), Ty::U16)),
        )
    }

    fn leaf(&mut self, ty: Ty) -> Expr {
        match self.rng.below(5) {
            0 | 1 => Expr::Const(self.rng.value(ty), ty),
            2 => Expr::Local(self.local_of(ty)),
            3 => Expr::Global(self.global_of(ty, false)),
            _ => {
                if self.rng.below(2) == 0 {
                    let id = self.global_of(ty, true);
                    let len = self.globals[id.index()].len.unwrap_or(1);
                    Expr::Elem(id, Box::new(self.index(len, 1)))
                } else {
                    let id = type_index(ty);
                    let len = self.tables[id].data.len() as u16;
                    Expr::Table(TableId(id as u16), Box::new(self.index(len, 1)))
                }
            }
        }
    }

    fn condition(&mut self, depth: u32) -> Expr {
        match self.rng.below(6) {
            0 if depth > 0 => Expr::Logic(
                self.rng.pick(&[LogicOp::And, LogicOp::Or]),
                Box::new(self.condition(depth - 1)),
                Box::new(self.condition(depth - 1)),
            ),
            1 if depth > 0 => Expr::Unary(UnOp::IsZero, Box::new(self.condition(depth - 1))),
            2 => {
                let ty = self.rng.pick(&TYPES);
                Expr::Unary(
                    UnOp::IsZero,
                    Box::new(self.expr(ty, depth.saturating_sub(1))),
                )
            }
            _ => {
                let ty = self.rng.pick(&TYPES);
                let op = self.rng.pick(&[
                    CmpOp::Eq,
                    CmpOp::Ne,
                    CmpOp::Lt,
                    CmpOp::Le,
                    CmpOp::Gt,
                    CmpOp::Ge,
                ]);
                let depth = depth.saturating_sub(1);
                Expr::Compare(
                    op,
                    ty,
                    Box::new(self.expr(ty, depth)),
                    Box::new(self.expr(ty, depth)),
                )
            }
        }
    }

    pub fn expr(&mut self, ty: Ty, depth: u32) -> Expr {
        if depth == 0 || self.rng.below(5) == 0 {
            return self.leaf(ty);
        }
        let depth = depth - 1;
        match self.rng.below(10) {
            0 => {
                let op = self.rng.pick(&[UnOp::Neg, UnOp::Not]);
                Expr::Unary(op, Box::new(self.expr(ty, depth)))
            }
            1 => {
                let from = self.rng.pick(&TYPES);
                Expr::Cast(ty, Box::new(self.expr(from, depth)))
            }
            2 if ty == Ty::U8 => self.condition(depth),
            _ => self.binary(ty, depth),
        }
    }

    fn binary(&mut self, ty: Ty, depth: u32) -> Expr {
        let mut ops = vec![
            BinOp::Add,
            BinOp::Sub,
            BinOp::Mul,
            BinOp::Div,
            BinOp::Rem,
            BinOp::And,
            BinOp::Or,
            BinOp::Xor,
            BinOp::Shl,
            BinOp::Shr,
        ];
        if ty == Ty::I32 {
            ops.extend([BinOp::FixMul, BinOp::FixDiv, BinOp::FixMul, BinOp::FixDiv]);
        }
        let op = self.rng.pick(&ops);
        let a = self.expr(ty, depth);
        let b = if matches!(op, BinOp::Shl | BinOp::Shr) {
            self.shift_count(ty, depth)
        } else if self.rng.below(3) == 0 {
            // Constant operands have code of their own.
            Expr::Const(self.constant(ty), ty)
        } else {
            self.expr(ty, depth)
        };
        // Products of widened narrow values have short paths.
        let product = ty == Ty::I32 && matches!(op, BinOp::Mul | BinOp::FixMul);
        let b = if product && self.rng.below(2) == 0 {
            self.widened(op, depth)
        } else {
            b
        };
        let a = if product && self.rng.below(3) == 0 {
            self.widened(op, depth)
        } else {
            a
        };
        let (a, b) = match op {
            BinOp::Shl | BinOp::Shr => (a, b),
            _ if self.rng.below(2) == 0 => (b, a),
            _ => (a, b),
        };
        Expr::Binary(op, ty, Box::new(a), Box::new(b))
    }

    /// A narrow value as `i32`; for `FixMul` shifted up like `as fix`.
    fn widened(&mut self, op: BinOp, depth: u32) -> Expr {
        let from = self.rng.pick(&[Ty::U8, Ty::U16, Ty::I16]);
        let value = if self.rng.below(4) == 0 {
            Expr::Const(self.rng.value(from), Ty::I32)
        } else {
            Expr::Cast(Ty::I32, Box::new(self.expr(from, depth)))
        };
        if op != BinOp::FixMul {
            return value;
        }
        Expr::Binary(
            BinOp::Shl,
            Ty::I32,
            Box::new(value),
            Box::new(Expr::Const(16, Ty::U16)),
        )
    }

    fn constant(&mut self, ty: Ty) -> i32 {
        match self.rng.below(3) {
            0 => ty.wrap(1 << self.rng.below(32)),
            1 => ty.wrap(self.rng.below(16) as i64 * 0x1_0000),
            _ => self.rng.value(ty),
        }
    }

    fn shift_count(&mut self, ty: Ty, depth: u32) -> Expr {
        let width = 8 * ty.bytes() as i32;
        if self.rng.below(2) == 0 {
            return Expr::Const(self.rng.below(width as u64) as i32, Ty::U16);
        }
        let value = self.expr(Ty::U16, depth);
        Expr::Binary(
            BinOp::And,
            Ty::U16,
            Box::new(value),
            Box::new(Expr::Const(width - 1, Ty::U16)),
        )
    }

    /// `x = x op y`, which the code generator treats specially.
    fn update(&mut self, target: Expr, ty: Ty) -> Expr {
        let op = self
            .rng
            .pick(&[BinOp::Add, BinOp::Sub, BinOp::And, BinOp::Or, BinOp::Xor]);
        let other = match self.rng.below(3) {
            0 => Expr::Const(self.constant(ty), ty),
            1 => Expr::Const(self.rng.below(10) as i32, ty),
            _ => self.expr(ty, 3),
        };
        let (a, b) = if self.rng.below(4) == 0 {
            (other, target)
        } else {
            (target, other)
        };
        Expr::Binary(op, ty, Box::new(a), Box::new(b))
    }

    fn element_statement(&mut self, ty: Ty) -> Stmt {
        let id = self.global_of(ty, true);
        let len = self.globals[id.index()].len.unwrap_or(1);
        let index = self.index(len, 3);
        let target = Expr::Elem(id, Box::new(index.clone()));
        let value = match self.rng.below(4) {
            0 => self.expr(ty, 4 + self.deeper),
            1 => {
                // The same element of a parallel array.
                let other = self.global_of(ty, true);
                let same = self.globals[other.index()].len == Some(len);
                let rhs = if same {
                    Expr::Elem(other, Box::new(index.clone()))
                } else {
                    Expr::Const(1, ty)
                };
                Expr::Binary(BinOp::Add, ty, Box::new(target), Box::new(rhs))
            }
            _ => self.update(target, ty),
        };
        Stmt::SetElem(id, index, value)
    }

    fn statement(&mut self, out: &mut Vec<Stmt>, nesting: u32, in_loop: bool) {
        let ty = self.rng.pick(&TYPES);
        match self.rng.below(12) {
            0 | 1 => {
                let local = self.local_of(ty);
                let value = if self.rng.below(2) == 0 {
                    self.update(Expr::Local(local), ty)
                } else {
                    self.expr(ty, 5 + self.deeper)
                };
                out.push(Stmt::SetLocal(local, value));
            }
            2 | 3 => {
                let id = self.global_of(ty, false);
                let value = if self.rng.below(2) == 0 {
                    self.update(Expr::Global(id), ty)
                } else {
                    self.expr(ty, 6 + self.deeper)
                };
                out.push(Stmt::SetGlobal(id, value));
            }
            4 | 5 => out.push(self.element_statement(ty)),
            6 if nesting > 0 => {
                let cond = self.condition(3 + self.deeper);
                let then = self.block(nesting - 1, in_loop);
                let other = if self.rng.below(2) == 0 {
                    self.block(nesting - 1, in_loop)
                } else {
                    Vec::new()
                };
                out.push(Stmt::If(cond, then, other));
            }
            7 if nesting > 0 && self.depth < COUNTERS => self.counted_loop(out, nesting - 1),
            8 if !self.funcs.is_empty() => {
                let callee = self.rng.below(self.funcs.len() as u64) as usize;
                let params = self.funcs[callee].params;
                let args = (0..params)
                    .map(|i| {
                        let ty = self.funcs[callee].locals[usize::from(i)];
                        self.expr(ty, 3)
                    })
                    .collect();
                let dst = self.funcs[callee].ret.map(|ty| self.local_of(ty));
                out.push(Stmt::Call(dst, FuncId(callee as u16), args));
            }
            9 if in_loop => {
                let jump = self.rng.pick(&[0, 1]);
                let jump = if jump == 0 {
                    Stmt::Break
                } else {
                    Stmt::Continue
                };
                out.push(Stmt::If(self.condition(2), vec![jump], Vec::new()));
            }
            _ => {
                let id = self.global_of(ty, false);
                out.push(Stmt::SetGlobal(id, self.expr(ty, 4)));
            }
        }
    }

    /// Tests bits of a word at `counter`.
    fn has_bits(&mut self, counter: LocalId) -> Expr {
        let array = self.global_of(Ty::U16, true);
        let word = Expr::Elem(array, Box::new(Expr::Local(counter)));
        let constant = |value| Box::new(Expr::Const(value, Ty::U16));
        let bits = Expr::Binary(BinOp::And, Ty::U16, Box::new(word), constant(3));
        let op = self.rng.pick(&[CmpOp::Eq, CmpOp::Ne]);
        Expr::Compare(op, Ty::U16, Box::new(bits), constant(0))
    }

    /// What a query asks of an entity: bits of one word or of two.
    fn matches(&mut self, counter: LocalId) -> Expr {
        let first = self.has_bits(counter);
        if self.rng.below(2) == 0 {
            return first;
        }
        let op = self.rng.pick(&[LogicOp::And, LogicOp::Or]);
        Expr::Logic(op, Box::new(first), Box::new(self.has_bits(counter)))
    }

    fn counted_loop(&mut self, out: &mut Vec<Stmt>, nesting: u32) {
        let counter = LocalId((VALUES + self.depth) as u16);
        let limit = 1 + self.rng.below(5) as i32;
        let read = || Box::new(Expr::Local(counter));
        let constant = |v| Box::new(Expr::Const(v, Ty::U16));
        out.push(Stmt::SetLocal(counter, Expr::Const(0, Ty::U16)));
        self.depth += 1;
        let mut body = self.block(nesting, true);
        if self.rng.below(2) == 0 {
            body = vec![Stmt::If(self.matches(counter), body, Vec::new())];
        }
        self.depth -= 1;
        out.push(Stmt::Loop {
            cond: Some(Expr::Compare(CmpOp::Lt, Ty::U16, read(), constant(limit))),
            body,
            step: vec![Stmt::SetLocal(
                counter,
                Expr::Binary(BinOp::Add, Ty::U16, read(), constant(1)),
            )],
        });
    }

    fn block(&mut self, nesting: u32, in_loop: bool) -> Vec<Stmt> {
        let mut out = Vec::new();
        for _ in 0..1 + self.rng.below(4) {
            self.statement(&mut out, nesting, in_loop);
        }
        out
    }

    fn function(&mut self, params: u16, ret: Option<Ty>) -> Func {
        let locals: Vec<Ty> = (0..VALUES + COUNTERS).map(local_type).collect();
        // Parameters are the first locals; every other one gets a value.
        let mut body: Vec<Stmt> = (usize::from(params)..VALUES + COUNTERS)
            .map(|i| {
                let value = self.rng.value(locals[i]);
                Stmt::SetLocal(LocalId(i as u16), Expr::Const(value, locals[i]))
            })
            .collect();
        for _ in 0..2 + self.rng.below(6) {
            self.statement(&mut body, 2, false);
        }
        if let Some(ty) = ret {
            if self.rng.below(3) == 0 {
                let early = Stmt::Return(Some(self.expr(ty, 3)));
                body.push(Stmt::If(self.condition(2), vec![early], Vec::new()));
            }
            body.push(Stmt::Return(Some(self.expr(ty, 5))));
        }
        Func {
            name: format!("f{}", self.funcs.len()),
            params,
            locals,
            ret,
            body,
        }
    }
}

fn globals(rng: &mut Rng) -> Vec<Global> {
    let mut out = Vec::new();
    for ty in TYPES {
        for i in 0..5 {
            let len = (i >= 2).then(|| LENGTHS[i - 2]);
            let count = u64::from(len.unwrap_or(1));
            let init = (0..rng.below(count + 1)).map(|_| rng.value(ty)).collect();
            out.push(Global {
                name: format!("g{}", out.len()),
                ty,
                len,
                init,
            });
        }
    }
    out
}

pub fn program(seed: u64) -> Program {
    let rng = &mut Rng::new(seed);
    let globals = globals(rng);
    let tables = TYPES
        .iter()
        .map(|&ty| Table {
            name: format!("{ty:?}"),
            ty,
            data: (0..11).map(|_| rng.value(ty)).collect(),
        })
        .collect();
    let mut generator = Gen {
        rng,
        globals,
        tables,
        funcs: Vec::new(),
        depth: 0,
        deeper: if seed.is_multiple_of(7) { 4 } else { 0 },
    };
    for _ in 0..generator.rng.below(4) {
        let params = generator.rng.below(VALUES as u64 + 1) as u16;
        let ret = (generator.rng.below(4) != 0).then(|| generator.rng.pick(&TYPES));
        let func = generator.function(params, ret);
        generator.funcs.push(func);
    }
    let entry = generator.function(0, None);
    generator.funcs.push(entry);
    Program {
        target: Target::MegaDrive,
        title: format!("seed {seed}"),
        files: Vec::new(),
        entry: FuncId(generator.funcs.len() as u16 - 1),
        at_blank: None,
        globals: generator.globals,
        tables: generator.tables,
        funcs: generator.funcs,
        assets: Assets::default(),
    }
}
