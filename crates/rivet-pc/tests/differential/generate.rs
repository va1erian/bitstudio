//! Random, well-typed MIR programs that cannot fail or run away.

use rivet_mir::{
    BinOp, CmpOp, Expr, Func, FuncId, GlobalId, LocalId, LogicOp, Program, Stmt, TableId, Ty, UnOp,
};

use crate::common::{self, Rng, bin, c, cast, cmp, local, set};

pub const TYPES: [Ty; 4] = [Ty::U8, Ty::U16, Ty::I16, Ty::I32];
/// Elements of every array and table.
const LEN: i32 = 7;
/// Locals of each type available to statements.
const PER_TYPE: u16 = 3;
/// Loop counters, one per nesting level.
const DEPTH: u16 = 3;

fn type_index(ty: Ty) -> u16 {
    TYPES.iter().position(|&t| t == ty).expect("a known type") as u16
}

fn extremes(ty: Ty) -> [i32; 2] {
    match ty {
        Ty::U8 => [0, 255],
        Ty::U16 => [0, 65535],
        Ty::I16 => [-32768, 32767],
        Ty::I32 => [i32::MIN, i32::MAX],
    }
}

pub struct Gen {
    rng: Rng,
    /// The locals of the function being generated that may be read.
    locals: Vec<(u16, Ty)>,
    /// Functions already generated, callable from the current one.
    callees: Vec<(FuncId, Vec<Ty>, Ty)>,
}

impl Gen {
    fn constant(&mut self, ty: Ty) -> i32 {
        let [min, max] = extremes(ty);
        let random = self.rng.next_u64() as i32;
        let edge = [min, max, 0, 1, -1, 2, min.wrapping_add(1), 16, 31];
        let value = if self.rng.below(2) == 0 {
            self.rng.pick(&edge)
        } else {
            random >> self.rng.below(31)
        };
        ty.wrap(i64::from(value))
    }

    fn any_type(&mut self) -> Ty {
        self.rng.pick(&TYPES)
    }

    /// A `U16` below `limit`.
    fn index(&mut self, limit: i32, depth: u32) -> Expr {
        let value = self.expr(Ty::U16, depth);
        bin(BinOp::Rem, Ty::U16, value, c(limit, Ty::U16))
    }

    /// A `U8` holding 0 or 1.
    pub fn condition(&mut self, depth: u32) -> Expr {
        if depth == 0 {
            return c(self.rng.below(2) as i32, Ty::U8);
        }
        let depth = depth - 1;
        match self.rng.below(8) {
            0 => {
                let op = self.rng.pick(&[LogicOp::And, LogicOp::Or]);
                let a = self.condition(depth);
                let b = self.condition(depth);
                Expr::Logic(op, Box::new(a), Box::new(b))
            }
            1 => Expr::Unary(UnOp::IsZero, Box::new(self.condition(depth))),
            2 => {
                let ty = self.any_type();
                Expr::Unary(UnOp::IsZero, Box::new(self.expr(ty, depth)))
            }
            // Guards an access that is only in range when the guard holds.
            3 => {
                let ty = self.any_type();
                let i = self.expr(Ty::U16, depth);
                let guard = cmp(CmpOp::Lt, Ty::U16, i.clone(), c(LEN, Ty::U16));
                let element = Expr::Table(TableId(type_index(ty)), Box::new(i));
                let use_it = cmp(CmpOp::Gt, ty, element, c(0, ty));
                Expr::Logic(LogicOp::And, Box::new(guard), Box::new(use_it))
            }
            _ => {
                use CmpOp::{Eq, Ge, Gt, Le, Lt, Ne};
                let op = self.rng.pick(&[Eq, Ne, Lt, Le, Gt, Ge]);
                let ty = self.any_type();
                let a = self.expr(ty, depth);
                let b = self.expr(ty, depth);
                cmp(op, ty, a, b)
            }
        }
    }

    fn leaf(&mut self, ty: Ty) -> Expr {
        let of_type: Vec<u16> = self
            .locals
            .iter()
            .filter(|l| l.1 == ty)
            .map(|l| l.0)
            .collect();
        match self.rng.below(4) {
            0 if !of_type.is_empty() => local(self.rng.pick(&of_type)),
            1 => Expr::Global(GlobalId(type_index(ty))),
            2 => {
                let element = c(self.rng.below(LEN as usize) as i32, Ty::U16);
                Expr::Elem(GlobalId(4 + type_index(ty)), Box::new(element))
            }
            _ => c(self.constant(ty), ty),
        }
    }

