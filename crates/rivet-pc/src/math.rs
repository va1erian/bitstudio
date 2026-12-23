//! Arithmetic with the semantics `rivet_mir::interp` defines, total for any
//! operands so that no image can make the machine panic.

use rivet_mir::{CmpOp, Ty};

#[inline]
pub(crate) fn add(ty: Ty, a: i32, b: i32) -> i32 {
    ty.wrap(i64::from(a) + i64::from(b))
}

#[inline]
pub(crate) fn sub(ty: Ty, a: i32, b: i32) -> i32 {
    ty.wrap(i64::from(a) - i64::from(b))
}

#[inline]
pub(crate) fn mul(ty: Ty, a: i32, b: i32) -> i32 {
    ty.wrap(i64::from(a) * i64::from(b))
}

#[inline]
pub(crate) fn div(ty: Ty, a: i32, b: i32) -> i32 {
    match b {
        0 => 0,
        _ => ty.wrap(i64::from(a) / i64::from(b)),
    }
}

#[inline]
pub(crate) fn rem(a: i32, b: i32) -> i32 {
    match b {
        0 => 0,
        // `i32::MIN % -1` overflows in 32 bits; the true remainder is 0.
        _ => a.wrapping_rem(b),
    }
}

#[inline]
pub(crate) fn shl(ty: Ty, a: i32, count: i32) -> i32 {
    ty.wrap(i64::from(a) << (count & 31))
}

#[inline]
pub(crate) fn shr(a: i32, count: i32) -> i32 {
    a >> (count & 31)
}

#[inline]
pub(crate) fn fix_mul(a: i32, b: i32) -> i32 {
    ((i64::from(a) * i64::from(b)) >> 16) as i32
}

#[inline]
pub(crate) fn fix_div(a: i32, b: i32) -> i32 {
    match b {
        0 => 0,
        _ => ((i64::from(a) << 16) / i64::from(b)) as i32,
    }
}

#[inline]
pub(crate) fn compare(cmp: CmpOp, a: i32, b: i32) -> bool {
    match cmp {
        CmpOp::Eq => a == b,
        CmpOp::Ne => a != b,
        CmpOp::Lt => a < b,
        CmpOp::Le => a <= b,
        CmpOp::Gt => a > b,
        CmpOp::Ge => a >= b,
    }
}
