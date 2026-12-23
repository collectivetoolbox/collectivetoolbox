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

//! Type and schema resolver converting parsed YAML specs into resolved class trees.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use indexmap::IndexMap;

use super::hierarchy::{
    ClassSpec, EndianSwitch, ResolvedAttr, ResolvedEnum, ResolvedInstance,
    ResolvedParam, ResolvedValidation, ValidationRule,
};
use super::imports::SpecRegistry;
use super::types::{BitEndianness, DataType, Endianness, RepeatMode};
use crate::expr::{BoolOp, CmpOp, Expr, Operator, UnaryOp, parse_expr};
use crate::spec::{
    AttrSpec, ContentsSpec, EndianSpec, EnumValueSpec, InstanceSpec, KsyFile,
    TypeSpec, ValidationSpec, ValueOrExpr,
};

#[path = "resolver/attr_and_instance.rs"]
mod attr_and_instance;
#[path = "resolver/expr_types.rs"]
mod expr_types;

use attr_and_instance::*;
use expr_types::*;

fn java_string_hash(s: &str) -> u32 {
    let mut h: u32 = 0;
    for b in s.bytes() {
        h = h.wrapping_mul(31).wrapping_add(u32::from(b));
    }
    h
}

fn value_or_expr_to_expr(ve: &ValueOrExpr) -> Result<Expr> {
    match ve {
        ValueOrExpr::Expr(s) => parse_expr(s),
        ValueOrExpr::Int(i) => Ok(Expr::IntNum(*i)),
        ValueOrExpr::Float(f) => Ok(Expr::FloatNum(*f)),
        ValueOrExpr::Bool(b) => Ok(Expr::Bool(*b)),
    }
}

fn resolve_validation(
    attr_id: &str,
    attr: &AttrSpec,
    src_path: &str,
) -> Result<Option<ResolvedValidation>> {
    if let Some(contents) = &attr.contents {
        let bytes: Vec<Expr> = match contents {
            ContentsSpec::Text(s) => {
                s.bytes().map(|b| Expr::IntNum(i128::from(b))).collect()
            }
            ContentsSpec::Sequence(seq) => {
                let mut v = Vec::new();
                for item in seq {
                    if let Some(n) = item.as_i64() {
                        v.push(Expr::IntNum(i128::from(n)));
                    } else if let Some(s) = item.as_str() {
                        for b in s.bytes() {
                            v.push(Expr::IntNum(i128::from(b)));
                        }
                    }
                }
                v
            }
        };
        return Ok(Some(ResolvedValidation {
            rule: ValidationRule::Eq(Expr::List(bytes)),
            src_path: src_path.to_string(),
        }));
    }

    if let Some(valid_spec) = &attr.valid {
        let rule = match valid_spec {
            ValidationSpec::Simple(val_or_expr) => {
                let expr = value_or_expr_to_expr(val_or_expr)?;
                ValidationRule::Eq(expr)
            }
            ValidationSpec::Detailed(d) => {
                if let Some(eq_val) = &d.eq {
                    let expr = value_or_expr_to_expr(eq_val)?;
                    ValidationRule::Eq(expr)
                } else if let (Some(min_val), Some(max_val)) = (&d.min, &d.max)
                {
                    let min_expr = value_or_expr_to_expr(min_val)?;
                    let max_expr = value_or_expr_to_expr(max_val)?;
                    ValidationRule::Range(min_expr, max_expr)
                } else if let Some(min_val) = &d.min {
                    let min_expr = value_or_expr_to_expr(min_val)?;
                    ValidationRule::Min(min_expr)
                } else if let Some(max_val) = &d.max {
                    let max_expr = value_or_expr_to_expr(max_val)?;
                    ValidationRule::Max(max_expr)
                } else if let Some(any_of) = &d.any_of {
                    let exprs = any_of
                        .iter()
                        .map(value_or_expr_to_expr)
                        .collect::<Result<Vec<_>>>()?;
                    ValidationRule::AnyOf(exprs)
                } else if d.in_enum == Some(true) {
                    ValidationRule::InEnum
                } else if let Some(expr_str) = &d.expr {
                    let expr = parse_expr(expr_str)?;
                    ValidationRule::Expr(expr)
                } else {
                    bail!("Unsupported detailed validation spec on {attr_id}");
                }
            }
        };
        return Ok(Some(ResolvedValidation {
            rule,
            src_path: src_path.to_string(),
        }));
    }

    Ok(None)
}

