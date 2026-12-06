// SPDX-License-Identifier: AGPL-3.0-or-later
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

//! Built-in unary, binary, ternary, conversion, and bitcast evaluators for
//! StageL 3 (`.sl3`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::cell::RefCell;
use std::rc::Rc;

use super::super::ast::{BinaryOp, StageLType, TernaryOp, UnaryOp};
use super::vm::{EvalSignal, StageLWorkspaceVm};
use super::{BufStorage, Value};

fn wrap_checked(
    res: Option<Value>,
    fault_msg: impl FnOnce() -> String,
) -> EvalSignal {
    match res {
        Some(v) => EvalSignal::Value(v),
        None => EvalSignal::Fault(fault_msg()),
    }
}

macro_rules! fixed_pair_arms {
    ($left:expr, $right:expr, $op_name:expr, $handler:ident) => {
        match ($left, $right) {
            (Value::U8(a), Value::U8(b)) => $handler!(U8, a, b),
            (Value::I32(a), Value::I32(b)) => $handler!(I32, a, b),
            (Value::U32(a), Value::U32(b)) => $handler!(U32, a, b),
            (Value::I64(a), Value::I64(b)) => $handler!(I64, a, b),
            (Value::U64(a), Value::U64(b)) => $handler!(U64, a, b),
            (l, r) => {
                bail!("Mismatched types {l:?} vs {r:?} for '{}'", $op_name);
            }
        }
    };
}

#[derive(Clone, Copy)]
enum BitUnaryOp {
    BitNot,
    Clz,
    Ctz,
    Popcnt,
}

fn eval_fixed_unary_bit(op: BitUnaryOp, val: Value) -> Result<EvalSignal> {
    macro_rules! bit_unary_arms {
        ($($V:ident),+) => {
            match val {
                $(Value::$V(x) => match op {
                    BitUnaryOp::BitNot => Value::$V(!x),
                    BitUnaryOp::Clz => Value::U32(x.leading_zeros()),
                    BitUnaryOp::Ctz => Value::U32(x.trailing_zeros()),
                    BitUnaryOp::Popcnt => Value::U32(x.count_ones()),
                },)+
                other => {
                    let name = match op {
                        BitUnaryOp::BitNot => "bitNot",
                        BitUnaryOp::Clz => "clz",
                        BitUnaryOp::Ctz => "ctz",
                        BitUnaryOp::Popcnt => "popcnt",
                    };
                    bail!("Invalid operand {other:?} for '{name}'");
                }
            }
        };
    }
    Ok(EvalSignal::Value(bit_unary_arms!(U8, I32, U32, I64, U64)))
}

pub(super) fn eval_unary(op: UnaryOp, val: Value) -> Result<EvalSignal> {
    match op {
        UnaryOp::Neg => match val {
            Value::I32(x) => Ok(wrap_checked(x.checked_neg().map(Value::I32), || {
                String::from("i32 neg overflow")
            })),
            Value::I64(x) => Ok(wrap_checked(x.checked_neg().map(Value::I64), || {
                String::from("i64 neg overflow")
            })),
            other => bail!("Invalid operand {other:?} for 'neg'"),
        },
        UnaryOp::BitNot => eval_fixed_unary_bit(BitUnaryOp::BitNot, val),
        UnaryOp::Clz => eval_fixed_unary_bit(BitUnaryOp::Clz, val),
        UnaryOp::Ctz => eval_fixed_unary_bit(BitUnaryOp::Ctz, val),
        UnaryOp::Popcnt => eval_fixed_unary_bit(BitUnaryOp::Popcnt, val),
        UnaryOp::Not => match val {
            Value::Bool(b) => Ok(EvalSignal::Value(Value::Bool(!b))),
            other => bail!("Invalid operand {other:?} for 'not'"),
        },
        UnaryOp::Len => {
            let len = match val {
                Value::List(xs) => xs.len(),
                Value::Buf(b) => b.borrow().elems.len(),
                other => bail!("Invalid operand {other:?} for 'len'"),
            };
            Ok(EvalSignal::Value(Value::U64(
                u64::try_from(len).context("len exceeds u64")?,
            )))
        }
        UnaryOp::BufFreeze => {
            let Value::Buf(b) = val else {
                bail!("Invalid operand {val:?} for 'bufFreeze'");
            };
            let mut st = b.borrow_mut();
            if st.frozen {
                return Ok(EvalSignal::Fault(String::from(
                    "bufFreeze called on an already-frozen buffer",
                )));
            }
            st.frozen = true;
            let frozen_vec = std::mem::take(&mut st.elems);
            Ok(EvalSignal::Value(Value::List(Rc::new(frozen_vec))))
        }
        UnaryOp::RequestCapability => Ok(EvalSignal::Fault(
            "requestCapability (Dc 2616) requires a host WASM capability runtime"
                .to_owned(),
        )),
    }
}

