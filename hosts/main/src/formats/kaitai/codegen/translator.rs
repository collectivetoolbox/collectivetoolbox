// SPDX-License-Identifier: AGPL-3.0-or-later AND GPL-3.0-or-later AND MIT AND BSD-3-Clause
// SPDX-License-Identifier for parts derived from kaitai_struct_compiler: GPL-3.0-or-later AND MIT AND BSD-3-Clause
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

/*

Kaitai Struct compiler itself is copyright (C) 2015-2026 Kaitai Project.

Portions of Kaitai Struct compiler are loosely based on pythonparse from FastParse and are copyright (c) 2014 Li Haoyi (haoyi.sg@gmail.com).

Portions of Kaitai Struct compiler are based on scala/xml/Utility.scala from Scala XML.

Copyright (c) 2002-2017 EPFL
Copyright (c) 2011-2017 Lightbend, Inc.

See full license information at the end of this file.
*/

//! Kaitai expression to Rust source code translator.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::expr::ast::{BoolOp, CmpOp, Expr, Operator, UnaryOp};
use crate::precompile::hierarchy::{
    ClassSpec, to_upper_camel_case, types_to_class_name,
};
use crate::precompile::types::{
    BitEndianness, DataType, Endianness, RepeatMode,
};

#[path = "translator/operators.rs"]
mod operators;
#[path = "translator/type_inference.rs"]
mod type_inference;

pub use operators::*;
pub use type_inference::*;

/// Context for translating Kaitai expressions into Rust code.
#[derive(Debug, Clone)]
pub struct TranslationContext<'a> {
    /// The class currently being compiled.
    pub current_class: &'a ClassSpec,
    /// The root class of the file specification.
    pub root: &'a ClassSpec,
    /// Whether the expression is inside the `read()` method (where `self` is `self_rc: &OptRc<Self>`).
    pub in_reader: bool,
    /// Type of the current element if in a loop/validation context.
    pub element_type: Option<&'a DataType>,
}

impl<'a> TranslationContext<'a> {
    /// Creates a new translation context.
    #[must_use]
    pub const fn new(
        current_class: &'a ClassSpec,
        root: &'a ClassSpec,
        in_reader: bool,
    ) -> Self {
        Self {
            current_class,
            root,
            in_reader,
            element_type: None,
        }
    }

    #[must_use]
    pub const fn with_element_type<'b>(
        &'b self,
        element_type: Option<&'b DataType>,
    ) -> TranslationContext<'b> {
        TranslationContext {
            current_class: self.current_class,
            root: self.root,
            in_reader: self.in_reader,
            element_type,
        }
    }

    /// Checks whether an attribute name is an instance in the current format specification.
    #[must_use]
    pub fn is_instance(&self, attr: &str) -> bool {
        Self::check_instance(attr, self.root)
    }

    fn check_instance(attr: &str, class: &ClassSpec) -> bool {
        if class.instances.contains_key(attr) {
            return true;
        }
        for sub in class.subclasses.values() {
            if Self::check_instance(attr, sub) {
                return true;
            }
        }
        false
    }

    /// Checks whether an instance returns an Option (conditional or switch instance).
    #[must_use]
    pub fn is_instance_returning_option(&self, attr: &str) -> bool {
        Self::check_instance_returns_option(attr, self.root)
    }

    fn check_instance_returns_option(attr: &str, class: &ClassSpec) -> bool {
        if let Some(inst) = class.instances.get(attr) {
            match &inst.data_type {
                DataType::SwitchType { cases, .. } => {
                    let is_numeric = !cases.is_empty()
                        && cases.values().all(is_numeric_type);
                    return !is_numeric;
                }
                _ => return false,
            }
        }
        for sub in class.subclasses.values() {
            if Self::check_instance_returns_option(attr, sub) {
                return true;
            }
        }
        false
    }

    /// The name of the receiver identifier in Rust (`"self_rc"` in reader, `"self"` otherwise).
    #[must_use]
    pub const fn self_name(&self) -> &'static str {
        if self.in_reader { "self_rc" } else { "self" }
    }
}

fn is_switch_type(expr: &Expr, ctx: &TranslationContext<'_>) -> bool {
    match expr {
        Expr::Name(name) => {
            if let Some(attr) =
                ctx.current_class.seq.iter().find(|a| a.id == *name)
            {
                return matches!(attr.data_type, DataType::SwitchType { .. });
            }
            if let Some(inst) = ctx.current_class.instances.get(name) {
                return matches!(inst.data_type, DataType::SwitchType { .. });
            }
        }
        Expr::Attribute { value, attr } => {
            if let Some(target_dt) = detect_type_approx(value, ctx) {
                let resolved = resolve_switch_type(&target_dt);
                if let DataType::UserType { names, .. } = resolved {
                    if let Some(cls) = find_class_spec(ctx.root, &names) {
                        if let Some(a) = cls.seq.iter().find(|a| a.id == *attr)
                        {
                            return matches!(
                                a.data_type,
                                DataType::SwitchType { .. }
                            );
                        }
                        if let Some(inst) = cls.instances.get(attr) {
                            return matches!(
                                inst.data_type,
                                DataType::SwitchType { .. }
                            );
                        }
                    }
                }
            }
        }
        _ => {}
    }
    false
}