/// Resolves a parsed `.ksy` file into a `ClassSpec` tree.
///
/// # Errors
/// Returns an error if types or expressions in the specification cannot be resolved.
pub fn resolve_ksy(
    top_id: &str,
    ksy: &KsyFile,
    registry: Option<&SpecRegistry>,
) -> Result<ClassSpec> {
    let top_name = vec![top_id.to_string()];
    let top_name_slice: &[String] = &top_name;
    let scopes = [(top_name_slice, ksy)];
    let mut root_spec = resolve_class_spec(
        &top_name, None, &top_name, ksy, registry, None, &scopes,
    )?;
    markup_parent_types(&mut root_spec);
    update_instance_types(&mut root_spec);

    let mut all_ext = Vec::new();
    collect_all_external_types_rec(&root_spec, &mut all_ext);
    if let Some(meta) = &ksy.meta {
        for imp in &meta.imports {
            // Reason for fallback: import string without slash separator is used as its own stem
            let stem = imp
                .trim_start_matches('/')
                .split('/')
                .next_back()
                .unwrap_or(imp)
                .to_string();
            let ext = vec![stem];
            if !all_ext.contains(&ext) {
                all_ext.push(ext);
            }
        }
    }
    root_spec.external_types = all_ext;

    root_spec.external_types.sort_by(|a, b| {
        let ha = java_string_hash(&a.join("::"));
        let hb = java_string_hash(&b.join("::"));
        ha.cmp(&hb).then_with(|| a.cmp(b))
    });

    if let Some(reg) = registry {
        for imp in &root_spec.meta_imports {
            // Reason for fallback: import without slash delimiter uses full import name as stem
            let stem = imp
                .trim_start_matches('/')
                .split('/')
                .next_back()
                .unwrap_or(imp);
            if let Some(imported_ksy) = reg.get(stem) {
                let imp_name = vec![stem.to_string()];
                let imp_slice: &[String] = &imp_name;
                let imp_scopes = [(imp_slice, imported_ksy)];
                if let Ok(imported_spec) = resolve_class_spec(
                    &imp_name,
                    None,
                    &imp_name,
                    imported_ksy,
                    Some(reg),
                    None,
                    &imp_scopes,
                ) {
                    root_spec
                        .imported_classes
                        .insert(stem.to_string(), imported_spec);
                }
            }
        }
    }

    Ok(root_spec)
}

fn collect_all_external_types_rec(
    class: &ClassSpec,
    out: &mut Vec<Vec<String>>,
) {
    for ext in &class.external_types {
        if !out.contains(ext) {
            out.push(ext.clone());
        }
    }
    for attr in &class.seq {
        collect_external_from_dt(&attr.data_type, out);
    }
    for inst in class.instances.values() {
        collect_external_from_dt(&inst.data_type, out);
    }
    for sub in class.subclasses.values() {
        collect_all_external_types_rec(sub, out);
    }
}

fn collect_external_from_dt(dt: &DataType, out: &mut Vec<Vec<String>>) {
    match dt {
        DataType::UserType {
            names, is_external, ..
        } => {
            if *is_external && !out.contains(names) {
                out.push(names.clone());
            }
        }
        DataType::ArrayType { element, .. } => {
            collect_external_from_dt(element, out);
        }
        DataType::SwitchType { cases, .. } => {
            for case_dt in cases.values() {
                collect_external_from_dt(case_dt, out);
            }
        }
        _ => {}
    }
}

fn collect_used_user_types(dt: &DataType, out: &mut Vec<Vec<String>>) {
    match dt {
        DataType::UserType {
            names, is_external, ..
        } => {
            if !*is_external {
                out.push(names.clone());
            }
        }
        DataType::ArrayType { element, .. } => {
            collect_used_user_types(element, out);
        }
        DataType::SwitchType { cases, .. } => {
            for case_dt in cases.values() {
                collect_used_user_types(case_dt, out);
            }
        }
        _ => {}
    }
}

fn find_class_spec_mut<'a>(
    root: &'a mut ClassSpec,
    path: &[String],
) -> Option<&'a mut ClassSpec> {
    if path.is_empty() {
        return None;
    }
    let parts = if path.first() == root.name.first() {
        // Reason for fallback: path matches root class prefix and falls back to empty remainder if exactly matching
        path.split_first().map_or(&[][..], |(_, rest)| rest)
    } else {
        path
    };
    let mut cur = root;
    for part in parts {
        cur = cur.subclasses.get_mut(part)?;
    }
    Some(cur)
}

fn find_class_spec<'a>(
    root: &'a ClassSpec,
    path: &[String],
) -> Option<&'a ClassSpec> {
    if path.is_empty() {
        return None;
    }
    let parts = if path.first() == root.name.first() {
        // Reason for fallback: path matches root class prefix and falls back to empty remainder if exactly matching
        path.split_first().map_or(&[][..], |(_, rest)| rest)
    } else {
        path
    };
    let mut cur = root;
    for part in parts {
        cur = cur.subclasses.get(part)?;
    }
    Some(cur)
}