fn eval_shift(is_left: bool, val: Value, count: Value) -> Result<EvalSignal> {
    let Value::U32(cnt) = count else {
        bail!("Shift count must be u32, got {count:?}");
    };
    macro_rules! shift_arm {
        ($V:ident, $x:expr) => {{
            let shifted = if is_left {
                $x.checked_shl(cnt)
            } else {
                $x.checked_shr(cnt)
            };
            Ok(wrap_checked(shifted.map(Value::$V), || {
                format!("shift count {cnt} out of range")
            }))
        }};
    }
    match val {
        Value::U8(x) => shift_arm!(U8, x),
        Value::I32(x) => shift_arm!(I32, x),
        Value::U32(x) => shift_arm!(U32, x),
        Value::I64(x) => shift_arm!(I64, x),
        Value::U64(x) => shift_arm!(U64, x),
        other => bail!("Invalid operand {other:?} for shift"),
    }
}

fn eval_rotate(is_left: bool, val: Value, count: Value) -> Result<EvalSignal> {
    let Value::U32(cnt) = count else {
        bail!("Rotate count must be u32, got {count:?}");
    };
    macro_rules! rotate_arms {
        ($($V:ident),+) => {
            match val {
                $(Value::$V(x) => Value::$V(if is_left {
                    x.rotate_left(cnt)
                } else {
                    x.rotate_right(cnt)
                }),)+
                other => bail!("Invalid operand {other:?} for rotate"),
            }
        };
    }
    Ok(EvalSignal::Value(rotate_arms!(U8, U32, U64)))
}

fn cmp_numeric(
    left: &Value,
    right: &Value,
    pred: fn(std::cmp::Ordering) -> bool,
) -> Result<EvalSignal> {
    let ord = match (left, right) {
        (Value::U8(a), Value::U8(b)) => a.cmp(b),
        (Value::I32(a), Value::I32(b)) => a.cmp(b),
        (Value::U32(a), Value::U32(b)) => a.cmp(b),
        (Value::I64(a), Value::I64(b)) => a.cmp(b),
        (Value::U64(a), Value::U64(b)) => a.cmp(b),
        (l, r) => bail!("Mismatched types {l:?} vs {r:?} for comparison"),
    };
    Ok(EvalSignal::Value(Value::Bool(pred(ord))))
}

fn eval_get(seq: Value, index: Value) -> Result<EvalSignal> {
    let idx = index.as_u64_index("get")?;
    let opt = match seq {
        Value::List(xs) => xs.get(idx).cloned(),
        Value::Buf(b) => b.borrow().elems.get(idx).cloned(),
        other => bail!("Invalid operand {other:?} for 'get'"),
    };
    match opt {
        Some(v) => Ok(EvalSignal::Value(v)),
        None => Ok(EvalSignal::Fault(format!("get index {idx} out of bounds"))),
    }
}

#[derive(Clone, Copy)]
enum BufBinOp {
    Fill,
    Push,
    Extend,
}

