//! Expressions and conditions.

use rivet_mir::{BinOp, CmpOp, Expr, LocalId, LogicOp, Ty, UnOp};

use super::{BuildError, Compiler};
use crate::op::{Label, Op, RegionId, Slot};

/// An unpatched jump target.
const LATER: Label = Label(0);

fn missing(what: &str) -> BuildError {
    BuildError(format!("the program refers to a {what} it does not define"))
}

impl Compiler<'_> {
    pub(super) fn local(&self, id: LocalId) -> Result<Slot, BuildError> {
        if id.index() >= self.func.locals.len() {
            return Err(missing("local"));
        }
        Ok(Slot(self.funcs[self.current].locals + u32::from(id.0)))
    }

    pub(super) fn global(&self, index: usize) -> Result<Slot, BuildError> {
        match (self.globals.get(index), self.global_regions.get(index)) {
            (Some(&base), Some(None)) => Ok(Slot(base)),
            _ => Err(missing("scalar global")),
        }
    }

    pub(super) fn array(&self, index: usize) -> Result<RegionId, BuildError> {
        self.global_regions
            .get(index)
            .copied()
            .flatten()
            .ok_or_else(|| missing("global array"))
    }

    fn type_of(&self, expr: &Expr) -> Result<Ty, BuildError> {
        Ok(match expr {
            Expr::Const(_, ty) | Expr::Binary(_, ty, _, _) | Expr::Cast(ty, _) => *ty,
            Expr::Local(id) => *self
                .func
                .locals
                .get(id.index())
                .ok_or_else(|| missing("local"))?,
            Expr::Global(id) | Expr::Elem(id, _) => {
                let global = self.program.globals.get(id.index());
                global.ok_or_else(|| missing("global"))?.ty
            }
            Expr::Table(id, _) => {
                let table = self.program.tables.get(id.index());
                table.ok_or_else(|| missing("table"))?.ty
            }
            Expr::Unary(UnOp::IsZero, _) | Expr::Compare(..) | Expr::Logic(..) => Ty::U8,
            Expr::Unary(_, operand) => self.type_of(operand)?,
        })
    }

    /// The slot holding the value of `expr`: a variable's own, or a temporary.
    pub(super) fn value(&mut self, expr: &Expr) -> Result<Slot, BuildError> {
        match expr {
            Expr::Local(id) => self.local(*id),
            Expr::Global(id) => self.global(id.index()),
            _ => {
                let temp = self.temp()?;
                self.value_into(expr, temp)?;
                Ok(temp)
            }
        }
    }

    /// Computes `expr` into `dst`. Only the last instruction writes `dst`, so
    /// the expression may read the variable it is assigned to.
    pub(super) fn value_into(&mut self, expr: &Expr, dst: Slot) -> Result<(), BuildError> {
        match expr {
            Expr::Const(imm, _) => {
                self.emit(Op::Const { dst, imm: *imm });
            }
            Expr::Local(_) | Expr::Global(_) => {
                let src = self.value(expr)?;
                if src != dst {
                    self.emit(Op::Move { dst, src });
                }
            }
            Expr::Elem(id, index) => {
                let region = self.array(id.index())?;
                self.load(region, index, dst)?;
            }
            Expr::Table(id, index) => {
                let region = self.table_regions.get(id.index()).copied();
                self.load(region.ok_or_else(|| missing("table"))?, index, dst)?;
            }
            Expr::Unary(op, operand) => self.unary(*op, operand, dst)?,
            Expr::Binary(op, ty, a, b) => self.binary(*op, *ty, a, b, dst)?,
            Expr::Compare(cmp, _, a, b) => {
                let a = self.value(a)?;
                let b = self.value(b)?;
                self.emit(Op::Set {
                    cmp: *cmp,
                    dst,
                    a,
                    b,
                });
            }
            Expr::Logic(..) => {
                let result = self.temp()?;
                self.emit(Op::Const {
                    dst: result,
                    imm: 0,
                });
                let skip = self.branch(expr, false)?;
                self.emit(Op::Const {
                    dst: result,
                    imm: 1,
                });
                let end = self.here();
                self.patch(&skip, end);
                self.emit(Op::Move { dst, src: result });
            }
            Expr::Cast(to, operand) => {
                let from = self.type_of(operand)?;
                let src = self.value(operand)?;
                if keeps_every_value(from, *to) {
                    self.emit(Op::Move { dst, src });
                } else {
                    self.emit(Op::Wrap { ty: *to, dst, src });
                }
            }
        }
        Ok(())
    }

    fn load(&mut self, region: RegionId, index: &Expr, dst: Slot) -> Result<(), BuildError> {
        let index = self.value(index)?;
        self.emit(Op::Load { dst, region, index });
        Ok(())
    }

    fn unary(&mut self, op: UnOp, operand: &Expr, dst: Slot) -> Result<(), BuildError> {
        let ty = self.type_of(operand)?;
        let src = self.value(operand)?;
        self.emit(match op {
            UnOp::Neg => Op::Neg { ty, dst, src },
            UnOp::Not => Op::Not { ty, dst, src },
            UnOp::IsZero => Op::IsZero { dst, src },
        });
        Ok(())
    }

    fn binary(
        &mut self,
        op: BinOp,
        ty: Ty,
        a: &Expr,
        b: &Expr,
        dst: Slot,
    ) -> Result<(), BuildError> {
        let commutes = matches!(
            op,
            BinOp::Add | BinOp::Mul | BinOp::And | BinOp::Or | BinOp::Xor
        );
        let (a, b) = match (a, b) {
            (Expr::Const(..), other) if commutes => (other, a),
            _ => (a, b),
        };
        let a = self.value(a)?;
        if let Expr::Const(imm, _) = b
            && let Some(op) = immediate(op, ty, dst, a, *imm)
        {
            self.emit(op);
            return Ok(());
        }
        let b = self.value(b)?;
        self.emit(match op {
            BinOp::Add => Op::Add { ty, dst, a, b },
            BinOp::Sub => Op::Sub { ty, dst, a, b },
            BinOp::Mul => Op::Mul { ty, dst, a, b },
            BinOp::Div => Op::Div { ty, dst, a, b },
            BinOp::Rem => Op::Rem { dst, a, b },
            BinOp::And => Op::And { dst, a, b },
            BinOp::Or => Op::Or { dst, a, b },
            BinOp::Xor => Op::Xor { dst, a, b },
            BinOp::Shl => Op::Shl { ty, dst, a, b },
            BinOp::Shr => Op::Shr { dst, a, b },
            BinOp::FixMul => Op::FixMul { dst, a, b },
            BinOp::FixDiv => Op::FixDiv { dst, a, b },
        });
        Ok(())
    }

    /// Emits a jump taken when `cond` is `when`, and returns the instructions
    /// whose target is still to be set.
    pub(super) fn branch(&mut self, cond: &Expr, when: bool) -> Result<Vec<usize>, BuildError> {
        Ok(match cond {
            Expr::Const(value, _) => {
                if (*value != 0) == when {
                    vec![self.emit(Op::Jump { to: LATER })]
                } else {
                    Vec::new()
                }
            }
            Expr::Unary(UnOp::IsZero, operand) => self.branch(operand, !when)?,
            Expr::Logic(op, a, b) => {
                // `a && b` jumps on false, and `a || b` on true, as soon as
                // either side does; otherwise both sides must agree.
                let either = (*op == LogicOp::And) != when;
                if either {
                    let mut jumps = self.branch(a, when)?;
                    jumps.extend(self.branch(b, when)?);
                    jumps
                } else {
                    let skip = self.branch(a, !when)?;
                    let jumps = self.branch(b, when)?;
                    let end = self.here();
                    self.patch(&skip, end);
                    jumps
                }
            }
            Expr::Compare(cmp, _, a, b) => {
                let cmp = if when { *cmp } else { negate(*cmp) };
                vec![self.compare_jump(cmp, a, b)?]
            }
            _ => {
                let a = self.value(cond)?;
                let jump = if when {
                    Op::JNeImm {
                        a,
                        imm: 0,
                        to: LATER,
                    }
                } else {
                    Op::JEqImm {
                        a,
                        imm: 0,
                        to: LATER,
                    }
                };
                vec![self.emit(jump)]
            }
        })
    }

    fn compare_jump(&mut self, cmp: CmpOp, a: &Expr, b: &Expr) -> Result<usize, BuildError> {
        let to = LATER;
        let left = self.value(a)?;
        if let Expr::Const(imm, _) = b {
            let (a, imm) = (left, *imm);
            return Ok(self.emit(match cmp {
                CmpOp::Eq => Op::JEqImm { a, imm, to },
                CmpOp::Ne => Op::JNeImm { a, imm, to },
                CmpOp::Lt => Op::JLtImm { a, imm, to },
                CmpOp::Le => Op::JLeImm { a, imm, to },
                CmpOp::Gt => Op::JGtImm { a, imm, to },
                CmpOp::Ge => Op::JGeImm { a, imm, to },
            }));
        }
        let (a, b) = (left, self.value(b)?);
        Ok(self.emit(match cmp {
            CmpOp::Eq => Op::JEq { a, b, to },
            CmpOp::Ne => Op::JNe { a, b, to },
            CmpOp::Lt => Op::JLt { a, b, to },
            CmpOp::Le => Op::JLe { a, b, to },
            CmpOp::Gt => Op::JLt { a: b, b: a, to },
            CmpOp::Ge => Op::JLe { a: b, b: a, to },
        }))
    }
}

