//! Unary and binary operators.

use rivet_mir::{BinOp, CmpOp, Expr as Mir, LogicOp, Stmt, Ty, UnOp};
use rivet_syntax::Span;
use rivet_syntax::ast::{Binary, Expr, ExprKind, Unary};

use super::vector::beside;
use super::{Lowerer, Value};
use crate::context::Checked;
use crate::fold;
use crate::types::Type;

/// How an operator is lowered.
pub(super) enum Kind {
    Arithmetic(BinOp),
    Compare(CmpOp),
    Logic(LogicOp),
}

pub(super) fn kind(op: Binary) -> Kind {
    match op {
        Binary::Add => Kind::Arithmetic(BinOp::Add),
        Binary::Sub => Kind::Arithmetic(BinOp::Sub),
        Binary::Mul => Kind::Arithmetic(BinOp::Mul),
        Binary::Div => Kind::Arithmetic(BinOp::Div),
        Binary::Rem => Kind::Arithmetic(BinOp::Rem),
        Binary::BitAnd => Kind::Arithmetic(BinOp::And),
        Binary::BitOr => Kind::Arithmetic(BinOp::Or),
        Binary::BitXor => Kind::Arithmetic(BinOp::Xor),
        Binary::Shl => Kind::Arithmetic(BinOp::Shl),
        Binary::Shr => Kind::Arithmetic(BinOp::Shr),
        Binary::Eq => Kind::Compare(CmpOp::Eq),
        Binary::Ne => Kind::Compare(CmpOp::Ne),
        Binary::Lt => Kind::Compare(CmpOp::Lt),
        Binary::Le => Kind::Compare(CmpOp::Le),
        Binary::Gt => Kind::Compare(CmpOp::Gt),
        Binary::Ge => Kind::Compare(CmpOp::Ge),
        Binary::And => Kind::Logic(LogicOp::And),
        Binary::Or => Kind::Logic(LogicOp::Or),
    }
}