fn eval_buf_binary(
    vm: &StageLWorkspaceVm,
    op: BufBinOp,
    left: Value,
    right: Value,
) -> Result<EvalSignal> {
    match op {
        BufBinOp::Fill => {
            let len = right.as_u64_index("bufFill")?;
            if let Some(fault) = vm.check_seq_limit(len, "bufFill capacity") {
                return Ok(fault);
            }
            let mut elems = Vec::with_capacity(len.min(65_536));
            elems.resize(len, left);
            Ok(EvalSignal::Value(Value::Buf(Rc::new(RefCell::new(
                BufStorage {
                    elems,
                    frozen: false,
                },
            )))))
        }
        BufBinOp::Push => {
            let Value::Buf(b) = left else {
                bail!("Invalid buffer operand for 'bufPush'");
            };
            let mut st = b.borrow_mut();
            if st.frozen {
                return Ok(EvalSignal::Fault(String::from(
                    "bufPush on frozen buffer",
                )));
            }
            let next_len = st
                .elems
                .len()
                .checked_add(1)
                .context("bufPush length overflow")?;
            if let Some(fault) = vm.check_seq_limit(next_len, "bufPush") {
                return Ok(fault);
            }
            st.elems.push(right);
            Ok(EvalSignal::Value(Value::Void))
        }
        BufBinOp::Extend => {
            let (Value::Buf(b), Value::List(xs)) = (left, right) else {
                bail!("Invalid operands for 'bufExtend'");
            };
            let mut st = b.borrow_mut();
            if st.frozen {
                return Ok(EvalSignal::Fault(String::from(
                    "bufExtend on frozen buffer",
                )));
            }
            let total = st
                .elems
                .len()
                .checked_add(xs.len())
                .context("bufExtend length overflow")?;
            if let Some(fault) = vm.check_seq_limit(total, "bufExtend result") {
                return Ok(fault);
            }
            st.elems.extend_from_slice(&xs);
            Ok(EvalSignal::Value(Value::Void))
        }
    }
}

#[derive(Clone, Copy)]
enum ArithBinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

impl ArithBinOp {
    const fn keyword(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Mul => "mul",
            Self::Div => "div",
            Self::Rem => "rem",
        }
    }
}

fn eval_checked_arith(
    op: ArithBinOp,
    left: Value,
    right: Value,
) -> Result<EvalSignal> {
    let op_name = op.keyword();
    macro_rules! checked_arm {
        ($V:ident, $a:expr, $b:expr) => {{
            let res = match op {
                ArithBinOp::Add => $a.checked_add($b),
                ArithBinOp::Sub => $a.checked_sub($b),
                ArithBinOp::Mul => $a.checked_mul($b),
                ArithBinOp::Div => $a.checked_div($b),
                ArithBinOp::Rem => $a.checked_rem($b),
            };
            Ok(wrap_checked(res.map(Value::$V), || {
                format!("checked arithmetic fault in '{op_name}'")
            }))
        }};
    }
    fixed_pair_arms!(left, right, op_name, checked_arm)
}

#[derive(Clone, Copy)]
enum WrapOrBitOp {
    WrapAdd,
    WrapSub,
    WrapMul,
    BitAnd,
    BitOr,
    BitXor,
}

impl WrapOrBitOp {
    const fn keyword(self) -> &'static str {
        match self {
            Self::WrapAdd => "wrapAdd",
            Self::WrapSub => "wrapSub",
            Self::WrapMul => "wrapMul",
            Self::BitAnd => "bitAnd",
            Self::BitOr => "bitOr",
            Self::BitXor => "bitXor",
        }
    }
}