/// The instruction for `op` with a constant right operand, if there is one.
fn immediate(op: BinOp, ty: Ty, dst: Slot, a: Slot, imm: i32) -> Option<Op> {
    Some(match op {
        BinOp::Add => Op::AddImm { ty, dst, a, imm },
        // Wrapping makes subtracting the same as adding the negation.
        BinOp::Sub => Op::AddImm {
            ty,
            dst,
            a,
            imm: imm.wrapping_neg(),
        },
        BinOp::Mul => Op::MulImm { ty, dst, a, imm },
        BinOp::Div => Op::DivImm { ty, dst, a, imm },
        BinOp::Rem => Op::RemImm { dst, a, imm },
        BinOp::And => Op::AndImm { dst, a, imm },
        BinOp::Or => Op::OrImm { dst, a, imm },
        BinOp::Xor => Op::XorImm { dst, a, imm },
        BinOp::Shl => Op::ShlImm { ty, dst, a, imm },
        BinOp::Shr => Op::ShrImm { dst, a, imm },
        BinOp::FixMul | BinOp::FixDiv => return None,
    })
}

fn negate(cmp: CmpOp) -> CmpOp {
    match cmp {
        CmpOp::Eq => CmpOp::Ne,
        CmpOp::Ne => CmpOp::Eq,
        CmpOp::Lt => CmpOp::Ge,
        CmpOp::Ge => CmpOp::Lt,
        CmpOp::Le => CmpOp::Gt,
        CmpOp::Gt => CmpOp::Le,
    }
}

/// Whether every value of `from` is also a value of `to`.
fn keeps_every_value(from: Ty, to: Ty) -> bool {
    from == to || to == Ty::I32 || (from == Ty::U8 && matches!(to, Ty::U16 | Ty::I16))
}
