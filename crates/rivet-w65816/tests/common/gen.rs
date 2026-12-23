//! Random programs that keep the rules of the MIR.

use rivet_mir::{
    BinOp, CmpOp, Expr, Func, FuncId, GlobalId, LocalId, LogicOp, Program, Stmt, Table, TableId,
    Ty, UnOp,
};

use super::program::{array, bin, c, cast, cmp, entry, func, local, program, scalar};

const TYPES: [Ty; 4] = [Ty::U8, Ty::U16, Ty::I16, Ty::I32];
/// Arrays and tables have this many elements, so `x & 7` is an index.
const LEN: u16 = 8;
/// Per function: locals `0..2` of each type, then three loop counters.
const PER_TYPE: u16 = 2;
const COUNTERS: u16 = 3;

/// A small deterministic generator (xorshift64*).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn below(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        ((self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32) % n
    }

    /// A value of `ty`, mostly near the edges.
    pub fn value(&mut self, ty: Ty) -> i32 {
        let random = i64::from(self.below(u32::MAX));
        let edges: [i64; 16] = [
            0,
            1,
            2,
            -1,
            -2,
            3,
            0x7F,
            0x80,
            0xFF,
            0x100,
            0x7FFF,
            0x8000,
            0xFFFF,
            0x1_0000,
            i64::from(i32::MAX),
            i64::from(i32::MIN),
        ];
        ty.wrap(match self.below(4) {
            0 => random,
            1 => i64::from(self.below(20)),
            2 => 1 << self.below(32),
            _ => edges[self.below(16) as usize],
        })
    }

    fn ty(&mut self) -> Ty {
        TYPES[self.below(4) as usize]
    }
}

fn slot(ty: Ty) -> u16 {
    TYPES.iter().position(|&t| t == ty).unwrap() as u16
}

/// Globals are, for each type, a scalar then an array.
fn scalar_of(ty: Ty) -> u16 {
    slot(ty) * 2
}

fn array_of(ty: Ty) -> u16 {
    slot(ty) * 2 + 1
}

struct Gen<'a> {
    rng: &'a mut Rng,
    /// Parameter types and results of the functions that may be called.
    callees: Vec<(Vec<Ty>, Option<Ty>)>,
    ret: Option<Ty>,
    /// The first local after the parameters.
    first: u16,
    loops: u16,
    budget: u32,
}