fn resolve_switch_type(dt: &DataType) -> DataType {
    if let DataType::SwitchType { cases, .. } = dt {
        let non_fallback_cases: Vec<&DataType> = cases
            .iter()
            .filter(|(k, _)| k.as_str() != "_")
            .map(|(_, v)| v)
            .collect();
        let target_cases = if non_fallback_cases.is_empty() {
            cases.values().collect()
        } else {
            non_fallback_cases
        };
        let mut combined: Option<DataType> = None;
        for c in target_cases {
            combined = match combined {
                None => Some(c.clone()),
                Some(prev) => Some(combine_types(&prev, c)),
            };
        }
        // Reason for fallback: switch type with empty cases retains the original switch data type
        combined.unwrap_or_else(|| dt.clone())
    } else {
        dt.clone()
    }
}

fn infer_attr_type_in_class(
    root: &ClassSpec,
    class_name: &[String],
    attr_name: &str,
) -> Option<DataType> {
    let class = find_class_spec(root, class_name)?;
    if let Some(seq_attr) = class.seq.iter().find(|a| a.id == attr_name) {
        return Some(resolve_switch_type(&seq_attr.data_type));
    }
    if let Some(inst) = class.instances.get(attr_name) {
        return Some(resolve_switch_type(&inst.data_type));
    }
    if let Some(p) = class.params.iter().find(|p| p.id == attr_name) {
        return Some(resolve_switch_type(&p.data_type));
    }
    None
}