fn eval_wrap_or_bit(
    op: WrapOrBitOp,
    left: Value,
    right: Value,
) -> Result<EvalSignal> {
    macro_rules! wrap_arm {
        ($V:ident, $a:expr, $b:expr) => {
            Ok(EvalSignal::Value(Value::$V(match op {
                WrapOrBitOp::WrapAdd => $a.wrapping_add($b),
                WrapOrBitOp::WrapSub => $a.wrapping_sub($b),
                WrapOrBitOp::WrapMul => $a.wrapping_mul($b),
                WrapOrBitOp::BitAnd => $a & $b,
                WrapOrBitOp::BitOr => $a | $b,
                WrapOrBitOp::BitXor => $a ^ $b,
            })))
        };
    }
    fixed_pair_arms!(left, right, op.keyword(), wrap_arm)
}

pub(super) fn eval_binary(
    vm: &StageLWorkspaceVm,
    op: BinaryOp,
    left: Value,
    right: Value,
) -> Result<EvalSignal> {
    match op {
        BinaryOp::Add => eval_checked_arith(ArithBinOp::Add, left, right),
        BinaryOp::Sub => eval_checked_arith(ArithBinOp::Sub, left, right),
        BinaryOp::Mul => eval_checked_arith(ArithBinOp::Mul, left, right),
        BinaryOp::Div => eval_checked_arith(ArithBinOp::Div, left, right),
        BinaryOp::Rem => eval_checked_arith(ArithBinOp::Rem, left, right),
        BinaryOp::WrapAdd => eval_wrap_or_bit(WrapOrBitOp::WrapAdd, left, right),
        BinaryOp::WrapSub => eval_wrap_or_bit(WrapOrBitOp::WrapSub, left, right),
        BinaryOp::WrapMul => eval_wrap_or_bit(WrapOrBitOp::WrapMul, left, right),
        BinaryOp::BitAnd => eval_wrap_or_bit(WrapOrBitOp::BitAnd, left, right),
        BinaryOp::BitOr => eval_wrap_or_bit(WrapOrBitOp::BitOr, left, right),
        BinaryOp::BitXor => eval_wrap_or_bit(WrapOrBitOp::BitXor, left, right),
        BinaryOp::Shl => eval_shift(true, left, right),
        BinaryOp::Shr => eval_shift(false, left, right),
        BinaryOp::Rotl => eval_rotate(true, left, right),
        BinaryOp::Rotr => eval_rotate(false, left, right),
        BinaryOp::Eq => Ok(EvalSignal::Value(Value::Bool(left == right))),
        BinaryOp::Ne => Ok(EvalSignal::Value(Value::Bool(left != right))),
        BinaryOp::Lt => cmp_numeric(&left, &right, std::cmp::Ordering::is_lt),
        BinaryOp::Le => cmp_numeric(&left, &right, std::cmp::Ordering::is_le),
        BinaryOp::Gt => cmp_numeric(&left, &right, std::cmp::Ordering::is_gt),
        BinaryOp::Ge => cmp_numeric(&left, &right, std::cmp::Ordering::is_ge),
        BinaryOp::Get => eval_get(left, right),
        BinaryOp::Concat => match (left, right) {
            (Value::List(a), Value::List(b)) => {
                let total = a
                    .len()
                    .checked_add(b.len())
                    .context("concat length overflow")?;
                if let Some(fault) = vm.check_seq_limit(total, "concat result")
                {
                    return Ok(fault);
                }
                let mut merged = Vec::with_capacity(total);
                merged.extend_from_slice(&a);
                merged.extend_from_slice(&b);
                Ok(EvalSignal::Value(Value::List(Rc::new(merged))))
            }
            _ => bail!("Invalid operands for 'concat'"),
        },
        BinaryOp::BufFill => eval_buf_binary(vm, BufBinOp::Fill, left, right),
        BinaryOp::BufPush => eval_buf_binary(vm, BufBinOp::Push, left, right),
        BinaryOp::BufExtend => {
            eval_buf_binary(vm, BufBinOp::Extend, left, right)
        }
        BinaryOp::And | BinaryOp::Or => {
            bail!(
                "Short-circuit logical operators must be evaluated directly in eval_expr"
            );
        }
    }
}