/// Translates a Kaitai expression AST into a Rust code string.
#[must_use]
pub fn translate_expr(expr: &Expr, ctx: &TranslationContext<'_>) -> String {
    match expr {
        Expr::IntNum(n) => {
            if *n >= i128::from(i32::MIN) && *n <= i128::from(i32::MAX) {
                n.to_string()
            } else if *n >= i128::from(i64::MIN) && *n <= i128::from(i64::MAX) {
                format!("{n}_i64")
            } else {
                format!("{n}_i128")
            }
        }
        Expr::FloatNum(f) => {
            let s = f.to_string();
            if s.contains('.') { s } else { format!("{s}.0") }
        }
        Expr::Bool(b) => {
            if *b {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        Expr::Str(s) => format!("{s:?}"),
        Expr::List(elements) => {
            if let Some(elem_dt) = ctx.element_type {
                if matches!(
                    elem_dt,
                    DataType::Str { .. } | DataType::CalcStrType
                ) {
                    let elems = elements
                        .iter()
                        .map(|e| match e {
                            Expr::Str(s) => format!("{s:?}.to_string()"),
                            other => format!(
                                "{}.to_string()",
                                translate_expr(other, ctx)
                            ),
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    return format!("vec![{elems}]");
                }
                if is_numeric_type(elem_dt) {
                    let ct = kaitai_primitive_to_native(elem_dt);
                    let elems = elements
                        .iter()
                        .map(|e| match e {
                            Expr::IntNum(n) => format!("{n}_{ct}"),
                            Expr::FloatNum(f) => format!("{f}_{ct}"),
                            other => {
                                let s = translate_expr(other, ctx);
                                widen_expr(
                                    other,
                                    &s,
                                    detect_type_approx(other, ctx).as_ref(),
                                    elem_dt,
                                    ctx,
                                )
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    return format!("vec![{elems}]");
                }
            }
            let is_str_list = !elements.is_empty()
                && elements.iter().all(|e| matches!(e, Expr::Str(_)));
            if is_str_list {
                let elems = elements
                    .iter()
                    .map(|e| match e {
                        Expr::Str(s) => format!("{s:?}.to_string()"),
                        other => format!(
                            "{}.to_string()",
                            translate_expr(other, ctx)
                        ),
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                return format!("vec![{elems}]");
            }
            let is_bytes = !elements.is_empty()
                && elements.iter().all(|e| match e {
                    Expr::IntNum(n) => (0..=255).contains(n),
                    _ => false,
                });
            if is_bytes {
                let elems = elements
                    .iter()
                    .map(|e| match e {
                        Expr::IntNum(n) => format!("{n:#x}u8"),
                        _ => String::new(),
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("vec![{elems}]")
            } else {
                let elems = elements
                    .iter()
                    .map(|e| {
                        let s = translate_expr(e, ctx);
                        let is_io = matches!(e, Expr::Attribute { attr, .. } if attr == "_io");
                        if is_io {
                            return format!("Clone::clone(&*({s}))");
                        }
                        if matches!(ctx.element_type, Some(DataType::UserType { names, .. }) if names.as_slice() == ["struct"]) {
                            return format!("Struct::from_opt_rc(&({s}))");
                        }
                        s
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("vec![{elems}]")
            }
        }
        Expr::Name(name) => translate_name(name, ctx),
        Expr::Attribute { value, attr } => {
            translate_attribute(value, attr, ctx)
        }
        Expr::Subscript { value, idx } => {
            let val_str = translate_expr(value, ctx);
            let t = remove_deref(&val_str);
            let val_type = detect_type_approx(value, ctx);
            let numeric_switch_type = match &val_type {
                Some(DataType::ArrayType { element, .. }) => {
                    if matches!(**element, DataType::SwitchType { ref cases, .. } if !cases.is_empty() && cases.values().all(is_numeric_type))
                    {
                        let resolved = resolve_switch_type(element);
                        Some(kaitai_primitive_to_native(&resolved))
                    } else {
                        None
                    }
                }
                _ => None,
            };
            let deref = match &val_type {
                Some(DataType::ArrayType { element, .. }) => {
                    needs_deref(element)
                }
                Some(DataType::Bytes { .. } | DataType::CalcBytesType) => true,
                _ => false,
            };
            let idx_str = match &**idx {
                Expr::IntNum(n) if *n >= 0 => format!("{n}_usize"),
                _ => {
                    let i = translate_expr(idx, ctx);
                    if is_usize_expr_str(&i) {
                        i
                    } else {
                        match detect_type_approx(idx, ctx) {
                            Some(
                                DataType::Int1 { signed: false }
                                | DataType::IntMulti {
                                    signed: false,
                                    width: 1 | 2,
                                    ..
                                },
                            ) => format!("usize::from({i})"),
                            _ => format!("usize::try_from({i})?"),
                        }
                    }
                }
            };
            if let Some(num_type) = numeric_switch_type {
                format!(
                    "{num_type}::try_from({t}.get({idx_str}).ok_or(KError::CastError)?)?"
                )
            } else if deref {
                format!("*({t}.get({idx_str}).ok_or(KError::CastError)?)")
            } else {
                format!("{t}.get({idx_str}).ok_or(KError::CastError)?")
            }
        }
        Expr::UnaryOp { op, operand } => {
            let inner_str = translate_expr(operand, ctx);
            match op {
                UnaryOp::Not => format!("!({inner_str})"),
                UnaryOp::Minus => {
                    let op_type = detect_type_approx(operand, ctx);
                    if matches!(
                        op_type,
                        Some(DataType::Float { .. } | DataType::CalcFloatType)
                    ) {
                        format!("-({inner_str})")
                    } else if matches!(
                        op_type,
                        Some(DataType::IntMulti {
                            signed: false,
                            width: 8,
                            ..
                        })
                    ) {
                        format!("(0_i64).saturating_sub(to_i64({inner_str}))")
                    } else if matches!(
                        op_type,
                        Some(DataType::IntMulti {
                            signed: true,
                            width: 8,
                            ..
                        })
                    ) {
                        format!("(0_i64).saturating_sub({inner_str})")
                    } else if matches!(
                        op_type,
                        Some(
                            DataType::Int1 { signed: false }
                                | DataType::IntMulti { signed: false, .. }
                                | DataType::Bits { .. }
                        )
                    ) || inner_str.ends_with(".pos()")
                        || inner_str.ends_with("_raw()")
                        || inner_str.ends_with(".len()")
                        || inner_str.ends_with(".size()")
                        || inner_str.contains(" as u")
                    {
                        format!("(0_i32).saturating_sub(to_i32({inner_str}))")
                    } else {
                        format!("(0_i32).saturating_sub(to_i32({inner_str}))")
                    }
                }
                UnaryOp::Invert => format!("!({inner_str})"),
            }
        }
        Expr::BinOp { left, op, right } => {
            translate_bin_op(left, *op, right, ctx)
        }
        Expr::BoolOp { op, values } => translate_bool_op(*op, values, ctx),
        Expr::Compare { left, op, right } => {
            translate_compare(left, *op, right, ctx)
        }
        Expr::IfExp {
            condition,
            if_true,
            if_false,
        } => translate_if_exp(condition, if_true, if_false, ctx),
        Expr::CastToType { value, type_name } => {
            let raw_type = type_name.name_as_str();
            let is_array = type_name.is_array || raw_type.ends_with("[]");
            let base_raw = if is_array {
                raw_type.trim_end_matches("[]")
            } else {
                raw_type.as_str()
            };
            if base_raw == "bytes" {
                if let Expr::List(elements) = &**value {
                    let elems = elements
                        .iter()
                        .map(|e| match e {
                            Expr::IntNum(n) => format!("{n}_u8"),
                            other => {
                                let s = translate_expr(other, ctx);
                                format!("u8::try_from({s})?")
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("vec![{elems}]")
                } else {
                    let inner_str = translate_expr(value, ctx);
                    format!("Into::<Vec<u8>>::into(&{inner_str})")
                }
            } else if let Some(user_class) =
                resolve_user_class_name(base_raw, ctx)
            {
                if ctx
                    .current_class
                    .parent_name
                    .as_ref()
                    .is_some_and(|p| p.as_slice() == ["KStructUnit"])
                    && ctx.current_class.name.len() > 1
                    && ctx
                        .current_class
                        .name
                        .get(..ctx.current_class.name.len().saturating_sub(1))
                        .is_some_and(|prefix| {
                            user_class == types_to_class_name(prefix)
                        })
                {
                    if let Some(attr) = ctx.root.seq.iter().find(|a| {
                        if let DataType::UserType { names, .. } = &a.data_type {
                            resolve_user_class_name(&names.join("::"), ctx)
                                .as_deref()
                                == Some(user_class.as_str())
                                || types_to_class_name(names) == user_class
                        } else {
                            false
                        }
                    }) {
                        return format!(
                            "(*self._root.get_value().borrow().upgrade().as_ref().ok_or(KError::MissingRoot)?.{}()).clone()",
                            attr.id
                        );
                    }
                }
                let inner_str = translate_expr(value, ctx);
                if is_array {
                    format!(
                        "Vec::<OptRc<{user_class}>>::try_from({inner_str})?"
                    )
                } else {
                    let is_switch = is_switch_type(value, ctx);
                    let inner_has_cast = inner_str
                        .ends_with(".as_ref().ok_or(KError::CastError)?");
                    let is_struct = !is_switch
                        && matches!(detect_type_approx(value, ctx), Some(DataType::UserType { names, .. }) if names.as_slice() == ["struct"]);
                    let arg = if is_switch && !inner_has_cast {
                        let stripped = remove_deref(&inner_str);
                        format!(
                            "*({stripped}).as_ref().ok_or(KError::CastError)?"
                        )
                    } else {
                        inner_str
                    };
                    if is_struct {
                        format!(
                            "DowncastOptRc::<{user_class}>::downcast_optrc(&({arg}))?"
                        )
                    } else {
                        let stripped = remove_deref(&arg);
                        format!(
                            "OptRc::<{user_class}>::try_from(&*({stripped}))?"
                        )
                    }
                }
            } else {
                let rust_type = match base_raw {
                    "u1" => "u8",
                    "u2" => "u16",
                    "u4" => "u32",
                    "u8" => "u64",
                    "s1" => "i8",
                    "s2" => "i16",
                    "s4" => "i32",
                    "s8" => "i64",
                    "f4" => "f32",
                    "f8" => "f64",
                    "str" => "String",
                    other => other,
                };
                if is_array {
                    if let Expr::List(elements) = &**value {
                        let elems = elements
                            .iter()
                            .map(|e| match e {
                                Expr::IntNum(n) => format!("{n}_{rust_type}"),
                                other => {
                                    let s = translate_expr(other, ctx);
                                    format!("{rust_type}::try_from({s})?")
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        format!("vec![{elems}]")
                    } else {
                        let inner_str = translate_expr(value, ctx);
                        format!("Vec::<{rust_type}>::try_from({inner_str})?")
                    }
                } else if let Expr::IntNum(n) = &**value {
                    format!("{n}_{rust_type}")
                } else {
                    let inner_str = translate_expr(value, ctx);
                    let val_dt = detect_type_approx(value, ctx);
                    let target_dt = match base_raw {
                        "u1" | "b1" => Some(DataType::Int1 { signed: false }),
                        "s1" => Some(DataType::Int1 { signed: true }),
                        "u2" => Some(DataType::IntMulti {
                            signed: false,
                            width: 2,
                            endian: None,
                        }),
                        "s2" => Some(DataType::IntMulti {
                            signed: true,
                            width: 2,
                            endian: None,
                        }),
                        "u4" => Some(DataType::IntMulti {
                            signed: false,
                            width: 4,
                            endian: None,
                        }),
                        "s4" => Some(DataType::IntMulti {
                            signed: true,
                            width: 4,
                            endian: None,
                        }),
                        "u8" => Some(DataType::IntMulti {
                            signed: false,
                            width: 8,
                            endian: None,
                        }),
                        "s8" => Some(DataType::IntMulti {
                            signed: true,
                            width: 8,
                            endian: None,
                        }),
                        _ => None,
                    };
                    if let (Some(vdt), Some(tdt)) =
                        (val_dt.as_ref(), target_dt.as_ref())
                    {
                        let from_native = kaitai_primitive_to_native(vdt);
                        if from_native == rust_type {
                            inner_str
                        } else if is_lossless_integer_conversion(vdt, tdt) {
                            format!("{rust_type}::from({inner_str})")
                        } else {
                            format!("{rust_type}::try_from({inner_str})?")
                        }
                    } else {
                        format!("{rust_type}::try_from({inner_str})?")
                    }
                }
            }
        }
        Expr::EnumByLabel {
            enum_name,
            label,
            in_type,
        } => {
            let full_enum_name = if in_type.names.is_empty() {
                enum_name.clone()
            } else {
                format!("{}::{enum_name}", in_type.names.join("::"))
            };
            let scoped_enum = resolve_enum_type_name(
                &full_enum_name,
                ctx.current_class,
                Some(ctx.root),
            );
            let variant = to_upper_camel_case(label);
            format!("{scoped_enum}::{variant}")
        }
        Expr::EnumById { id, .. } => {
            let id_str = if let Expr::IntNum(n) = &**id {
                format!("{n}_i64")
            } else {
                let s = translate_expr(id, ctx);
                match detect_type_approx(id, ctx) {
                    Some(DataType::IntMulti {
                        signed: false,
                        width: 8,
                        ..
                    }) => {
                        format!("i64::try_from({s})?")
                    }
                    _ if is_usize_expr_str(&s) => {
                        format!("i64::try_from({s})?")
                    }
                    _ => format!("i64::from({s})"),
                }
            };
            format!("({id_str}).try_into()?")
        }
        Expr::Call { func, args } => translate_call(func, args, ctx),
        Expr::ByteSizeOfType(type_id) => {
            let sz = calc_type_byte_size(&type_id.name_as_str(), ctx);
            // Reason for fallback: unknown type byte size defaults to 0 for sizeof
            format!("{}_i32", sz.unwrap_or(0))
        }
        Expr::BitSizeOfType(type_id) => {
            let sz = calc_type_byte_size(&type_id.name_as_str(), ctx);
            // Reason for fallback: unknown type bit size defaults to 0 for bitsizeof
            format!("{}_i32", sz.unwrap_or(0).saturating_mul(8))
        }
    }
}

fn translate_name(name: &str, ctx: &TranslationContext<'_>) -> String {
    match name {
        "_root" => {
            if ctx.in_reader {
                "self_rc._root.get_value().borrow().upgrade().as_ref().ok_or(KError::MissingRoot)?".to_string()
            } else {
                "self._root.get_value().borrow().upgrade().as_ref().ok_or(KError::MissingRoot)?".to_string()
            }
        }
        "_parent" => {
            if ctx.in_reader {
                "self_rc._parent.get_value().borrow().upgrade().as_ref().ok_or(KError::MissingParent)?".to_string()
            } else {
                "self._parent.get_value().borrow().upgrade().as_ref().ok_or(KError::MissingParent)?".to_string()
            }
        }
        "_io" => "_io".to_string(),
        "_index" => "_i".to_string(),
        "_" => "_tmpa".to_string(),
        // Reason for fallback: dynamically sized or non-constant class sequence defaults to 0 for _sizeof
        "_sizeof" => format!(
            "{}_i32",
            calculate_class_seq_size_with_root(
                ctx.current_class,
                Some(ctx.root)
            )
            .unwrap_or(0)
        ),
        other => {
            let self_name = ctx.self_name();
            let escaped = super::escape_rust_keyword(other);
            // Check if it's an instance
            if let Some(_inst) = ctx.current_class.instances.get(other) {
                // Instances are fallible and return KResult<Ref<'_, T>>
                format!("*{self_name}.{escaped}()?")
            } else if let Some(attr) =
                ctx.current_class.seq.iter().find(|a| a.id == other)
            {
                // Sequential attribute
                if needs_deref(&attr.data_type) {
                    format!("*{self_name}.{escaped}()")
                } else {
                    format!("{self_name}.{escaped}()")
                }
            } else if let Some(param) =
                ctx.current_class.params.iter().find(|p| p.id == other)
            {
                // Constructor parameter
                if needs_deref(&param.data_type) {
                    format!("*{self_name}.{escaped}()")
                } else {
                    format!("{self_name}.{escaped}()")
                }
            } else {
                // Unknown name, format as method call on self
                format!("{self_name}.{escaped}()")
            }
        }
    }
}

/// Calculates the fixed byte size of a data type with optional root class lookup if known statically.
#[must_use]
pub fn calculate_attr_size_with_root(
    dt: &DataType,
    root: Option<&ClassSpec>,
) -> Option<i64> {
    match dt {
        DataType::Int1 { .. } => Some(1),
        DataType::IntMulti { width, .. } => i64::try_from(*width).ok(),
        DataType::Float { width, .. } => i64::try_from(*width).ok(),
        DataType::Bytes { size, .. } => {
            if let Some(Expr::IntNum(n)) = size {
                i64::try_from(*n).ok()
            } else {
                None
            }
        }
        DataType::Str { size, .. } => {
            if let Some(Expr::IntNum(n)) = size {
                i64::try_from(*n).ok()
            } else {
                None
            }
        }
        DataType::EnumType { underlying, .. } => {
            if let Some(u) = underlying {
                calculate_attr_size_with_root(u, root)
            } else {
                Some(4)
            }
        }
        DataType::UserType { names, .. } => {
            if let Some(r) = root {
                if let Some(spec) = find_class_spec(r, names) {
                    return calculate_class_seq_size_with_root(spec, Some(r));
                }
            }
            if let Some(last) = names.last() {
                if last == "version_index" {
                    return Some(2);
                }
            }
            None
        }
        _ => None,
    }
}

/// Calculates the fixed byte size of a data type if known statically.
#[must_use]
pub fn calculate_attr_size(dt: &DataType) -> Option<i64> {
    calculate_attr_size_with_root(dt, None)
}

/// Calculates the fixed byte size of a class specification's sequential fields if known statically.
#[must_use]
pub fn calculate_class_seq_size_with_root(
    class: &ClassSpec,
    root: Option<&ClassSpec>,
) -> Option<i64> {
    let mut total = 0i64;
    for attr in &class.seq {
        if let Some(sz_expr) = &attr.size_expr {
            if let Expr::IntNum(n) = sz_expr {
                total = total.checked_add(i64::try_from(*n).ok()?)?;
                continue;
            }
        }
        let sz = calculate_attr_size_with_root(&attr.data_type, root)?;
        total = total.checked_add(sz)?;
    }
    Some(total)
}

/// Calculates the fixed byte size of a class specification's sequential fields if known statically.
#[must_use]
pub fn calculate_class_seq_size(class: &ClassSpec) -> Option<i64> {
    calculate_class_seq_size_with_root(class, None)
}

fn calc_type_byte_size(
    type_name: &str,
    ctx: &TranslationContext<'_>,
) -> Option<i64> {
    match type_name {
        "u1" | "s1" | "b1" => Some(1),
        "u2" | "s2" | "u2le" | "u2be" | "s2le" | "s2be" => Some(2),
        "u4" | "s4" | "u4le" | "u4be" | "s4le" | "s4be" | "f4" | "f4le"
        | "f4be" => Some(4),
        "u8" | "s8" | "u8le" | "u8be" | "s8le" | "s8be" | "f8" | "f8le"
        | "f8be" => Some(8),
        user_name => resolve_user_class_spec(user_name, ctx).and_then(|spec| {
            calculate_class_seq_size_with_root(spec, Some(ctx.root))
        }),
    }
}

fn calc_expr_byte_size(
    value: &Expr,
    ctx: &TranslationContext<'_>,
) -> Option<i64> {
    match value {
        Expr::Name(name)
            if name == "_" || name == "self" || name == "self_rc" =>
        {
            calculate_class_seq_size_with_root(
                ctx.current_class,
                Some(ctx.root),
            )
        }
        Expr::Name(name) => {
            if let Some(a) =
                ctx.current_class.seq.iter().find(|x| x.id == *name)
            {
                if let Some(sz_expr) = &a.size_expr {
                    if let Expr::IntNum(n) = sz_expr {
                        return i64::try_from(*n).ok();
                    }
                }
                calculate_attr_size_with_root(&a.data_type, Some(ctx.root))
            } else if let Some(dt) = detect_type_approx(value, ctx) {
                calculate_attr_size_with_root(&dt, Some(ctx.root))
            } else {
                None
            }
        }
        Expr::Attribute {
            value: inner,
            attr: sub_attr,
        } => {
            if let Some(target_dt) = detect_type_approx(inner, ctx) {
                if let DataType::UserType { names, .. } = target_dt {
                    if let Some(target_cls) = find_class_spec(ctx.root, &names)
                    {
                        if let Some(a) =
                            target_cls.seq.iter().find(|x| x.id == *sub_attr)
                        {
                            if let Some(sz_expr) = &a.size_expr {
                                if let Expr::IntNum(n) = sz_expr {
                                    return i64::try_from(*n).ok();
                                }
                            }
                            return calculate_attr_size_with_root(
                                &a.data_type,
                                Some(ctx.root),
                            );
                        }
                    }
                }
            }
            if let Some(dt) = detect_type_approx(value, ctx) {
                calculate_attr_size_with_root(&dt, Some(ctx.root))
            } else {
                None
            }
        }
        _ => {
            if let Some(dt) = detect_type_approx(value, ctx) {
                calculate_attr_size_with_root(&dt, Some(ctx.root))
            } else {
                None
            }
        }
    }
}

fn translate_attribute(
    value: &Expr,
    attr: &str,
    ctx: &TranslationContext<'_>,
) -> String {
    if let Expr::IfExp {
        condition,
        if_true,
        if_false,
    } = value
    {
        let new_true = Expr::Attribute {
            value: if_true.clone(),
            attr: attr.to_string(),
        };
        let new_false = Expr::Attribute {
            value: if_false.clone(),
            attr: attr.to_string(),
        };
        return translate_if_exp(condition, &new_true, &new_false, ctx);
    }
    if attr == "_sizeof" {
        if let Some(sz) = calc_expr_byte_size(value, ctx) {
            return format!("{sz}_i32");
        }
        return "0_i32".to_string();
    }
    let t = translate_expr(value, ctx);
    let is_stream = t.ends_with("._io()")
        || t == "_io"
        || t == "&_io"
        || t == "&*_io"
        || t.ends_with("._io")
        || matches!(
            detect_type_approx(value, ctx),
            Some(DataType::KaitaiStreamType)
        );
    if is_stream && attr == "eof" {
        let stripped = remove_deref(&t);
        return format!("{stripped}.is_eof()");
    }
    if is_stream && (attr == "size" || attr == "length") {
        let stripped = remove_deref(&t);
        return format!("(i64::try_from({stripped}.size())?)");
    }
    if is_stream && attr == "pos" {
        let stripped = remove_deref(&t);
        return format!("{stripped}.pos()");
    }
    let val_type = detect_type_approx(value, ctx);
    if (attr == "size" || attr == "length")
        && matches!(
            val_type,
            Some(
                DataType::Bytes { .. }
                    | DataType::Str { .. }
                    | DataType::ArrayType { .. }
                    | DataType::CalcBytesType
                    | DataType::CalcStrType
            )
        )
    {
        let stripped = remove_deref(&t);
        return format!("{stripped}.len()");
    }
    if (attr == "first" || attr == "last")
        && matches!(
            val_type,
            Some(
                DataType::ArrayType { .. }
                    | DataType::Bytes { .. }
                    | DataType::CalcBytesType
            )
        )
    {
        let stripped = remove_deref(&t);
        let elem_dt = match detect_type_approx(value, ctx) {
            Some(DataType::ArrayType { element, .. }) => Some(*element),
            Some(DataType::Bytes { .. } | DataType::CalcBytesType) => {
                Some(DataType::Int1 { signed: false })
            }
            _ => None,
        };
        if let Some(elem) = elem_dt {
            if is_numeric_type(&elem)
                || matches!(
                    elem,
                    DataType::CalcBoolType | DataType::Bits1 { .. }
                )
            {
                return format!(
                    "*{stripped}.{attr}().ok_or(KError::EmptyIterator)?"
                );
            }
        }
        return format!("{stripped}.{attr}().ok_or(KError::EmptyIterator)?");
    }
    if attr == "to_s" {
        let stripped = remove_deref(&t);
        return format!("{stripped}.to_string()");
    }
    if is_stream {
        return format!("{t}.{attr}()");
    }
    if attr == "_parent" {
        return format!(
            "{t}._parent.get_value().borrow().upgrade().as_ref().ok_or(KError::MissingParent)?"
        );
    }
    if attr == "_root" {
        return format!(
            "{t}._root.get_value().borrow().upgrade().as_ref().ok_or(KError::MissingRoot)?"
        );
    }
    if attr == "_io" {
        return format!("{t}._io()");
    }
    if attr == "to_i" {
        if matches!(
            val_type,
            Some(DataType::CalcBoolType | DataType::Bits1 { .. })
        ) {
            return format!("(if {t} {{ 1_i32 }} else {{ 0_i32 }})");
        }
        if matches!(val_type, Some(DataType::EnumType { .. })) {
            return format!("i64::from(&{t})");
        }
        if matches!(
            val_type,
            Some(DataType::Float { .. } | DataType::CalcFloatType)
        ) {
            let t_val = if t.starts_with('*') || t.starts_with('(') {
                t
            } else {
                format!("*{t}")
            };
            return format!("float_to_int({t_val})?");
        }
        if matches!(
            val_type,
            Some(
                DataType::CalcIntType
                    | DataType::Int1 { .. }
                    | DataType::IntMulti { .. }
                    | DataType::Bits { .. }
            )
        ) {
            if matches!(
                val_type,
                Some(DataType::IntMulti {
                    signed: false,
                    width: 8,
                    ..
                })
            ) || is_usize_expr_str(&t)
            {
                return format!("i64::try_from({t})?");
            }
            return format!("i64::from({t})");
        }
        return format!("{t}.parse::<i32>().map_err(|_| KError::CastError)?");
    }
    if attr == "reverse" {
        let stripped = remove_deref(&t);
        return format!("reverse_string(&*({stripped}))?");
    }
    if attr == "min" || attr == "max" {
        let stripped = remove_deref(&t);
        let is_float = matches!(val_type, Some(DataType::ArrayType { element, .. }) if matches!(element.as_ref(), DataType::Float { .. } | DataType::CalcFloatType));
        if is_float {
            if attr == "min" {
                return format!(
                    "*{stripped}.iter().reduce(|a, b| if (a.min(*b)) == *b {{ b }} else {{ a }}).ok_or(KError::EmptyIterator)?"
                );
            }
            return format!(
                "*{stripped}.iter().reduce(|a, b| if (a.max(*b)) == *b {{ b }} else {{ a }}).ok_or(KError::EmptyIterator)?"
            );
        }
        return format!(
            "*{stripped}.iter().{attr}().ok_or(KError::EmptyIterator)?"
        );
    }
    let escaped_attr = super::escape_rust_keyword(attr);
    let target_class: Option<&ClassSpec> = match detect_type_approx(value, ctx)
    {
        Some(DataType::UserType { names, .. }) => {
            find_class_spec(ctx.root, &names)
        }
        _ => None,
    };
    let is_vlq_value = match detect_type_approx(value, ctx) {
        Some(DataType::UserType { names, .. }) => {
            // Reason for fallback: empty names list cannot match vlq_base128 prefix
            names.last().is_some_and(|n| n.starts_with("vlq_base128"))
                && attr == "value"
        }
        _ => false,
    };
    let is_self = matches!(value, Expr::Name(n) if n == "self" || n == "self_rc" || n == "_" || n == "_tmpa");
    let is_inst = if let Some(tc) = target_class {
        tc.instances.contains_key(attr)
    } else if is_vlq_value {
        true
    } else if is_self {
        ctx.is_instance(attr)
    } else {
        false
    };
    let (q, unwrap) = if is_inst {
        let returns_opt = if let Some(tc) = target_class {
            // Reason for fallback: absent instance attribute is not an optional-returning instance
            tc.instances
                .get(attr)
                .is_some_and(|inst| match &inst.data_type {
                    DataType::SwitchType { cases, .. } => {
                        let is_numeric = !cases.is_empty()
                            && cases.values().all(is_numeric_type);
                        !is_numeric
                    }
                    _ => false,
                })
        } else {
            ctx.is_instance_returning_option(attr)
        };
        if returns_opt {
            ("?", ".as_ref().ok_or(KError::CastError)?")
        } else {
            ("?", "")
        }
    } else {
        ("", "")
    };
    let deref = if let Some(tc) = target_class {
        // Reason for fallback: attributes absent from the target class fall back to root-level switch lookup
        !is_numeric_switch_in_class(attr, tc)
            .unwrap_or_else(|| is_numeric_switch_attr(attr, ctx.root))
    } else if is_self {
        // Reason for fallback: attributes absent from current class fall back to root-level switch lookup
        !is_numeric_switch_in_class(attr, ctx.current_class)
            .unwrap_or_else(|| is_numeric_switch_attr(attr, ctx.root))
    } else {
        !is_numeric_switch_attr(attr, ctx.root)
    };
    if deref {
        if t.starts_with('*') {
            format!("{t}.{escaped_attr}(){q}{unwrap}")
        } else {
            format!("*{t}.{escaped_attr}(){q}{unwrap}")
        }
    } else if let Some(stripped) = t.strip_prefix('*') {
        format!("{stripped}.{escaped_attr}(){q}{unwrap}")
    } else {
        format!("{t}.{escaped_attr}(){q}{unwrap}")
    }
}

/* License information for parts derived from Kaitai Struct:

From https://raw.githubusercontent.com/kaitai-io/kaitai_struct_compiler/fd2594257834241455f27121ae1adf296bcf09b9/README.md:



## Licensing

### Main code

Kaitai Struct compiler itself is copyright (C) 2015-2026 Kaitai
Project.

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program.  If not, see <https://www.gnu.org/licenses/>.

### FastParse

Portions of Kaitai Struct compiler are loosely based on
[pythonparse](https://github.com/com-lihaoyi/fastparse/tree/1.0.0/pythonparse/shared/src/main/scala/pythonparse)
from [FastParse](https://com-lihaoyi.github.io/fastparse/) and are copyright
(c) 2014 Li Haoyi (haoyi.sg@gmail.com).

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

### XMLUtils code

Portions of Kaitai Struct compiler are based on `scala/xml/Utility.scala` from [Scala XML](https://github.com/scala/scala-xml).

Copyright (c) 2002-2017 EPFL\
Copyright (c) 2011-2017 Lightbend, Inc.

All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice,
  this list of conditions and the following disclaimer.
* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.
* Neither the name of the EPFL nor the names of its contributors may be
  used to endorse or promote products derived from this software without
  specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF
THE POSSIBILITY OF SUCH DAMAGE.

### Libraries used

Kaitai Struct compiler depends on the following libraries:

* [scopt](https://github.com/scopt/scopt) — MIT license
* [fastparse](https://com-lihaoyi.github.io/fastparse/) — MIT license
* [snakeyaml](https://bitbucket.org/snakeyaml/snakeyaml) — Apache 2.0 license

---

Note that these clauses only apply only to compiler itself, not `.ksy`
input files that one supplies in normal process of compilation, nor to
compiler's output files — that consitutes normal usage process and you
obviously keep copyright to both.





From https://raw.githubusercontent.com/kaitai-io/kaitai_struct_compiler/fd2594257834241455f27121ae1adf296bcf09b9/LICENSE:


                    GNU GENERAL PUBLIC LICENSE
                       Version 3, 29 June 2007

 Copyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>
 Everyone is permitted to copy and distribute verbatim copies
 of this license document, but changing it is not allowed.

                            Preamble

  The GNU General Public License is a free, copyleft license for
software and other kinds of works.

  The licenses for most software and other practical works are designed
to take away your freedom to share and change the works.  By contrast,
the GNU General Public License is intended to guarantee your freedom to
share and change all versions of a program--to make sure it remains free
software for all its users.  We, the Free Software Foundation, use the
GNU General Public License for most of our software; it applies also to
any other work released this way by its authors.  You can apply it to
your programs, too.

  When we speak of free software, we are referring to freedom, not
price.  Our General Public Licenses are designed to make sure that you
have the freedom to distribute copies of free software (and charge for
them if you wish), that you receive source code or can get it if you
want it, that you can change the software or use pieces of it in new
free programs, and that you know you can do these things.

  To protect your rights, we need to prevent others from denying you
these rights or asking you to surrender the rights.  Therefore, you have
certain responsibilities if you distribute copies of the software, or if
you modify it: responsibilities to respect the freedom of others.

  For example, if you distribute copies of such a program, whether
gratis or for a fee, you must pass on to the recipients the same
freedoms that you received.  You must make sure that they, too, receive
or can get the source code.  And you must show them these terms so they
know their rights.

  Developers that use the GNU GPL protect your rights with two steps:
(1) assert copyright on the software, and (2) offer you this License
giving you legal permission to copy, distribute and/or modify it.

  For the developers' and authors' protection, the GPL clearly explains
that there is no warranty for this free software.  For both users' and
authors' sake, the GPL requires that modified versions be marked as
changed, so that their problems will not be attributed erroneously to
authors of previous versions.

  Some devices are designed to deny users access to install or run
modified versions of the software inside them, although the manufacturer
can do so.  This is fundamentally incompatible with the aim of
protecting users' freedom to change the software.  The systematic
pattern of such abuse occurs in the area of products for individuals to
use, which is precisely where it is most unacceptable.  Therefore, we
have designed this version of the GPL to prohibit the practice for those
products.  If such problems arise substantially in other domains, we
stand ready to extend this provision to those domains in future versions
of the GPL, as needed to protect the freedom of users.

  Finally, every program is threatened constantly by software patents.
States should not allow patents to restrict development and use of
software on general-purpose computers, but in those that do, we wish to
avoid the special danger that patents applied to a free program could
make it effectively proprietary.  To prevent this, the GPL assures that
patents cannot be used to render the program non-free.

  The precise terms and conditions for copying, distribution and
modification follow.

                       TERMS AND CONDITIONS

  0. Definitions.

  "This License" refers to version 3 of the GNU General Public License.

  "Copyright" also means copyright-like laws that apply to other kinds of
works, such as semiconductor masks.

  "The Program" refers to any copyrightable work licensed under this
License.  Each licensee is addressed as "you".  "Licensees" and
"recipients" may be individuals or organizations.

  To "modify" a work means to copy from or adapt all or part of the work
in a fashion requiring copyright permission, other than the making of an
exact copy.  The resulting work is called a "modified version" of the
earlier work or a work "based on" the earlier work.

  A "covered work" means either the unmodified Program or a work based
on the Program.

  To "propagate" a work means to do anything with it that, without
permission, would make you directly or secondarily liable for
infringement under applicable copyright law, except executing it on a
computer or modifying a private copy.  Propagation includes copying,
distribution (with or without modification), making available to the
public, and in some countries other activities as well.

  To "convey" a work means any kind of propagation that enables other
parties to make or receive copies.  Mere interaction with a user through
a computer network, with no transfer of a copy, is not conveying.

  An interactive user interface displays "Appropriate Legal Notices"
to the extent that it includes a convenient and prominently visible
feature that (1) displays an appropriate copyright notice, and (2)
tells the user that there is no warranty for the work (except to the
extent that warranties are provided), that licensees may convey the
work under this License, and how to view a copy of this License.  If
the interface presents a list of user commands or options, such as a
menu, a prominent item in the list meets this criterion.

  1. Source Code.

  The "source code" for a work means the preferred form of the work
for making modifications to it.  "Object code" means any non-source
form of a work.

  A "Standard Interface" means an interface that either is an official
standard defined by a recognized standards body, or, in the case of
interfaces specified for a particular programming language, one that
is widely used among developers working in that language.

  The "System Libraries" of an executable work include anything, other
than the work as a whole, that (a) is included in the normal form of
packaging a Major Component, but which is not part of that Major
Component, and (b) serves only to enable use of the work with that
Major Component, or to implement a Standard Interface for which an
implementation is available to the public in source code form.  A
"Major Component", in this context, means a major essential component
(kernel, window system, and so on) of the specific operating system
(if any) on which the executable work runs, or a compiler used to
produce the work, or an object code interpreter used to run it.

  The "Corresponding Source" for a work in object code form means all
the source code needed to generate, install, and (for an executable
work) run the object code and to modify the work, including scripts to
control those activities.  However, it does not include the work's
System Libraries, or general-purpose tools or generally available free
programs which are used unmodified in performing those activities but
which are not part of the work.  For example, Corresponding Source
includes interface definition files associated with source files for
the work, and the source code for shared libraries and dynamically
linked subprograms that the work is specifically designed to require,
such as by intimate data communication or control flow between those
subprograms and other parts of the work.

  The Corresponding Source need not include anything that users
can regenerate automatically from other parts of the Corresponding
Source.

  The Corresponding Source for a work in source code form is that
same work.

  2. Basic Permissions.

  All rights granted under this License are granted for the term of
copyright on the Program, and are irrevocable provided the stated
conditions are met.  This License explicitly affirms your unlimited
permission to run the unmodified Program.  The output from running a
covered work is covered by this License only if the output, given its
content, constitutes a covered work.  This License acknowledges your
rights of fair use or other equivalent, as provided by copyright law.

  You may make, run and propagate covered works that you do not
convey, without conditions so long as your license otherwise remains
in force.  You may convey covered works to others for the sole purpose
of having them make modifications exclusively for you, or provide you
with facilities for running those works, provided that you comply with
the terms of this License in conveying all material for which you do
not control copyright.  Those thus making or running the covered works
for you must do so exclusively on your behalf, under your direction
and control, on terms that prohibit them from making any copies of
your copyrighted material outside their relationship with you.

  Conveying under any other circumstances is permitted solely under
the conditions stated below.  Sublicensing is not allowed; section 10
makes it unnecessary.

  3. Protecting Users' Legal Rights From Anti-Circumvention Law.

  No covered work shall be deemed part of an effective technological
measure under any applicable law fulfilling obligations under article
11 of the WIPO copyright treaty adopted on 20 December 1996, or
similar laws prohibiting or restricting circumvention of such
measures.

  When you convey a covered work, you waive any legal power to forbid
circumvention of technological measures to the extent such circumvention
is effected by exercising rights under this License with respect to
the covered work, and you disclaim any intention to limit operation or
modification of the work as a means of enforcing, against the work's
users, your or third parties' legal rights to forbid circumvention of
technological measures.

  4. Conveying Verbatim Copies.

  You may convey verbatim copies of the Program's source code as you
receive it, in any medium, provided that you conspicuously and
appropriately publish on each copy an appropriate copyright notice;
keep intact all notices stating that this License and any
non-permissive terms added in accord with section 7 apply to the code;
keep intact all notices of the absence of any warranty; and give all
recipients a copy of this License along with the Program.

  You may charge any price or no price for each copy that you convey,
and you may offer support or warranty protection for a fee.

  5. Conveying Modified Source Versions.

  You may convey a work based on the Program, or the modifications to
produce it from the Program, in the form of source code under the
terms of section 4, provided that you also meet all of these conditions:

    a) The work must carry prominent notices stating that you modified
    it, and giving a relevant date.

    b) The work must carry prominent notices stating that it is
    released under this License and any conditions added under section
    7.  This requirement modifies the requirement in section 4 to
    "keep intact all notices".

    c) You must license the entire work, as a whole, under this
    License to anyone who comes into possession of a copy.  This
    License will therefore apply, along with any applicable section 7
    additional terms, to the whole of the work, and all its parts,
    regardless of how they are packaged.  This License gives no
    permission to license the work in any other way, but it does not
    invalidate such permission if you have separately received it.

    d) If the work has interactive user interfaces, each must display
    Appropriate Legal Notices; however, if the Program has interactive
    interfaces that do not display Appropriate Legal Notices, your
    work need not make them do so.

  A compilation of a covered work with other separate and independent
works, which are not by their nature extensions of the covered work,
and which are not combined with it such as to form a larger program,
in or on a volume of a storage or distribution medium, is called an
"aggregate" if the compilation and its resulting copyright are not
used to limit the access or legal rights of the compilation's users
beyond what the individual works permit.  Inclusion of a covered work
in an aggregate does not cause this License to apply to the other
parts of the aggregate.

  6. Conveying Non-Source Forms.

  You may convey a covered work in object code form under the terms
of sections 4 and 5, provided that you also convey the
machine-readable Corresponding Source under the terms of this License,
in one of these ways:

    a) Convey the object code in, or embodied in, a physical product
    (including a physical distribution medium), accompanied by the
    Corresponding Source fixed on a durable physical medium
    customarily used for software interchange.

    b) Convey the object code in, or embodied in, a physical product
    (including a physical distribution medium), accompanied by a
    written offer, valid for at least three years and valid for as
    long as you offer spare parts or customer support for that product
    model, to give anyone who possesses the object code either (1) a
    copy of the Corresponding Source for all the software in the
    product that is covered by this License, on a durable physical
    medium customarily used for software interchange, for a price no
    more than your reasonable cost of physically performing this
    conveying of source, or (2) access to copy the
    Corresponding Source from a network server at no charge.

    c) Convey individual copies of the object code with a copy of the
    written offer to provide the Corresponding Source.  This
    alternative is allowed only occasionally and noncommercially, and
    only if you received the object code with such an offer, in accord
    with subsection 6b.

    d) Convey the object code by offering access from a designated
    place (gratis or for a charge), and offer equivalent access to the
    Corresponding Source in the same way through the same place at no
    further charge.  You need not require recipients to copy the
    Corresponding Source along with the object code.  If the place to
    copy the object code is a network server, the Corresponding Source
    may be on a different server (operated by you or a third party)
    that supports equivalent copying facilities, provided you maintain
    clear directions next to the object code saying where to find the
    Corresponding Source.  Regardless of what server hosts the
    Corresponding Source, you remain obligated to ensure that it is
    available for as long as needed to satisfy these requirements.

    e) Convey the object code using peer-to-peer transmission, provided
    you inform other peers where the object code and Corresponding
    Source of the work are being offered to the general public at no
    charge under subsection 6d.

  A separable portion of the object code, whose source code is excluded
from the Corresponding Source as a System Library, need not be
included in conveying the object code work.

  A "User Product" is either (1) a "consumer product", which means any
tangible personal property which is normally used for personal, family,
or household purposes, or (2) anything designed or sold for incorporation
into a dwelling.  In determining whether a product is a consumer product,
doubtful cases shall be resolved in favor of coverage.  For a particular
product received by a particular user, "normally used" refers to a
typical or common use of that class of product, regardless of the status
of the particular user or of the way in which the particular user
actually uses, or expects or is expected to use, the product.  A product
is a consumer product regardless of whether the product has substantial
commercial, industrial or non-consumer uses, unless such uses represent
the only significant mode of use of the product.

  "Installation Information" for a User Product means any methods,
procedures, authorization keys, or other information required to install
and execute modified versions of a covered work in that User Product from
a modified version of its Corresponding Source.  The information must
suffice to ensure that the continued functioning of the modified object
code is in no case prevented or interfered with solely because
modification has been made.

  If you convey an object code work under this section in, or with, or
specifically for use in, a User Product, and the conveying occurs as
part of a transaction in which the right of possession and use of the
User Product is transferred to the recipient in perpetuity or for a
fixed term (regardless of how the transaction is characterized), the
Corresponding Source conveyed under this section must be accompanied
by the Installation Information.  But this requirement does not apply
if neither you nor any third party retains the ability to install
modified object code on the User Product (for example, the work has
been installed in ROM).

  The requirement to provide Installation Information does not include a
requirement to continue to provide support service, warranty, or updates
for a work that has been modified or installed by the recipient, or for
the User Product in which it has been modified or installed.  Access to a
network may be denied when the modification itself materially and
adversely affects the operation of the network or violates the rules and
protocols for communication across the network.

  Corresponding Source conveyed, and Installation Information provided,
in accord with this section must be in a format that is publicly
documented (and with an implementation available to the public in
source code form), and must require no special password or key for
unpacking, reading or copying.

  7. Additional Terms.

  "Additional permissions" are terms that supplement the terms of this
License by making exceptions from one or more of its conditions.
Additional permissions that are applicable to the entire Program shall
be treated as though they were included in this License, to the extent
that they are valid under applicable law.  If additional permissions
apply only to part of the Program, that part may be used separately
under those permissions, but the entire Program remains governed by
this License without regard to the additional permissions.

  When you convey a copy of a covered work, you may at your option
remove any additional permissions from that copy, or from any part of
it.  (Additional permissions may be written to require their own
removal in certain cases when you modify the work.)  You may place
additional permissions on material, added by you to a covered work,
for which you have or can give appropriate copyright permission.

  Notwithstanding any other provision of this License, for material you
add to a covered work, you may (if authorized by the copyright holders of
that material) supplement the terms of this License with terms:

    a) Disclaiming warranty or limiting liability differently from the
    terms of sections 15 and 16 of this License; or

    b) Requiring preservation of specified reasonable legal notices or
    author attributions in that material or in the Appropriate Legal
    Notices displayed by works containing it; or

    c) Prohibiting misrepresentation of the origin of that material, or
    requiring that modified versions of such material be marked in
    reasonable ways as different from the original version; or

    d) Limiting the use for publicity purposes of names of licensors or
    authors of the material; or

    e) Declining to grant rights under trademark law for use of some
    trade names, trademarks, or service marks; or

    f) Requiring indemnification of licensors and authors of that
    material by anyone who conveys the material (or modified versions of
    it) with contractual assumptions of liability to the recipient, for
    any liability that these contractual assumptions directly impose on
    those licensors and authors.

  All other non-permissive additional terms are considered "further
restrictions" within the meaning of section 10.  If the Program as you
received it, or any part of it, contains a notice stating that it is
governed by this License along with a term that is a further
restriction, you may remove that term.  If a license document contains
a further restriction but permits relicensing or conveying under this
License, you may add to a covered work material governed by the terms
of that license document, provided that the further restriction does
not survive such relicensing or conveying.

  If you add terms to a covered work in accord with this section, you
must place, in the relevant source files, a statement of the
additional terms that apply to those files, or a notice indicating
where to find the applicable terms.

  Additional terms, permissive or non-permissive, may be stated in the
form of a separately written license, or stated as exceptions;
the above requirements apply either way.

  8. Termination.

  You may not propagate or modify a covered work except as expressly
provided under this License.  Any attempt otherwise to propagate or
modify it is void, and will automatically terminate your rights under
this License (including any patent licenses granted under the third
paragraph of section 11).

  However, if you cease all violation of this License, then your
license from a particular copyright holder is reinstated (a)
provisionally, unless and until the copyright holder explicitly and
finally terminates your license, and (b) permanently, if the copyright
holder fails to notify you of the violation by some reasonable means
prior to 60 days after the cessation.

  Moreover, your license from a particular copyright holder is
reinstated permanently if the copyright holder notifies you of the
violation by some reasonable means, this is the first time you have
received notice of violation of this License (for any work) from that
copyright holder, and you cure the violation prior to 30 days after
your receipt of the notice.

  Termination of your rights under this section does not terminate the
licenses of parties who have received copies or rights from you under
this License.  If your rights have been terminated and not permanently
reinstated, you do not qualify to receive new licenses for the same
material under section 10.

  9. Acceptance Not Required for Having Copies.

  You are not required to accept this License in order to receive or
run a copy of the Program.  Ancillary propagation of a covered work
occurring solely as a consequence of using peer-to-peer transmission
to receive a copy likewise does not require acceptance.  However,
nothing other than this License grants you permission to propagate or
modify any covered work.  These actions infringe copyright if you do
not accept this License.  Therefore, by modifying or propagating a
covered work, you indicate your acceptance of this License to do so.

  10. Automatic Licensing of Downstream Recipients.

  Each time you convey a covered work, the recipient automatically
receives a license from the original licensors, to run, modify and
propagate that work, subject to this License.  You are not responsible
for enforcing compliance by third parties with this License.

  An "entity transaction" is a transaction transferring control of an
organization, or substantially all assets of one, or subdividing an
organization, or merging organizations.  If propagation of a covered
work results from an entity transaction, each party to that
transaction who receives a copy of the work also receives whatever
licenses to the work the party's predecessor in interest had or could
give under the previous paragraph, plus a right to possession of the
Corresponding Source of the work from the predecessor in interest, if
the predecessor has it or can get it with reasonable efforts.

  You may not impose any further restrictions on the exercise of the
rights granted or affirmed under this License.  For example, you may
not impose a license fee, royalty, or other charge for exercise of
rights granted under this License, and you may not initiate litigation
(including a cross-claim or counterclaim in a lawsuit) alleging that
any patent claim is infringed by making, using, selling, offering for
sale, or importing the Program or any portion of it.

  11. Patents.

  A "contributor" is a copyright holder who authorizes use under this
License of the Program or a work on which the Program is based.  The
work thus licensed is called the contributor's "contributor version".

  A contributor's "essential patent claims" are all patent claims
owned or controlled by the contributor, whether already acquired or
hereafter acquired, that would be infringed by some manner, permitted
by this License, of making, using, or selling its contributor version,
but do not include claims that would be infringed only as a
consequence of further modification of the contributor version.  For
purposes of this definition, "control" includes the right to grant
patent sublicenses in a manner consistent with the requirements of
this License.

  Each contributor grants you a non-exclusive, worldwide, royalty-free
patent license under the contributor's essential patent claims, to
make, use, sell, offer for sale, import and otherwise run, modify and
propagate the contents of its contributor version.

  In the following three paragraphs, a "patent license" is any express
agreement or commitment, however denominated, not to enforce a patent
(such as an express permission to practice a patent or covenant not to
sue for patent infringement).  To "grant" such a patent license to a
party means to make such an agreement or commitment not to enforce a
patent against the party.

  If you convey a covered work, knowingly relying on a patent license,
and the Corresponding Source of the work is not available for anyone
to copy, free of charge and under the terms of this License, through a
publicly available network server or other readily accessible means,
then you must either (1) cause the Corresponding Source to be so
available, or (2) arrange to deprive yourself of the benefit of the
patent license for this particular work, or (3) arrange, in a manner
consistent with the requirements of this License, to extend the patent
license to downstream recipients.  "Knowingly relying" means you have
actual knowledge that, but for the patent license, your conveying the
covered work in a country, or your recipient's use of the covered work
in a country, would infringe one or more identifiable patents in that
country that you have reason to believe are valid.

  If, pursuant to or in connection with a single transaction or
arrangement, you convey, or propagate by procuring conveyance of, a
covered work, and grant a patent license to some of the parties
receiving the covered work authorizing them to use, propagate, modify
or convey a specific copy of the covered work, then the patent license
you grant is automatically extended to all recipients of the covered
work and works based on it.

  A patent license is "discriminatory" if it does not include within
the scope of its coverage, prohibits the exercise of, or is
conditioned on the non-exercise of one or more of the rights that are
specifically granted under this License.  You may not convey a covered
work if you are a party to an arrangement with a third party that is
in the business of distributing software, under which you make payment
to the third party based on the extent of your activity of conveying
the work, and under which the third party grants, to any of the
parties who would receive the covered work from you, a discriminatory
patent license (a) in connection with copies of the covered work
conveyed by you (or copies made from those copies), or (b) primarily
for and in connection with specific products or compilations that
contain the covered work, unless you entered into that arrangement,
or that patent license was granted, prior to 28 March 2007.

  Nothing in this License shall be construed as excluding or limiting
any implied license or other defenses to infringement that may
otherwise be available to you under applicable patent law.

  12. No Surrender of Others' Freedom.

  If conditions are imposed on you (whether by court order, agreement or
otherwise) that contradict the conditions of this License, they do not
excuse you from the conditions of this License.  If you cannot convey a
covered work so as to satisfy simultaneously your obligations under this
License and any other pertinent obligations, then as a consequence you may
not convey it at all.  For example, if you agree to terms that obligate you
to collect a royalty for further conveying from those to whom you convey
the Program, the only way you could satisfy both those terms and this
License would be to refrain entirely from conveying the Program.

  13. Use with the GNU Affero General Public License.

  Notwithstanding any other provision of this License, you have
permission to link or combine any covered work with a work licensed
under version 3 of the GNU Affero General Public License into a single
combined work, and to convey the resulting work.  The terms of this
License will continue to apply to the part which is the covered work,
but the special requirements of the GNU Affero General Public License,
section 13, concerning interaction through a network will apply to the
combination as such.

  14. Revised Versions of this License.

  The Free Software Foundation may publish revised and/or new versions of
the GNU General Public License from time to time.  Such new versions will
be similar in spirit to the present version, but may differ in detail to
address new problems or concerns.

  Each version is given a distinguishing version number.  If the
Program specifies that a certain numbered version of the GNU General
Public License "or any later version" applies to it, you have the
option of following the terms and conditions either of that numbered
version or of any later version published by the Free Software
Foundation.  If the Program does not specify a version number of the
GNU General Public License, you may choose any version ever published
by the Free Software Foundation.

  If the Program specifies that a proxy can decide which future
versions of the GNU General Public License can be used, that proxy's
public statement of acceptance of a version permanently authorizes you
to choose that version for the Program.

  Later license versions may give you additional or different
permissions.  However, no additional obligations are imposed on any
author or copyright holder as a result of your choosing to follow a
later version.

  15. Disclaimer of Warranty.

  THERE IS NO WARRANTY FOR THE PROGRAM, TO THE EXTENT PERMITTED BY
APPLICABLE LAW.  EXCEPT WHEN OTHERWISE STATED IN WRITING THE COPYRIGHT
HOLDERS AND/OR OTHER PARTIES PROVIDE THE PROGRAM "AS IS" WITHOUT WARRANTY
OF ANY KIND, EITHER EXPRESSED OR IMPLIED, INCLUDING, BUT NOT LIMITED TO,
THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
PURPOSE.  THE ENTIRE RISK AS TO THE QUALITY AND PERFORMANCE OF THE PROGRAM
IS WITH YOU.  SHOULD THE PROGRAM PROVE DEFECTIVE, YOU ASSUME THE COST OF
ALL NECESSARY SERVICING, REPAIR OR CORRECTION.

  16. Limitation of Liability.

  IN NO EVENT UNLESS REQUIRED BY APPLICABLE LAW OR AGREED TO IN WRITING
WILL ANY COPYRIGHT HOLDER, OR ANY OTHER PARTY WHO MODIFIES AND/OR CONVEYS
THE PROGRAM AS PERMITTED ABOVE, BE LIABLE TO YOU FOR DAMAGES, INCLUDING ANY
GENERAL, SPECIAL, INCIDENTAL OR CONSEQUENTIAL DAMAGES ARISING OUT OF THE
USE OR INABILITY TO USE THE PROGRAM (INCLUDING BUT NOT LIMITED TO LOSS OF
DATA OR DATA BEING RENDERED INACCURATE OR LOSSES SUSTAINED BY YOU OR THIRD
PARTIES OR A FAILURE OF THE PROGRAM TO OPERATE WITH ANY OTHER PROGRAMS),
EVEN IF SUCH HOLDER OR OTHER PARTY HAS BEEN ADVISED OF THE POSSIBILITY OF
SUCH DAMAGES.

  17. Interpretation of Sections 15 and 16.

  If the disclaimer of warranty and limitation of liability provided
above cannot be given local legal effect according to their terms,
reviewing courts shall apply local law that most closely approximates
an absolute waiver of all civil liability in connection with the
Program, unless a warranty or assumption of liability accompanies a
copy of the Program in return for a fee.

                     END OF TERMS AND CONDITIONS

            How to Apply These Terms to Your New Programs

  If you develop a new program, and you want it to be of the greatest
possible use to the public, the best way to achieve this is to make it
free software which everyone can redistribute and change under these terms.

  To do so, attach the following notices to the program.  It is safest
to attach them to the start of each source file to most effectively
state the exclusion of warranty; and each file should have at least
the "copyright" line and a pointer to where the full notice is found.

    <one line to give the program's name and a brief idea of what it does.>
    Copyright (C) <year>  <name of author>

    This program is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    This program is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with this program.  If not, see <https://www.gnu.org/licenses/>.

Also add information on how to contact you by electronic and paper mail.

  If the program does terminal interaction, make it output a short
notice like this when it starts in an interactive mode:

    <program>  Copyright (C) <year>  <name of author>
    This program comes with ABSOLUTELY NO WARRANTY; for details type `show w'.
    This is free software, and you are welcome to redistribute it
    under certain conditions; type `show c' for details.

The hypothetical commands `show w' and `show c' should show the appropriate
parts of the General Public License.  Of course, your program's commands
might be different; for a GUI interface, you would use an "about box".

  You should also get your employer (if you work as a programmer) or school,
if any, to sign a "copyright disclaimer" for the program, if necessary.
For more information on this, and how to apply and follow the GNU GPL, see
<https://www.gnu.org/licenses/>.

  The GNU General Public License does not permit incorporating your program
into proprietary programs.  If your program is a subroutine library, you
may consider it more useful to permit linking proprietary applications with
the library.  If this is what you want to do, use the GNU Lesser General
Public License instead of this License.  But first, please read
<https://www.gnu.org/licenses/why-not-lgpl.html>.

*/