    pub fn expr(&mut self, ty: Ty, depth: u32) -> Expr {
        if depth == 0 || self.rng.below(4) == 0 {
            return self.leaf(ty);
        }
        let depth = depth - 1;
        match self.rng.below(10) {
            0 => {
                let op = self.rng.pick(&[UnOp::Neg, UnOp::Not]);
                Expr::Unary(op, Box::new(self.expr(ty, depth)))
            }
            1 => {
                let from = self.any_type();
                cast(ty, self.expr(from, depth))
            }
            2 => {
                let index = Box::new(self.index(LEN, depth));
                if self.rng.below(2) == 0 {
                    Expr::Elem(GlobalId(4 + type_index(ty)), index)
                } else {
                    Expr::Table(TableId(type_index(ty)), index)
                }
            }
            3 if ty == Ty::U8 => self.condition(depth + 1),
            4 => {
                let op = self.rng.pick(&[BinOp::Shl, BinOp::Shr]);
                let a = self.expr(ty, depth);
                let count = if self.rng.below(2) == 0 {
                    c(self.rng.below(ty.bytes() as usize * 8) as i32, Ty::U16)
                } else {
                    self.index(ty.bytes() as i32 * 8, depth)
                };
                bin(op, ty, a, count)
            }
            _ => {
                use BinOp::{Add, And, Div, FixDiv, FixMul, Mul, Or, Rem, Sub, Xor};
                let mut ops = vec![Add, Sub, Mul, Div, Rem, And, Or, Xor];
                if ty == Ty::I32 {
                    ops.extend([FixMul, FixDiv]);
                }
                let op = self.rng.pick(&ops);
                let a = self.expr(ty, depth);
                let b = self.expr(ty, depth);
                bin(op, ty, a, b)
            }
        }
    }

    /// The number of the first ordinary local of a function with `params`
    /// parameters is `params`; loop counters follow the others.
    fn counter(params: u16, level: u16) -> u16 {
        params + 4 * PER_TYPE + level
    }

    fn assignment(&mut self, depth: u32) -> Stmt {
        // Only ordinary locals are written: not parameters or counters.
        let writable: Vec<(u16, Ty)> = self.locals.clone();
        match self.rng.below(3) {
            0 => {
                let (id, ty) = self.rng.pick(&writable);
                set(id, self.expr(ty, depth))
            }
            1 => {
                let ty = self.any_type();
                Stmt::SetGlobal(GlobalId(type_index(ty)), self.expr(ty, depth))
            }
            _ => {
                let ty = self.any_type();
                let index = self.index(LEN, 2);
                let value = self.expr(ty, depth);
                Stmt::SetElem(GlobalId(4 + type_index(ty)), index, value)
            }
        }
    }

    fn statements(&mut self, params: u16, level: u16, in_loop: bool, ret: Ty) -> Vec<Stmt> {
        let count = 1 + self.rng.below(5);
        let mut body = Vec::new();
        for _ in 0..count {
            match self.rng.below(12) {
                0 | 1 => {
                    let cond = self.condition(3);
                    let then = self.statements(params, level, in_loop, ret);
                    let other = if self.rng.below(2) == 0 {
                        Vec::new()
                    } else {
                        self.statements(params, level, in_loop, ret)
                    };
                    body.push(Stmt::If(cond, then, other));
                }
                2 if level < DEPTH => {
                    let i = Self::counter(params, level);
                    let inner = self.statements(params, level + 1, true, ret);
                    let limit = self.rng.below(5) as i32;
                    let mut loop_ = common::count(i, limit, inner);
                    if let Stmt::Loop { cond, .. } = &mut loop_[1]
                        && self.rng.below(3) == 0
                    {
                        let extra = self.condition(2);
                        let base = cond.take().expect("counted loops test");
                        *cond = Some(Expr::Logic(LogicOp::And, Box::new(base), Box::new(extra)));
                    }
                    body.extend(loop_);
                }
                3 if in_loop => {
                    let jump = self.rng.pick(&[0, 1]);
                    let jump = [Stmt::Break, Stmt::Continue][jump].clone();
                    body.push(Stmt::If(self.condition(3), vec![jump], Vec::new()));
                }
                4 if !self.callees.is_empty() => {
                    let pick = self.rng.below(self.callees.len());
                    let (id, param_types, result) = self.callees[pick].clone();
                    let args = param_types.iter().map(|&t| self.expr(t, 3)).collect();
                    let targets: Vec<u16> = self
                        .locals
                        .iter()
                        .filter(|l| l.1 == result)
                        .map(|l| l.0)
                        .collect();
                    let dst = LocalId(self.rng.pick(&targets));
                    body.push(Stmt::Call(Some(dst), id, args));
                }
                5 if self.rng.below(4) == 0 => {
                    let value = self.expr(ret, 3);
                    body.push(Stmt::If(
                        self.condition(3),
                        vec![Stmt::Return(Some(value))],
                        Vec::new(),
                    ));
                }
                _ => body.push(self.assignment(4)),
            }
        }
        body
    }