pub(super) fn eval_ternary(
    op: TernaryOp,
    v1: Value,
    v2: Value,
    v3: Value,
) -> Result<EvalSignal> {
    match op {
        TernaryOp::Slice => {
            let start = v2.as_u64_index("slice start")?;
            let end = v3.as_u64_index("slice end")?;
            let Value::List(xs) = v1 else {
                bail!("Invalid sequence operand {v1:?} for 'slice'");
            };
            if start > end || end > xs.len() {
                return Ok(EvalSignal::Fault(format!(
                    "slice bounds [{start}..{end}) out of range for len {}",
                    xs.len()
                )));
            }
            let sub = xs
                .get(start..end)
                .context("Validated slice bounds failed")?
                .to_vec();
            Ok(EvalSignal::Value(Value::List(Rc::new(sub))))
        }
        TernaryOp::BufSet => {
            let Value::Buf(b) = v1 else {
                bail!("Invalid buffer operand {v1:?} for 'bufSet'");
            };
            let idx = v2.as_u64_index("bufSet")?;
            let mut st = b.borrow_mut();
            if st.frozen {
                return Ok(EvalSignal::Fault(String::from(
                    "bufSet on frozen buffer",
                )));
            }
            let Some(slot) = st.elems.get_mut(idx) else {
                return Ok(EvalSignal::Fault(format!(
                    "bufSet index {idx} out of bounds"
                )));
            };
            *slot = v3;
            Ok(EvalSignal::Value(Value::Void))
        }
    }
}

pub(super) fn eval_conv(
    val: Value,
    target_ty: &StageLType,
) -> Result<EvalSignal> {
    let n: i128 = match val {
        Value::U8(x) => i128::from(x),
        Value::I32(x) => i128::from(x),
        Value::U32(x) => i128::from(x),
        Value::I64(x) => i128::from(x),
        Value::U64(x) => i128::from(x),
        other => bail!("Invalid source operand {other:?} for 'conv'"),
    };
    let converted = match target_ty {
        StageLType::U8 => u8::try_from(n).ok().map(Value::U8),
        StageLType::I32 => i32::try_from(n).ok().map(Value::I32),
        StageLType::U32 => u32::try_from(n).ok().map(Value::U32),
        StageLType::I64 => i64::try_from(n).ok().map(Value::I64),
        StageLType::U64 => u64::try_from(n).ok().map(Value::U64),
        other => bail!("Invalid target type '{other}' for 'conv'"),
    };
    Ok(match converted {
        Some(v) => EvalSignal::Value(v),
        None => EvalSignal::Fault(format!(
            "conv out of range converting {n} to {target_ty}"
        )),
    })
}

pub(super) fn eval_bitcast(
    val: Value,
    target_ty: &StageLType,
) -> Result<EvalSignal> {
    let out = match (val, target_ty) {
        (Value::U8(x), StageLType::U8) => Value::U8(x),
        (Value::I32(x), StageLType::I32) => Value::I32(x),
        (Value::I32(x), StageLType::U32) => {
            Value::U32(u32::from_le_bytes(x.to_le_bytes()))
        }
        (Value::U32(x), StageLType::U32) => Value::U32(x),
        (Value::U32(x), StageLType::I32) => {
            Value::I32(i32::from_le_bytes(x.to_le_bytes()))
        }
        (Value::I64(x), StageLType::I64) => Value::I64(x),
        (Value::I64(x), StageLType::U64) => {
            Value::U64(u64::from_le_bytes(x.to_le_bytes()))
        }
        (Value::U64(x), StageLType::U64) => Value::U64(x),
        (Value::U64(x), StageLType::I64) => {
            Value::I64(i64::from_le_bytes(x.to_le_bytes()))
        }
        (src, dst) => bail!("Invalid bitcast from {src:?} to {dst}"),
    };
    Ok(EvalSignal::Value(out))
}