impl<'a> Lowerer<'_, 'a> {
    /// Whether an expression is made only of whole numbers that are known when the
    /// program is built, written out or the length of an array, and so takes the
    /// type of what it is combined with.
    pub(super) fn adapts(&mut self, expr: &'a Expr) -> bool {
        match &expr.kind {
            ExprKind::Int(_) => true,
            ExprKind::Method(value, name, args) => {
                // A problem found here is reported again when `expr` is lowered.
                matches!(self.known_len(value, name, args), Ok(Some(_)))
            }
            ExprKind::Unary(Unary::Neg, a) => self.adapts(a),
            ExprKind::Binary(op, a, b) => {
                matches!(kind(*op), Kind::Arithmetic(_)) && self.adapts(a) && self.adapts(b)
            }
            _ => false,
        }
    }

    pub(super) fn unary(
        &mut self,
        op: Unary,
        operand: &'a Expr,
        want: Option<Type>,
    ) -> Checked<Value> {
        // -32768 is an `i16` although 32768 is not.
        if let (Unary::Neg, ExprKind::Int(value)) = (op, &operand.kind) {
            return self.negative(operand.span, -value, want);
        }
        // Nor does a length wrap round, to another number than the one written.
        if let (Unary::Neg, ExprKind::Method(array, name, args)) = (op, &operand.kind)
            && let Some(len) = self.known_len(array, name, args)?
        {
            let want = want.filter(|ty| ty.is_number());
            return self.negative(operand.span, -i64::from(len), want);
        }
        let value = self.expr(operand, want)?;
        let ty = value.ty;
        let mir = match op {
            Unary::Neg if ty.is_number() => UnOp::Neg,
            Unary::Not if ty == Type::Bool => UnOp::IsZero,
            Unary::Not if ty.is_int() => UnOp::Not,
            Unary::Neg if ty == Type::Vec => return self.vec_opposite(operand.span, value),
            _ => {
                let sign = if op == Unary::Neg { '-' } else { '!' };
                let message = format!("`{sign}` does not apply to `{}`", self.cx.show(ty));
                return self.cx.error(operand.span, message);
            }
        };
        if mir == UnOp::Neg {
            self.exact_opposite(operand.span, &value)?;
        }
        Ok(Value::new(ty, fold::unary(mir, ty.mir(), value.one())))
    }

    fn negative(&mut self, span: Span, value: i64, want: Option<Type>) -> Checked<Value> {
        let ty = match want {
            Some(ty) if ty.is_number() => ty,
            _ if Type::I16.int_range().contains(&value) => Type::I16,
            _ => Type::I32,
        };
        if !ty.int_range().contains(&value) {
            let message = format!("{value} does not fit in `{}`", self.cx.show(ty));
            return self.cx.error(span, message);
        }
        let scaled = if ty == Type::Fix { value << 16 } else { value };
        Ok(Value::constant(ty, scaled as i32))
    }

    pub(super) fn binary(
        &mut self,
        span: Span,
        op: Binary,
        a: &'a Expr,
        b: &'a Expr,
        want: Option<Type>,
    ) -> Checked<Value> {
        let whole = op;
        match kind(op) {
            Kind::Logic(op) => self.logic(op, a, b),
            Kind::Compare(op) => {
                let (a, b) = self.pair(whole, a, b, None)?;
                self.compare(span, op, a, b)
            }
            Kind::Arithmetic(op @ (BinOp::Shl | BinOp::Shr)) => self.shift(op, a, b, want),
            Kind::Arithmetic(op) => {
                let (a, b) = self.pair(whole, a, b, want)?;
                self.arithmetic(span, op, a, b)
            }
        }
    }

    /// The sides of a comparison and whether it holds; none for any other expression.
    pub(super) fn sides(&mut self, expr: &'a Expr) -> Checked<Option<([Value; 2], Mir)>> {
        let ExprKind::Binary(whole, a, b) = &expr.kind else {
            return Ok(None);
        };
        let Kind::Compare(op) = kind(*whole) else {
            return Ok(None);
        };
        let (a, b) = self.pair(*whole, a, b, None)?;
        let holds = self.compare(expr.span, op, a.clone(), b.clone())?;
        Ok(Some(([a, b], holds.one())))
    }

    /// Lowers both operands, letting whole numbers take the other's type.
    fn pair(
        &mut self,
        op: Binary,
        a: &'a Expr,
        b: &'a Expr,
        want: Option<Type>,
    ) -> Checked<(Value, Value)> {
        if self.adapts(a) && !self.adapts(b) {
            // Order does not matter: `a` is only numbers.
            let right = self.expr(b, want)?;
            let hint = beside(right.ty, op);
            return Ok((self.expr(a, Some(hint))?, right));
        }
        let left = self.expr(a, want)?;
        let mark = self.out.len();
        let hint = beside(left.ty, op);
        let right = self.expr(b, Some(hint))?;
        Ok((self.keep(mark, left), right))
    }

    /// `a op b` on values that are already lowered.
    pub(super) fn arithmetic(
        &mut self,
        span: Span,
        op: BinOp,
        a: Value,
        b: Value,
    ) -> Checked<Value> {
        let ty = a.ty;
        if ty == Type::Vec || b.ty == Type::Vec && ty == Type::Fix {
            return self.vec_arithmetic(span, op, a, b);
        }
        if ty == Type::Tile && b.ty.is_int() && matches!(op, BinOp::Add | BinOp::Sub) {
            let (b_ty, offset) = (b.ty.mir(), b.one());
            // Checked before the cast, which would make a number below zero a large one.
            self.exact_binary(span, op, ty, &a.parts.clone().one(), &offset)?;
            let offset = fold::cast(b_ty, Ty::U16, offset);
            return Ok(Value::new(ty, fold::binary(op, Ty::U16, a.one(), offset)));
        }
        self.same(b.ty, ty, span)?;
        let bits = matches!(op, BinOp::And | BinOp::Or | BinOp::Xor);
        let op = match op {
            BinOp::Mul if ty == Type::Fix => BinOp::FixMul,
            BinOp::Div if ty == Type::Fix => BinOp::FixDiv,
            _ if ty.is_int() || bits && ty == Type::Bool || !bits && ty == Type::Fix => op,
            _ => {
                let message = format!("this operator does not apply to `{}`", self.cx.show(ty));
                return self.cx.error(span, message);
            }
        };
        Ok(Value::new(ty, self.folded(span, op, ty, a.one(), b.one())?))
    }

    fn compare(&mut self, span: Span, op: CmpOp, a: Value, b: Value) -> Checked<Value> {
        self.same(b.ty, a.ty, span)?;
        let equality = matches!(op, CmpOp::Eq | CmpOp::Ne);
        if !equality && !a.ty.is_number() || matches!(a.ty, Type::Unit | Type::Never) {
            let message = format!("`{}` values have no order", self.cx.show(a.ty));
            return self.cx.error(span, message);
        }
        if a.ty == Type::Vec && b.ty == Type::Vec {
            return Ok(Self::vec_compare(op, a, b));
        }
        Ok(Value::new(
            Type::Bool,
            fold::compare(op, a.ty.mir(), a.one(), b.one()),
        ))
    }

    fn shift(&mut self, op: BinOp, a: &'a Expr, b: &'a Expr, want: Option<Type>) -> Checked<Value> {
        let value = self.expr(a, want)?;
        if !value.ty.is_int() {
            let message = format!("`{}` cannot be shifted", self.cx.show(value.ty));
            return self.cx.error(a.span, message);
        }
        let mark = self.out.len();
        let count = self.expr(b, Some(Type::U16))?;
        let value = self.keep(mark, value);
        self.shifted(op, value, count, b.span)
    }

    /// Shifts by `count`, of which only the bits below the width matter.
    pub(super) fn shifted(
        &mut self,
        op: BinOp,
        value: Value,
        count: Value,
        span: Span,
    ) -> Checked<Value> {
        if !count.ty.is_int() {
            return self.cx.error(span, "a shift count is a whole number");
        }
        self.exact_shift(span, op, &value, &count)?;
        let mask = value.ty.mir().bytes() * 8 - 1;
        let count = fold::cast(count.ty.mir(), Ty::U16, count.one());
        let count = fold::binary(BinOp::And, Ty::U16, count, fold::u16(mask as u16));
        Ok(Value::new(
            value.ty,
            fold::binary(op, value.ty.mir(), value.one(), count),
        ))
    }

    fn logic(&mut self, op: LogicOp, a: &'a Expr, b: &'a Expr) -> Checked<Value> {
        let left = self.number(a, Type::Bool)?;
        // A computed array looks at `b` only if `a` does not decide.
        if self.computing()
            && let Some(known) = fold::constant(&left)
        {
            if known == i32::from(op == LogicOp::Or) {
                return Ok(Value::new(Type::Bool, left));
            }
            return self
                .number(b, Type::Bool)
                .map(|b| Value::new(Type::Bool, b));
        }
        let (right_stmts, right) = self.collect(|l| l.number(b, Type::Bool));
        let right = right?;
        if right_stmts.is_empty() {
            if let Some(known) = fold::decided(op, &left, &right, self.cx.target) {
                return Ok(Value::constant(Type::Bool, i32::from(known)));
            }
            return Ok(Value::new(Type::Bool, fold::logic(op, left, right)));
        }
        // `b` has effects: run it only when `a` does not decide.
        let result = self.local(Ty::U8);
        self.out.push(Stmt::SetLocal(result, left));
        let mut run = right_stmts;
        run.push(Stmt::SetLocal(result, right));
        let test = Mir::Local(result);
        let (then, other) = if op == LogicOp::And {
            (run, vec![])
        } else {
            (vec![], run)
        };
        self.out.push(Stmt::If(test, then, other));
        Ok(Value::new(Type::Bool, Mir::Local(result)))
    }
}