    /// A function whose locals are all initialised before anything reads them.
    fn function(&mut self, name: String, param_types: &[Ty], ret: Ty) -> (Func, Vec<(u16, Ty)>) {
        let params = param_types.len() as u16;
        let mut locals = param_types.to_vec();
        for ty in TYPES {
            locals.extend([ty; PER_TYPE as usize]);
        }
        locals.extend([Ty::U16; DEPTH as usize]);
        self.locals = (0..).zip(param_types.iter().copied()).collect();
        let mut body = Vec::new();
        let mut ordinary = Vec::new();
        for id in params..params + 4 * PER_TYPE {
            let ty = locals[usize::from(id)];
            body.push(set(id, c(self.constant(ty), ty)));
            ordinary.push((id, ty));
        }
        self.locals.extend(ordinary.iter().copied());
        body.extend(self.statements(params, 0, false, ret));
        body.push(Stmt::Return(Some(self.expr(ret, 3))));
        (
            common::func(&name, params, &locals, Some(ret), body),
            ordinary,
        )
    }
}

/// A program that runs some random functions, then logs every global, array
/// element and `main` local, and ends the frame.
pub fn program(seed: u64) -> Program {
    let mut g = Gen {
        rng: Rng::new(seed),
        locals: Vec::new(),
        callees: Vec::new(),
    };
    let mut globals = Vec::new();
    for ty in TYPES {
        globals.push(common::scalar("s", ty, g.constant(ty)));
    }
    for ty in TYPES {
        let init: Vec<i32> = (0..g.rng.below(LEN as usize + 1))
            .map(|_| g.constant(ty))
            .collect();
        globals.push(common::array("a", ty, LEN as u16, &init));
    }
    let tables = TYPES
        .iter()
        .map(|&ty| {
            let data: Vec<i32> = (0..LEN).map(|_| g.constant(ty)).collect();
            common::table("t", ty, &data)
        })
        .collect();

    let mut funcs = Vec::new();
    for n in 0..3 {
        let param_types: Vec<Ty> = (0..g.rng.below(4)).map(|_| g.any_type()).collect();
        let ret = g.any_type();
        let (func, _) = g.function(format!("f{n}"), &param_types, ret);
        funcs.push(func);
        // Function 0 is `main`, so callees are numbered from 1.
        g.callees.push((FuncId(n + 1), param_types, ret));
    }
    let (mut main, ordinary) = g.function("main".into(), &[], Ty::I32);
    // `main` must not return: drop its returns and log instead.
    remove_returns(&mut main.body);
    main.ret = None;
    for i in 0..4 {
        main.body
            .push(common::log(cast(Ty::I32, Expr::Global(GlobalId(i)))));
        for e in 0..LEN {
            let element = Expr::Elem(GlobalId(4 + i), Box::new(c(e, Ty::U16)));
            main.body.push(common::log(cast(Ty::I32, element)));
        }
    }
    for (id, _) in ordinary {
        main.body.push(common::log(cast(Ty::I32, local(id))));
    }
    main.body.push(common::forever(vec![common::end_frame()]));
    funcs.insert(0, main);

    let mut program = common::program(funcs);
    program.globals = globals;
    program.tables = tables;
    program
}

fn remove_returns(body: &mut Vec<Stmt>) {
    body.retain(|s| !matches!(s, Stmt::Return(_)));
    for stmt in body {
        match stmt {
            Stmt::If(_, then, other) => {
                remove_returns(then);
                remove_returns(other);
            }
            Stmt::Loop { body, step, .. } => {
                remove_returns(body);
                remove_returns(step);
            }
            _ => {}
        }
    }
}