impl Gen<'_> {
    fn local_of(&mut self, ty: Ty) -> u16 {
        self.first + slot(ty) * PER_TYPE + self.rng.below(u32::from(PER_TYPE)) as u16
    }

    fn index(&mut self, depth: u32) -> Expr {
        if self.rng.below(2) == 0 {
            return c(self.rng.below(u32::from(LEN)) as i32, Ty::U16);
        }
        let inner = match self.rng.below(3) {
            0 => local(self.local_of(Ty::U16)),
            1 => cast(Ty::U16, local(self.local_of(Ty::U8))),
            _ => self.expr(Ty::U16, depth.saturating_sub(1)),
        };
        bin(BinOp::And, Ty::U16, inner, c(i32::from(LEN) - 1, Ty::U16))
    }

    fn leaf(&mut self, ty: Ty) -> Expr {
        match self.rng.below(6) {
            0 => c(self.rng.value(ty), ty),
            1 => Expr::Global(GlobalId(scalar_of(ty))),
            2 => Expr::Elem(GlobalId(array_of(ty)), Box::new(self.index(0))),
            3 => Expr::Table(TableId(slot(ty)), Box::new(self.index(0))),
            _ => local(self.local_of(ty)),
        }
    }

    pub fn boolean(&mut self, depth: u32) -> Expr {
        if depth == 0 {
            let ty = self.rng.ty();
            return Expr::Unary(UnOp::IsZero, Box::new(self.leaf(ty)));
        }
        match self.rng.below(8) {
            0 => c(self.rng.below(2) as i32, Ty::U8),
            1 => {
                let ty = self.rng.ty();
                Expr::Unary(UnOp::IsZero, Box::new(self.expr(ty, depth - 1)))
            }
            2 | 3 => {
                let op = [LogicOp::And, LogicOp::Or][self.rng.below(2) as usize];
                let a = self.boolean(depth - 1);
                let b = self.boolean(depth - 1);
                Expr::Logic(op, Box::new(a), Box::new(b))
            }
            _ => {
                use CmpOp::*;
                let op = [Eq, Ne, Lt, Le, Gt, Ge][self.rng.below(6) as usize];
                let ty = self.rng.ty();
                let a = self.expr(ty, depth - 1);
                let b = self.expr(ty, depth - 1);
                cmp(op, ty, a, b)
            }
        }
    }

    pub fn expr(&mut self, ty: Ty, depth: u32) -> Expr {
        if depth == 0 || self.rng.below(4) == 0 {
            return self.leaf(ty);
        }
        let d = depth - 1;
        match self.rng.below(10) {
            0 => {
                let op = [UnOp::Neg, UnOp::Not][self.rng.below(2) as usize];
                Expr::Unary(op, Box::new(self.expr(ty, d)))
            }
            1 => {
                let from = self.rng.ty();
                cast(ty, self.expr(from, d))
            }
            2 if ty == Ty::U8 => self.boolean(depth),
            _ => {
                use BinOp::*;
                let ops: &[BinOp] = if ty == Ty::I32 {
                    &[
                        Add, Sub, And, Or, Xor, Mul, Div, Rem, Shl, Shr, FixMul, FixDiv,
                    ]
                } else {
                    &[Add, Sub, And, Or, Xor, Mul, Div, Rem, Shl, Shr]
                };
                let op = ops[self.rng.below(ops.len() as u32) as usize];
                let a = self.expr(ty, d);
                let b = if matches!(op, Shl | Shr) {
                    let width = ty.bytes() * 8;
                    if self.rng.below(2) == 0 {
                        c(self.rng.below(width) as i32, Ty::U16)
                    } else {
                        let count = self.expr(Ty::U16, d);
                        bin(And, Ty::U16, count, c(width as i32 - 1, Ty::U16))
                    }
                } else {
                    self.expr(ty, d)
                };
                bin(op, ty, a, b)
            }
        }
    }

    fn block(&mut self, nesting: u32) -> Vec<Stmt> {
        let count = 1 + self.rng.below(4);
        (0..count).map(|_| self.stmt(nesting)).collect()
    }

    fn stmt(&mut self, nesting: u32) -> Stmt {
        let ty = self.rng.ty();
        let depth = 1 + self.rng.below(3);
        self.budget = self.budget.saturating_sub(1);
        let kinds = if nesting == 0 || self.budget == 0 {
            4
        } else {
            9
        };
        match self.rng.below(kinds) {
            0 => {
                let at = LocalId(self.local_of(ty));
                Stmt::SetLocal(at, self.expr(ty, depth))
            }
            1 => Stmt::SetGlobal(GlobalId(scalar_of(ty)), self.expr(ty, depth)),
            2 => {
                let id = array_of(ty);
                let index = self.index(2);
                // Half the time update the element in place.
                let value = if self.rng.below(2) == 0 {
                    let old = Expr::Elem(GlobalId(id), Box::new(index.clone()));
                    let other = self.expr(ty, depth - 1);
                    let op = [BinOp::Add, BinOp::Sub, BinOp::Xor][self.rng.below(3) as usize];
                    bin(op, ty, old, other)
                } else {
                    self.expr(ty, depth)
                };
                Stmt::SetElem(GlobalId(id), index, value)
            }
            3 => {
                // `x = x op y`, the common shape.
                let at = LocalId(self.local_of(ty));
                let op = [BinOp::Add, BinOp::Sub][self.rng.below(2) as usize];
                let by = if self.rng.below(2) == 0 {
                    c(1, ty)
                } else {
                    self.leaf(ty)
                };
                Stmt::SetLocal(at, bin(op, ty, local(at.0), by))
            }
            4 | 5 => {
                let cond = self.boolean(depth);
                let then = self.block(nesting - 1);
                let other = if self.rng.below(2) == 0 {
                    self.block(nesting - 1)
                } else {
                    vec![]
                };
                Stmt::If(cond, then, other)
            }
            6 if self.loops < COUNTERS => self.counted_loop(nesting),
            7 if self.loops > 0 => {
                let cond = self.boolean(2);
                let jump = [Stmt::Break, Stmt::Continue][self.rng.below(2) as usize].clone();
                Stmt::If(cond, vec![jump], vec![])
            }
            8 if self.rng.below(3) == 0 => {
                let value = self.ret.map(|ret| self.expr(ret, depth));
                Stmt::If(self.boolean(2), vec![Stmt::Return(value)], vec![])
            }
            _ if !self.callees.is_empty() => self.call(depth),
            _ => Stmt::SetGlobal(GlobalId(scalar_of(ty)), self.expr(ty, depth)),
        }
    }

    fn counted_loop(&mut self, nesting: u32) -> Stmt {
        let i = self.first + 4 * PER_TYPE + self.loops;
        let count = 1 + self.rng.below(4) as i32;
        self.loops += 1;
        let body = self.block(nesting - 1);
        self.loops -= 1;
        // The counter is reset before the loop by wrapping it in an `if`.
        let looping = Stmt::Loop {
            cond: Some(cmp(CmpOp::Lt, Ty::U8, local(i), c(count, Ty::U8))),
            body,
            step: vec![Stmt::SetLocal(
                LocalId(i),
                bin(BinOp::Add, Ty::U8, local(i), c(1, Ty::U8)),
            )],
        };
        Stmt::If(
            c(1, Ty::U8),
            vec![Stmt::SetLocal(LocalId(i), c(0, Ty::U8)), looping],
            vec![],
        )
    }

    fn call(&mut self, depth: u32) -> Stmt {
        let id = self.rng.below(self.callees.len() as u32) as usize;
        let (params, ret) = self.callees[id].clone();
        let args = params.iter().map(|&ty| self.expr(ty, depth - 1)).collect();
        let result = ret.map(|ty| LocalId(self.local_of(ty)));
        Stmt::Call(result, FuncId(id as u16), args)
    }

    fn function(&mut self, name: &str, params: &[Ty]) -> Func {
        let mut locals = params.to_vec();
        for ty in TYPES {
            locals.extend([ty; PER_TYPE as usize]);
        }
        locals.extend([Ty::U8; COUNTERS as usize]);
        let mut body = Vec::new();
        // Every local is written before anything can read it.
        for i in self.first..locals.len() as u16 {
            let ty = locals[usize::from(i)];
            let from = (0..self.first).find(|&p| locals[usize::from(p)] == ty);
            let value = match from {
                Some(p) if self.rng.below(2) == 0 => local(p),
                _ => c(self.rng.value(ty), ty),
            };
            body.push(Stmt::SetLocal(LocalId(i), value));
        }
        body.extend(self.block(3));
        body.extend(self.block(3));
        if let Some(ret) = self.ret {
            let value = self.expr(ret, 3);
            body.push(Stmt::Return(Some(value)));
        }
        func(name, params.len() as u16, locals, self.ret, body)
    }
}