fn infer_expr_type_with_root(
    expr: &Expr,
    curr_class_name: &[String],
    root: &ClassSpec,
) -> Option<DataType> {
    match expr {
        Expr::EnumByLabel {
            enum_name, in_type, ..
        } => {
            let mut curr_opt = Some(curr_class_name);
            while let Some(cls_name) = curr_opt {
                if let Some(cls) = find_class_spec(root, cls_name) {
                    if cls.enums.contains_key(enum_name) {
                        return Some(DataType::EnumType {
                            owner: cls_name.to_vec(),
                            name: enum_name.clone(),
                            underlying: None,
                        });
                    }
                }
                curr_opt = if cls_name.len() > 1 {
                    cls_name.get(..cls_name.len().saturating_sub(1))
                } else {
                    None
                };
            }
            if root.enums.contains_key(enum_name) {
                return Some(DataType::EnumType {
                    owner: root.name.clone(),
                    name: enum_name.clone(),
                    underlying: None,
                });
            }
            Some(DataType::EnumType {
                owner: in_type.names.clone(),
                name: enum_name.clone(),
                underlying: None,
            })
        }
        Expr::Attribute { value, attr } => {
            if attr == "to_i"
                || attr == "length"
                || attr == "size"
                || attr == "pos"
            {
                return Some(DataType::CalcIntType);
            }
            if attr == "to_s" || attr == "substring" || attr == "reverse" {
                return Some(DataType::CalcStrType);
            }
            if attr == "eof" {
                return Some(DataType::CalcBoolType);
            }
            if let Expr::Name(name) = &**value {
                let target_class_name: Option<Vec<String>> = if name == "_root"
                {
                    let curr = find_class_spec(root, curr_class_name)?;
                    Some(curr.root_name.clone())
                } else if name == "_parent" {
                    let curr = find_class_spec(root, curr_class_name)?;
                    curr.parent_name.clone()
                } else {
                    None
                };
                if let Some(target_class) = target_class_name {
                    if attr == "_parent" {
                        let parent_cls = find_class_spec(root, &target_class)?;
                        return parent_cls.parent_name.as_ref().map(|pn| {
                            DataType::UserType {
                                names: pn.clone(),
                                is_external: false,
                                args: Vec::new(),
                            }
                        });
                    }
                    return infer_attr_type_in_class(root, &target_class, attr);
                }
            }
            if let Some(DataType::UserType { names, .. }) =
                infer_expr_type_with_root(value, curr_class_name, root)
            {
                if attr == "_parent" {
                    if let Some(cls) = find_class_spec(root, &names) {
                        if let Some(pname) = &cls.parent_name {
                            return Some(DataType::UserType {
                                names: pname.clone(),
                                is_external: false,
                                args: Vec::new(),
                            });
                        }
                    }
                }
                return infer_attr_type_in_class(root, &names, attr);
            }
            None
        }
        Expr::Call { func, .. } => {
            if let Expr::Attribute { attr, .. } = &**func {
                if attr == "to_i" || attr == "length" || attr == "size" {
                    return Some(DataType::CalcIntType);
                }
                if attr == "to_s" || attr == "substring" || attr == "reverse" {
                    return Some(DataType::CalcStrType);
                }
                if attr == "eof" {
                    return Some(DataType::CalcBoolType);
                }
            }
            None
        }
        Expr::CastToType { type_name, .. } => {
            let s = type_name.name_as_str();
            if s == "bytes" {
                Some(DataType::CalcBytesType)
            } else if s == "str" {
                Some(DataType::CalcStrType)
            } else if matches!(
                s.as_str(),
                "u1" | "u2" | "u4" | "u8" | "s1" | "s2" | "s4" | "s8" | "b1"
            ) {
                Some(DataType::CalcIntType)
            } else if matches!(s.as_str(), "f4" | "f8") {
                Some(DataType::CalcFloatType)
            } else {
                let parts: Vec<&str> = s.split("::").collect();
                let mut curr_opt = Some(curr_class_name);
                while let Some(cls_name) = curr_opt {
                    let mut full = cls_name.to_vec();
                    full.extend(parts.iter().map(|p| (*p).to_string()));
                    if find_class_spec(root, &full).is_some() {
                        return Some(DataType::UserType {
                            names: full,
                            is_external: false,
                            args: Vec::new(),
                        });
                    }
                    curr_opt = if cls_name.len() > 1 {
                        cls_name.get(..cls_name.len().saturating_sub(1))
                    } else {
                        None
                    };
                }
                if let Some(first) = root.name.first() {
                    let mut root_full = vec![first.clone()];
                    root_full.extend(parts.iter().map(|p| (*p).to_string()));
                    if find_class_spec(root, &root_full).is_some() {
                        return Some(DataType::UserType {
                            names: root_full,
                            is_external: false,
                            args: Vec::new(),
                        });
                    }
                }
                let full_parts: Vec<String> =
                    parts.iter().map(|p| (*p).to_string()).collect();
                if find_class_spec(root, &full_parts).is_some() {
                    return Some(DataType::UserType {
                        names: full_parts,
                        is_external: false,
                        args: Vec::new(),
                    });
                }
                None
            }
        }
        Expr::Str(_) => Some(DataType::CalcStrType),
        Expr::IfExp {
            if_true, if_false, ..
        } => {
            let t1 = infer_expr_type_with_root(if_true, curr_class_name, root);
            let t2 = infer_expr_type_with_root(if_false, curr_class_name, root);
            match (t1, t2) {
                (Some(a), Some(b)) => Some(combine_types(&a, &b)),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                (None, None) => None,
            }
        }
        Expr::FloatNum(_) => Some(DataType::CalcFloatType),
        Expr::IntNum(x) => {
            if *x >= i128::from(i32::MIN) && *x <= i128::from(i32::MAX) {
                Some(DataType::CalcIntType)
            } else if *x >= 0 && *x <= i128::from(u32::MAX) {
                Some(DataType::IntMulti {
                    signed: false,
                    width: 4,
                    endian: None,
                })
            } else if *x >= i128::from(i64::MIN) && *x <= i128::from(i64::MAX) {
                Some(DataType::IntMulti {
                    signed: true,
                    width: 8,
                    endian: None,
                })
            } else {
                Some(DataType::IntMulti {
                    signed: false,
                    width: 8,
                    endian: None,
                })
            }
        }
        Expr::Bool(_) | Expr::Compare { .. } | Expr::BoolOp { .. } => {
            Some(DataType::CalcBoolType)
        }
        Expr::UnaryOp {
            op: UnaryOp::Not, ..
        } => Some(DataType::CalcBoolType),
        Expr::UnaryOp { operand, .. } => {
            infer_expr_type_with_root(operand, curr_class_name, root)
        }
        Expr::BinOp { left, op, right } => {
            let lt = infer_expr_type_with_root(left, curr_class_name, root);
            let rt = infer_expr_type_with_root(right, curr_class_name, root);
            if *op == Operator::Add {
                if matches!(
                    lt,
                    Some(DataType::CalcStrType | DataType::Str { .. })
                ) || matches!(
                    rt,
                    Some(DataType::CalcStrType | DataType::Str { .. })
                ) {
                    return Some(DataType::CalcStrType);
                }
            }
            if matches!(
                lt,
                Some(DataType::CalcFloatType | DataType::Float { .. })
            ) || matches!(
                rt,
                Some(DataType::CalcFloatType | DataType::Float { .. })
            ) {
                return match (lt, rt) {
                    (Some(t1), Some(t2)) => Some(combine_types(&t1, &t2)),
                    (Some(t), None) | (None, Some(t)) => Some(t),
                    _ => Some(DataType::CalcFloatType),
                };
            }
            match (lt, rt) {
                (Some(t1), Some(t2)) => Some(combine_types(&t1, &t2)),
                (Some(t), None) | (None, Some(t)) => Some(t),
                _ => Some(DataType::CalcIntType),
            }
        }
        Expr::Name(name) => {
            if name == "_root" {
                let curr = find_class_spec(root, curr_class_name)?;
                Some(DataType::UserType {
                    names: curr.root_name.clone(),
                    is_external: false,
                    args: Vec::new(),
                })
            } else if name == "_parent" {
                let curr = find_class_spec(root, curr_class_name)?;
                curr.parent_name.as_ref().map(|pn| DataType::UserType {
                    names: pn.clone(),
                    is_external: false,
                    args: Vec::new(),
                })
            } else {
                infer_attr_type_in_class(root, curr_class_name, name)
            }
        }
        Expr::Subscript { value, .. } => {
            if let Some(target_dt) =
                infer_expr_type_with_root(value, curr_class_name, root)
            {
                if let DataType::ArrayType { element, .. } = target_dt {
                    Some(*element)
                } else {
                    None
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

fn collect_all_class_names(current: &ClassSpec, out: &mut Vec<Vec<String>>) {
    out.push(current.name.clone());
    for sub in current.subclasses.values() {
        collect_all_class_names(sub, out);
    }
}

fn update_instance_types(root: &mut ClassSpec) {
    let mut all_names = Vec::new();
    collect_all_class_names(root, &mut all_names);

    for _ in 0..5 {
        let mut updates = Vec::new();
        for class_name in &all_names {
            let Some(curr) = find_class_spec(root, class_name) else {
                continue;
            };
            for (inst_id, inst) in &curr.instances {
                if let Some(val_ex) = &inst.value_expr {
                    if let Some(inferred) =
                        infer_expr_type_with_root(val_ex, class_name, root)
                    {
                        if !matches!(inferred, DataType::SwitchType { .. })
                            && (matches!(inst.data_type, DataType::CalcIntType)
                                || (matches!(
                                    inferred,
                                    DataType::Float { .. }
                                        | DataType::CalcFloatType
                                ) && !matches!(
                                    inst.data_type,
                                    DataType::Float { .. }
                                        | DataType::CalcFloatType
                                )))
                        {
                            updates.push((
                                class_name.clone(),
                                inst_id.clone(),
                                inferred,
                            ));
                        }
                    }
                }
            }
        }

        if updates.is_empty() {
            break;
        }

        for (class_name, inst_id, new_dt) in updates {
            if let Some(curr_mut) = find_class_spec_mut(root, &class_name) {
                if let Some(inst_mut) = curr_mut.instances.get_mut(&inst_id) {
                    inst_mut.data_type = new_dt;
                }
            }
        }
    }
}

fn reset_parent_types(current: &mut ClassSpec) {
    if !current.is_top_level {
        current.parent_name = None;
    }
    for sub in current.subclasses.values_mut() {
        reset_parent_types(sub);
    }
}

fn finalize_parent_types(current: &mut ClassSpec) {
    if !current.is_top_level && current.parent_name.is_none() {
        current.parent_name = Some(vec!["KStructUnit".to_string()]);
    }
    for sub in current.subclasses.values_mut() {
        finalize_parent_types(sub);
    }
}

fn collect_all_spec_names(current: &ClassSpec, out: &mut Vec<Vec<String>>) {
    out.push(current.name.clone());
    for sub in current.subclasses.values() {
        collect_all_spec_names(sub, out);
    }
}

fn markup_parent_types(root: &mut ClassSpec) {
    reset_parent_types(root);

    let mut queue = std::collections::VecDeque::new();
    let mut queued = std::collections::BTreeSet::new();
    let mut all_classes = Vec::new();
    collect_all_spec_names(root, &mut all_classes);
    for cls in all_classes {
        if queued.insert(cls.clone()) {
            queue.push_back(cls);
        }
    }

    while let Some(curr_name) = queue.pop_front() {
        let (_p_name, instantiations) = {
            let Some(curr) = find_class_spec_mut(root, &curr_name) else {
                continue;
            };
            let p_name = curr.parent_name.clone();
            let mut list = Vec::new();

            for attr in &curr.seq {
                let p_target = match &attr.parent_expr {
                    Some(crate::spec::ValueOrExpr::Bool(false)) => None,
                    Some(crate::spec::ValueOrExpr::Expr(p))
                        if p == "_parent" =>
                    {
                        p_name.clone()
                    }
                    _ => Some(curr.name.clone()),
                };
                let mut used_types = Vec::new();
                collect_used_user_types(&attr.data_type, &mut used_types);
                for target in used_types {
                    list.push((target, p_target.clone()));
                }
            }

            for inst in curr.instances.values() {
                if inst.pos_expr.is_some()
                    || inst.io_expr.is_some()
                    || inst.value_expr.is_none()
                {
                    let p_target = match &inst.parent_expr {
                        Some(crate::spec::ValueOrExpr::Bool(false)) => None,
                        Some(crate::spec::ValueOrExpr::Expr(p))
                            if p == "_parent" =>
                        {
                            p_name.clone()
                        }
                        _ => Some(curr.name.clone()),
                    };
                    let mut used_types = Vec::new();
                    collect_used_user_types(&inst.data_type, &mut used_types);
                    for target in used_types {
                        list.push((target, p_target.clone()));
                    }
                }
            }

            (p_name, list)
        };

        for (target, p_target) in instantiations {
            let Some(p_to_set) = p_target else { continue };
            if let Some(target_class) = find_class_spec_mut(root, &target) {
                if !target_class.is_top_level {
                    match &target_class.parent_name {
                        None => {
                            target_class.parent_name = Some(p_to_set);
                            if queued.insert(target.clone()) {
                                queue.push_back(target);
                            }
                        }
                        Some(existing) if existing == &p_to_set => {}
                        Some(_) => {
                            target_class.parent_name =
                                Some(vec!["KStructUnit".to_string()]);
                        }
                    }
                }
            }
        }
    }

    finalize_parent_types(root);
}

fn resolve_class_spec(
    name: &[String],
    parent_name: Option<&[String]>,
    root_name: &[String],
    ksy: &KsyFile,
    registry: Option<&SpecRegistry>,
    parent_endian_info: Option<(Option<Endianness>, bool)>,
    scopes: &[(&[String], &KsyFile)],
) -> Result<ClassSpec> {
    let is_top_level = parent_name.is_none();
    let (meta_endian, endian_switch) =
        match ksy.meta.as_ref().and_then(|m| m.endian.as_ref()) {
            Some(EndianSpec::Simple(s)) => match s.as_str() {
                "le" => (Some(Endianness::Little), None),
                "be" => (Some(Endianness::Big), None),
                "inherited" => (Some(Endianness::Inherited), None),
                _ => (None, None),
            },
            Some(EndianSpec::Switch(sw)) => {
                let switch_on = parse_expr(&sw.switch_on)?;
                let mut cases = IndexMap::new();
                for (case_key, case_val) in &sw.cases {
                    let e = match case_val.as_str() {
                        Some("le") => Endianness::Little,
                        Some("be") => Endianness::Big,
                        _ => Endianness::Inherited,
                    };
                    cases.insert(case_key.clone(), e);
                }
                (None, Some(EndianSwitch { switch_on, cases }))
            }
            None => {
                if let Some((p_endian, p_dynamic)) = parent_endian_info {
                    if p_dynamic {
                        (Some(Endianness::Inherited), None)
                    } else if let Some(e) = p_endian {
                        (Some(e), None)
                    } else {
                        (None, None)
                    }
                } else {
                    (None, None)
                }
            }
        };
    let has_dynamic_endian =
        endian_switch.is_some() || meta_endian == Some(Endianness::Inherited);
    let meta_license = ksy
        .meta
        .as_ref()
        .and_then(|m| m.license.as_ref().map(std::string::ToString::to_string));
    // Reason for fallback: absent meta.imports defaults to empty list
    let meta_imports = ksy
        .meta
        .as_ref()
        .map(|m| m.imports.clone())
        .unwrap_or_default();

    let doc = ksy.doc.clone();
    // Reason for fallback: absent doc_ref list defaults to empty vector
    let doc_refs = ksy
        .doc_ref
        .as_ref()
        .map_or_else(Vec::new, |d| d.as_slice().to_vec());

    // Resolve enums
    let mut resolved_enums = IndexMap::new();
    for (enum_name, enum_values) in &ksy.enums {
        let mut values_map = IndexMap::new();
        let mut value_docs_map = IndexMap::new();
        let mut value_doc_refs_map = IndexMap::new();
        for (raw_key, val_spec) in enum_values {
            // Reason for fallback: parse failure on malformed enum key defaults to 0 value
            let num: i64 = if let Some(stripped) = raw_key.strip_prefix("0x") {
                u64::from_str_radix(stripped, 16).map_or_else(
                    |_| i64::from_str_radix(stripped, 16).unwrap_or(0),
                    |v| i64::from_le_bytes(v.to_le_bytes()),
                )
            } else {
                raw_key.parse::<u64>().map_or_else(
                    |_| raw_key.parse::<i64>().unwrap_or(0),
                    |v| i64::from_le_bytes(v.to_le_bytes()),
                )
            };
            let (label, doc, doc_ref) = match val_spec {
                EnumValueSpec::Simple(s) => (s.clone(), None, None),
                EnumValueSpec::Bool(b) => (b.to_string(), None, None),
                EnumValueSpec::Detailed(d) => (
                    // Reason for fallback: detailed enum entry lacking explicit id defaults to synthetic val_{num}
                    d.id.clone().unwrap_or_else(|| format!("val_{num}")),
                    d.doc.clone(),
                    d.doc_ref.as_ref().map(|r| r.as_slice().to_vec()),
                ),
            };
            values_map.insert(num, label);
            if let Some(d) = doc {
                value_docs_map.insert(num, d);
            }
            if let Some(refs) = doc_ref {
                value_doc_refs_map.insert(num, refs);
            }
        }
        values_map.sort_by(|k1, _, k2, _| k1.cmp(k2));
        value_docs_map.sort_by(|k1, _, k2, _| k1.cmp(k2));
        value_doc_refs_map.sort_by(|k1, _, k2, _| k1.cmp(k2));
        resolved_enums.insert(
            enum_name.clone(),
            ResolvedEnum {
                name: enum_name.clone(),
                values: values_map,
                value_docs: value_docs_map,
                value_doc_refs: value_doc_refs_map,
                doc: None,
            },
        );
    }

    // Resolve sequential attributes
    let mut resolved_seq = Vec::new();
    let mut external_types = Vec::new();

    for (seq_idx, attr) in ksy.seq.iter().enumerate() {
        // Reason for fallback: unnamed sequential attribute receives synthetic index-based identifier
        let attr_id = attr
            .id
            .clone()
            .unwrap_or_else(|| format!("unnamed{seq_idx}"));
        let orig_id = attr
            .orig_id
            .as_ref()
            .and_then(|o| o.as_single().map(str::to_string));
        let attr_doc = attr.doc.clone();

        let if_expr = if let Some(if_str) = &attr.if_expr {
            Some(parse_expr(if_str)?)
        } else {
            None
        };

        // Resolve data type
        let (dt, raw_id, io_id, ext_types) = resolve_attr_data_type(
            &attr_id,
            attr,
            meta_endian,
            scopes,
            registry,
        )?;

        for ext in ext_types {
            if !external_types.contains(&ext) {
                external_types.push(ext);
            }
        }

        // Reason for fallback: absent doc_ref list defaults to empty vector
        let attr_doc_refs = attr
            .doc_ref
            .as_ref()
            .map_or_else(Vec::new, |d| d.as_slice().to_vec());

        let src_path = if name.len() <= 1 {
            format!("/seq/{seq_idx}")
        } else {
            let types_prefix = name
                .iter()
                .skip(1)
                .map(|sub| format!("/types/{sub}"))
                .collect::<String>();
            format!("{types_prefix}/seq/{seq_idx}")
        };

        let valid = resolve_validation(&attr_id, attr, &src_path)?;

        let size_expr = if let Some(s) = &attr.size {
            Some(match s {
                ValueOrExpr::Expr(e) => parse_expr(e)?,
                ValueOrExpr::Int(i) => Expr::IntNum(*i),
                ValueOrExpr::Float(f) => Expr::FloatNum(*f),
                ValueOrExpr::Bool(b) => Expr::Bool(*b),
            })
        } else {
            None
        };
        // Reason for fallback: unspecified size_eos defaults to false per Kaitai spec
        let size_eos = attr.size_eos.unwrap_or(false);
        let process = attr.process.clone();
        let terminator = attr.terminator.as_ref().and_then(|t| match t {
            ValueOrExpr::Int(i) => u8::try_from(*i).ok(),
            _ => None,
        });
        // Reason for fallback: default byte stream settings per Kaitai spec (consume=true)
        let consume = attr.consume.unwrap_or(true);
        // Reason for fallback: default byte stream settings per Kaitai spec (include=false)
        let include = attr.include.unwrap_or(false);
        let pad_right = attr.pad_right.as_ref().and_then(|p| match p {
            ValueOrExpr::Int(i) => u8::try_from(*i).ok(),
            _ => None,
        });
        // Reason for fallback: default byte stream settings per Kaitai spec (eos_error=true)
        let eos_error = attr.eos_error.unwrap_or(true);

        resolved_seq.push(ResolvedAttr {
            id: attr_id,
            orig_id,
            doc: attr_doc,
            doc_refs: attr_doc_refs,
            data_type: dt,
            if_expr,
            raw_id,
            io_id,
            valid,
            parent_expr: attr.parent.clone(),
            size_expr,
            size_eos,
            process,
            terminator,
            consume,
            include,
            pad_right,
            eos_error,
        });
    }

    // Resolve instances
    let mut resolved_instances = IndexMap::new();
    for (inst_id, inst_spec) in &ksy.instances {
        let (
            dt,
            value_expr,
            pos_expr,
            size_expr,
            io_expr,
            if_expr,
            is_cached,
            valid,
        ) = resolve_instance(
            inst_id,
            inst_spec,
            meta_endian,
            scopes,
            registry,
        )?;
        // Reason for fallback: absent doc_ref list defaults to empty vector
        let inst_doc_refs = inst_spec
            .doc_ref
            .as_ref()
            .map_or_else(Vec::new, |d| d.as_slice().to_vec());
        resolved_instances.insert(
            inst_id.clone(),
            ResolvedInstance {
                id: inst_id.clone(),
                doc: inst_spec.doc.clone(),
                doc_refs: inst_doc_refs,
                data_type: dt,
                value_expr,
                pos_expr,
                size_expr,
                io_expr,
                if_expr,
                is_cached,
                parent_expr: inst_spec.parent.clone(),
                enum_name: inst_spec.enum_name.clone(),
                valid,
            },
        );
    }

    // Resolve nested types (subclasses)
    let mut resolved_subclasses = IndexMap::new();
    for (sub_name, sub_ksy) in &ksy.types {
        let mut sub_path = name.to_vec();
        sub_path.push(sub_name.clone());
        let mut child_scopes = scopes.to_vec();
        child_scopes.push((&sub_path, sub_ksy));
        let sub_spec = resolve_class_spec(
            &sub_path,
            Some(name),
            root_name,
            sub_ksy,
            registry,
            Some((meta_endian, has_dynamic_endian)),
            &child_scopes,
        )?;
        resolved_subclasses.insert(sub_name.clone(), sub_spec);
    }

    // Resolve params
    let mut resolved_params = Vec::new();
    for p in &ksy.params {
        let (param_type, _) = if let Some(enum_name) = &p.enum_spec {
            // Reason for fallback: enum parameter without explicit underlying type defaults to u4 per Kaitai spec
            resolve_simple_type(
                p.type_spec.as_deref().unwrap_or("u4"),
                Some(enum_name),
                meta_endian,
                scopes,
                registry,
            )?
        } else if let Some(type_name) = &p.type_spec {
            resolve_simple_type(type_name, None, meta_endian, scopes, registry)?
        } else {
            (
                DataType::IntMulti {
                    signed: true,
                    width: 4,
                    endian: meta_endian,
                },
                None,
            )
        };
        // Reason for fallback: absent doc_ref list defaults to empty vector
        let param_doc_refs = p
            .doc_ref
            .as_ref()
            .map_or_else(Vec::new, |d| d.as_slice().to_vec());
        resolved_params.push(ResolvedParam {
            id: p.id.clone(),
            data_type: param_type,
            doc: p.doc.clone(),
            doc_refs: param_doc_refs,
        });
    }

    resolved_instances.sort_keys();
    resolved_enums.sort_keys();
    resolved_subclasses.sort_keys();

    let ks_debug = ksy
        .meta
        .as_ref()
        .and_then(|m| m.ks_debug)
        // Reason for fallback: inherit debug mode from enclosing scopes if not explicitly defined on class
        .unwrap_or_else(|| {
            scopes.iter().any(|(_, f)| {
                f.meta
                    .as_ref()
                    .and_then(|m| m.ks_debug)
                    // Reason for fallback: absent ks_debug meta setting defaults to non-debug mode per Kaitai spec
                    .unwrap_or(false)
            })
        });
    let to_string = ksy.to_string.clone();

    Ok(ClassSpec {
        name: name.to_vec(),
        parent_name: parent_name.map(<[String]>::to_vec),
        root_name: root_name.to_vec(),
        doc,
        doc_refs,
        seq: resolved_seq,
        instances: resolved_instances,
        enums: resolved_enums,
        subclasses: resolved_subclasses,
        params: resolved_params,
        is_top_level,
        meta_endian,
        endian_switch,
        meta_license,
        meta_imports,
        external_types,
        imported_classes: IndexMap::new(),
        ks_debug,
        to_string,
    })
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