/// A program whose function `test` (its result type is returned too) is called
/// by the entry, which stores what it returns in the last global.
pub fn random(seed: u64) -> (Program, FuncId, Ty) {
    let mut rng = Rng::new(seed);
    let mut globals = Vec::new();
    let mut tables = Vec::new();
    for ty in TYPES {
        let name = format!("{ty:?}");
        globals.push(scalar(&format!("g{name}"), ty, rng.value(ty)));
        let init = (0..LEN).map(|_| rng.value(ty)).collect();
        globals.push(array(&format!("a{name}"), ty, LEN, init));
        let data = (0..LEN).map(|_| rng.value(ty)).collect();
        tables.push(Table { name, ty, data });
    }
    let helpers = rng.below(3);
    let mut funcs: Vec<Func> = Vec::new();
    let mut callees = Vec::new();
    for i in 0..=helpers {
        let params: Vec<Ty> = (0..rng.below(4)).map(|_| rng.ty()).collect();
        let ret = rng.ty();
        let mut generator = Gen {
            rng: &mut rng,
            callees: callees.clone(),
            ret: Some(ret),
            first: params.len() as u16,
            loops: 0,
            budget: 25,
        };
        // The last one is the function under test.
        let (name, params) = if i == helpers {
            generator.first = 0;
            ("test".into(), vec![])
        } else {
            (format!("helper{i}"), params)
        };
        funcs.push(generator.function(&name, &params));
        callees.push((params, Some(ret)));
    }
    let test = FuncId(funcs.len() as u16 - 1);
    let ret = funcs[test.index()].ret.unwrap();
    let result = GlobalId(globals.len() as u16);
    globals.push(scalar("result", ret, 0));
    funcs.push(entry(
        vec![ret],
        vec![
            Stmt::Call(Some(LocalId(0)), test, vec![]),
            Stmt::SetGlobal(result, local(0)),
        ],
    ));
    (program(globals, tables, funcs), test, ret)
}
