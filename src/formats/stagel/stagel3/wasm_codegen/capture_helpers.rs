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

//! Lexical capture, identifier-slug, and top-level constant topological-order
//! helpers for [`super`].

use std::collections::{HashMap, HashSet};

use ctb_formats_dcdata::DcChar;

use crate::stagel3::ast::{
    BlockItem, Expr, RoutineDecl, StageLType, StructTypeRef, SymbolTarget,
    TopDecl, TopValueDecl,
};

pub(super) fn sanitize_ident(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    out
}

pub(super) fn stagel_type_slug(ty: &StageLType) -> String {
    match ty {
        StageLType::B => String::from("b"),
        StageLType::U8 => String::from("u8"),
        StageLType::I32 => String::from("i32"),
        StageLType::U32 => String::from("u32"),
        StageLType::I64 => String::from("i64"),
        StageLType::U64 => String::from("u64"),
        StageLType::Void => String::from("void"),
        StageLType::Never => String::from("never"),
        StageLType::List(inner) => format!("l0_{}", stagel_type_slug(inner)),
        StageLType::Buf(inner) => format!("buf0_{}", stagel_type_slug(inner)),
        StageLType::Tuple(elems) => {
            if elems.is_empty() {
                String::from("tup0")
            } else {
                let parts: Vec<String> =
                    elems.iter().map(stagel_type_slug).collect();
                format!("tup{}_{}", elems.len(), parts.join("_"))
            }
        }
        StageLType::Struct(sref) => match sref {
            StructTypeRef::Canonical {
                namespace: Some(ns),
                name,
            } => {
                format!("st_ns_{}_{}", sanitize_ident(ns), sanitize_ident(name))
            }
            StructTypeRef::Canonical {
                namespace: None,
                name,
            } => format!("st_loc_{}", sanitize_ident(name)),
            StructTypeRef::Ident(name) => {
                format!("st_id_{}", sanitize_ident(name))
            }
            StructTypeRef::Dc(dc) => {
                format!("st_dc_{}", sanitize_ident(&dc.to_string()))
            }
        },
    }
}

pub(super) fn stagel_params_slug(params: &[StageLType]) -> String {
    if params.is_empty() {
        String::from("0")
    } else {
        params
            .iter()
            .map(stagel_type_slug)
            .collect::<Vec<_>>()
            .join("__")
    }
}

pub(super) struct BlockCapturePlan<'a> {
    pub(super) nested_routines: Vec<&'a RoutineDecl>,
    pub(super) local_captured_vars: HashMap<String, StageLType>,
    pub(super) all_captured_outer: HashSet<String>,
    pub(super) routine_captures: HashMap<String, HashSet<String>>,
    pub(super) mutated_locals: HashSet<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AssignState {
    Uninit,
    AssignedOnce,
    Multi,
}

const fn join_assign(
    a: Option<AssignState>,
    b: Option<AssignState>,
) -> AssignState {
    match (a, b) {
        (Some(AssignState::Multi), _) | (_, Some(AssignState::Multi)) => {
            AssignState::Multi
        }
        (Some(AssignState::AssignedOnce), _)
        | (_, Some(AssignState::AssignedOnce)) => AssignState::AssignedOnce,
        _ => AssignState::Uninit,
    }
}

pub(super) fn analyze_block_captures<'a>(
    stmts: &[&'a Expr],
    enclosing_routine_captures: &HashMap<String, Vec<String>>,
) -> BlockCapturePlan<'a> {
    let mut nested_routines = Vec::new();
    let mut local_decls: HashMap<String, StageLType> = HashMap::new();
    let mut assign_states: HashMap<String, AssignState> = HashMap::new();
    let no_shadow = HashSet::new();

    for stmt in stmts {
        match stmt {
            Expr::RoutineDecl(r) => nested_routines.push(&**r),
            Expr::Let { name, ty, init, .. } => {
                if let Some(ie) = init {
                    track_assign_expr(
                        ie,
                        &no_shadow,
                        &mut assign_states,
                        false,
                    );
                }
                local_decls.insert(name.clone(), ty.clone());
                let init_state = if init.is_some() {
                    AssignState::AssignedOnce
                } else {
                    AssignState::Uninit
                };
                assign_states.insert(name.clone(), init_state);
            }
            Expr::Const {
                name, ty, value, ..
            } => {
                track_assign_expr(value, &no_shadow, &mut assign_states, false);
                local_decls.insert(name.clone(), ty.clone());
            }
            other => {
                track_assign_expr(other, &no_shadow, &mut assign_states, false);
            }
        }
    }

    let mut mutated_locals = HashSet::new();
    for (name, st) in assign_states {
        if st == AssignState::Multi {
            mutated_locals.insert(name);
        }
    }

    let mut routine_captures: HashMap<String, HashSet<String>> = HashMap::new();
    let mut routine_calls: HashMap<String, HashSet<String>> = HashMap::new();
    let nested_names: HashSet<String> =
        nested_routines.iter().map(|r| r.name.clone()).collect();
    let mut callable_nested_names = nested_names.clone();
    for enc_name in enclosing_routine_captures.keys() {
        callable_nested_names.insert(enc_name.clone());
    }

    for r in &nested_routines {
        let mut bound = HashSet::new();
        for p in &r.params {
            bound.insert(p.name.clone());
        }
        let mut direct_vars = HashSet::new();
        collect_free_var_refs(&r.body, &bound, &mut direct_vars);
        let mut called = HashSet::new();
        collect_called_routine_names(
            &r.body,
            &callable_nested_names,
            &mut called,
        );
        for callee in &called {
            if !nested_names.contains(callee)
                && let Some(enc_caps) = enclosing_routine_captures.get(callee)
            {
                for v in enc_caps {
                    if !bound.contains(v) {
                        direct_vars.insert(v.clone());
                    }
                }
            }
        }
        routine_captures.insert(r.name.clone(), direct_vars);
        routine_calls.insert(r.name.clone(), called);
    }

    loop {
        let mut changed = false;
        for r in &nested_routines {
            let Some(called_set) = routine_calls.get(&r.name) else {
                continue;
            };
            let callees: Vec<String> = called_set.iter().cloned().collect();
            for callee in callees {
                let Some(callee_set) = routine_captures.get(&callee) else {
                    continue;
                };
                let extra: Vec<String> = callee_set.iter().cloned().collect();
                if let Some(target_set) = routine_captures.get_mut(&r.name) {
                    for v in extra {
                        if target_set.insert(v) {
                            changed = true;
                        }
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }

    let mut all_refs_in_direct_nested = HashSet::new();
    for vars in routine_captures.values() {
        for v in vars {
            all_refs_in_direct_nested.insert(v.clone());
        }
    }

    let mut local_captured_vars = HashMap::new();
    let mut all_captured_outer = HashSet::new();
    for var_name in all_refs_in_direct_nested {
        if let Some(ty) = local_decls.get(&var_name) {
            local_captured_vars.insert(var_name, ty.clone());
        } else {
            all_captured_outer.insert(var_name);
        }
    }

    if !local_decls.is_empty() {
        let mut descendant_refs = HashSet::new();
        for stmt in stmts {
            if !matches!(stmt, Expr::RoutineDecl(_)) {
                collect_descendant_routine_var_refs(
                    stmt,
                    &callable_nested_names,
                    &routine_captures,
                    enclosing_routine_captures,
                    &mut descendant_refs,
                );
            }
        }
        for var_name in descendant_refs {
            if let Some(ty) = local_decls.get(&var_name) {
                local_captured_vars.insert(var_name, ty.clone());
            }
        }
    }

    BlockCapturePlan {
        nested_routines,
        local_captured_vars,
        all_captured_outer,
        routine_captures,
        mutated_locals,
    }
}

fn collect_descendant_routine_var_refs(
    expr: &Expr,
    callable_nested_names: &HashSet<String>,
    sibling_captures: &HashMap<String, HashSet<String>>,
    enclosing_captures: &HashMap<String, Vec<String>>,
    out: &mut HashSet<String>,
) {
    match expr {
        Expr::RoutineDecl(r) => {
            let mut bound = HashSet::new();
            for p in &r.params {
                bound.insert(p.name.clone());
            }
            collect_free_var_refs(&r.body, &bound, out);
            let mut called = HashSet::new();
            collect_called_routine_names(
                &r.body,
                callable_nested_names,
                &mut called,
            );
            for callee in called {
                if let Some(sib_set) = sibling_captures.get(&callee) {
                    for v in sib_set {
                        if !bound.contains(v) {
                            out.insert(v.clone());
                        }
                    }
                } else if let Some(enc_vec) = enclosing_captures.get(&callee) {
                    for v in enc_vec {
                        if !bound.contains(v) {
                            out.insert(v.clone());
                        }
                    }
                }
            }
        }
        Expr::Set { value, .. }
        | Expr::Conv { expr: value, .. }
        | Expr::Bitcast { expr: value, .. }
        | Expr::Unary { operand: value, .. }
        | Expr::Field { base: value, .. }
        | Expr::BufNew {
            capacity: value, ..
        }
        | Expr::Const { value, .. } => {
            collect_descendant_routine_var_refs(
                value,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
        }
        Expr::Let { init: Some(e), .. }
        | Expr::Return { value: Some(e), .. } => {
            collect_descendant_routine_var_refs(
                e,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
        }
        Expr::Call { args, .. } => {
            for a in args {
                collect_descendant_routine_var_refs(
                    a,
                    callable_nested_names,
                    sibling_captures,
                    enclosing_captures,
                    out,
                );
            }
        }
        Expr::List { elements, .. }
        | Expr::TupleNew { elements, .. }
        | Expr::StructNew {
            fields: elements, ..
        } => {
            for e in elements {
                collect_descendant_routine_var_refs(
                    e,
                    callable_nested_names,
                    sibling_captures,
                    enclosing_captures,
                    out,
                );
            }
        }
        Expr::Block { stmts, .. } => {
            for item in stmts {
                if let BlockItem::Expr(e) = item {
                    collect_descendant_routine_var_refs(
                        e,
                        callable_nested_names,
                        sibling_captures,
                        enclosing_captures,
                        out,
                    );
                }
            }
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            collect_descendant_routine_var_refs(
                cond,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
            collect_descendant_routine_var_refs(
                then_branch,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
            collect_descendant_routine_var_refs(
                else_branch,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
        }
        Expr::While { cond, body, .. } => {
            collect_descendant_routine_var_refs(
                cond,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
            collect_descendant_routine_var_refs(
                body,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
        }
        Expr::ForEach { list, body, .. } => {
            collect_descendant_routine_var_refs(
                list,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
            collect_descendant_routine_var_refs(
                body,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
        }
        Expr::Binary { left, right, .. }
        | Expr::With {
            base: left,
            value: right,
            ..
        } => {
            collect_descendant_routine_var_refs(
                left,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
            collect_descendant_routine_var_refs(
                right,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
        }
        Expr::Ternary {
            first,
            second,
            third,
            ..
        } => {
            collect_descendant_routine_var_refs(
                first,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
            collect_descendant_routine_var_refs(
                second,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
            collect_descendant_routine_var_refs(
                third,
                callable_nested_names,
                sibling_captures,
                enclosing_captures,
                out,
            );
        }
        _ => {}
    }
}

fn collect_called_routine_names(
    expr: &Expr,
    sibling_names: &HashSet<String>,
    out: &mut HashSet<String>,
) {
    match expr {
        Expr::Call { target, args, .. } => {
            if let SymbolTarget::Ident(name) = target
                && sibling_names.contains(name)
            {
                out.insert(name.clone());
            }
            for a in args {
                collect_called_routine_names(a, sibling_names, out);
            }
        }
        Expr::Set { value, .. }
        | Expr::Conv { expr: value, .. }
        | Expr::Bitcast { expr: value, .. }
        | Expr::Unary { operand: value, .. }
        | Expr::Field { base: value, .. }
        | Expr::BufNew {
            capacity: value, ..
        }
        | Expr::Const { value, .. } => {
            collect_called_routine_names(value, sibling_names, out);
        }
        Expr::Let { init: Some(e), .. }
        | Expr::Return { value: Some(e), .. } => {
            collect_called_routine_names(e, sibling_names, out);
        }
        Expr::List { elements, .. }
        | Expr::TupleNew { elements, .. }
        | Expr::StructNew {
            fields: elements, ..
        } => {
            for e in elements {
                collect_called_routine_names(e, sibling_names, out);
            }
        }
        Expr::Block { stmts, .. } => {
            for item in stmts {
                if let BlockItem::Expr(e) = item {
                    collect_called_routine_names(e, sibling_names, out);
                }
            }
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            collect_called_routine_names(cond, sibling_names, out);
            collect_called_routine_names(then_branch, sibling_names, out);
            collect_called_routine_names(else_branch, sibling_names, out);
        }
        Expr::While { cond, body, .. } => {
            collect_called_routine_names(cond, sibling_names, out);
            collect_called_routine_names(body, sibling_names, out);
        }
        Expr::ForEach { list, body, .. } => {
            collect_called_routine_names(list, sibling_names, out);
            collect_called_routine_names(body, sibling_names, out);
        }
        Expr::Binary { left, right, .. }
        | Expr::With {
            base: left,
            value: right,
            ..
        } => {
            collect_called_routine_names(left, sibling_names, out);
            collect_called_routine_names(right, sibling_names, out);
        }
        Expr::Ternary {
            first,
            second,
            third,
            ..
        } => {
            collect_called_routine_names(first, sibling_names, out);
            collect_called_routine_names(second, sibling_names, out);
            collect_called_routine_names(third, sibling_names, out);
        }
        Expr::RoutineDecl(r) => {
            collect_called_routine_names(&r.body, sibling_names, out);
        }
        _ => {}
    }
}

fn track_assign_expr(
    expr: &Expr,
    shadowed: &HashSet<String>,
    states: &mut HashMap<String, AssignState>,
    in_loop: bool,
) {
    match expr {
        Expr::Set { name, value, .. } => {
            track_assign_expr(value, shadowed, states, in_loop);
            if !shadowed.contains(name)
                && let Some(st) = states.get_mut(name)
            {
                if in_loop || *st != AssignState::Uninit {
                    *st = AssignState::Multi;
                } else {
                    *st = AssignState::AssignedOnce;
                }
            }
        }
        Expr::List { elements, .. }
        | Expr::TupleNew { elements, .. }
        | Expr::StructNew {
            fields: elements, ..
        } => {
            for e in elements {
                track_assign_expr(e, shadowed, states, in_loop);
            }
        }
        Expr::BufNew { capacity, .. }
        | Expr::Conv { expr: capacity, .. }
        | Expr::Bitcast { expr: capacity, .. }
        | Expr::Field { base: capacity, .. }
        | Expr::Unary {
            operand: capacity, ..
        } => {
            track_assign_expr(capacity, shadowed, states, in_loop);
        }
        Expr::Call { args, .. } => {
            for a in args {
                track_assign_expr(a, shadowed, states, in_loop);
            }
        }
        Expr::Block { stmts, .. } => {
            let mut inner_shadowed = shadowed.clone();
            for item in stmts {
                if let BlockItem::Expr(e) = item {
                    match e {
                        Expr::Let { name, init, .. } => {
                            if let Some(ie) = init {
                                track_assign_expr(
                                    ie,
                                    &inner_shadowed,
                                    states,
                                    in_loop,
                                );
                            }
                            inner_shadowed.insert(name.clone());
                        }
                        Expr::Const { name, value, .. } => {
                            track_assign_expr(
                                value,
                                &inner_shadowed,
                                states,
                                in_loop,
                            );
                            inner_shadowed.insert(name.clone());
                        }
                        Expr::RoutineDecl(_) => {}
                        other => track_assign_expr(
                            other,
                            &inner_shadowed,
                            states,
                            in_loop,
                        ),
                    }
                }
            }
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            track_assign_expr(cond, shadowed, states, in_loop);
            let mut then_s = states.clone();
            track_assign_expr(then_branch, shadowed, &mut then_s, in_loop);
            let mut else_s = states.clone();
            track_assign_expr(else_branch, shadowed, &mut else_s, in_loop);
            for (k, st) in states.iter_mut() {
                *st =
                    join_assign(then_s.get(k).copied(), else_s.get(k).copied());
            }
        }
        Expr::While { cond, body, .. } => {
            track_assign_expr(cond, shadowed, states, true);
            track_assign_expr(body, shadowed, states, true);
        }
        Expr::ForEach {
            elem_name,
            list,
            body,
            ..
        } => {
            track_assign_expr(list, shadowed, states, in_loop);
            let mut body_shadowed = shadowed.clone();
            body_shadowed.insert(elem_name.clone());
            track_assign_expr(body, &body_shadowed, states, true);
        }
        Expr::Return { value: Some(e), .. } => {
            track_assign_expr(e, shadowed, states, in_loop);
        }
        Expr::Binary { left, right, .. }
        | Expr::With {
            base: left,
            value: right,
            ..
        } => {
            track_assign_expr(left, shadowed, states, in_loop);
            track_assign_expr(right, shadowed, states, in_loop);
        }
        Expr::Ternary {
            first,
            second,
            third,
            ..
        } => {
            track_assign_expr(first, shadowed, states, in_loop);
            track_assign_expr(second, shadowed, states, in_loop);
            track_assign_expr(third, shadowed, states, in_loop);
        }
        Expr::Let { .. } | Expr::Const { .. } | Expr::RoutineDecl(_) => {}
        _ => {}
    }
}

fn collect_free_var_refs(
    expr: &Expr,
    bound: &HashSet<String>,
    out: &mut HashSet<String>,
) {
    match expr {
        Expr::ValueRef {
            target: SymbolTarget::Ident(n),
            ..
        } => {
            if !bound.contains(n) {
                out.insert(n.clone());
            }
        }
        Expr::Set { name, value, .. } => {
            if !bound.contains(name) {
                out.insert(name.clone());
            }
            collect_free_var_refs(value, bound, out);
        }
        Expr::List { elements, .. }
        | Expr::TupleNew { elements, .. }
        | Expr::StructNew {
            fields: elements, ..
        } => {
            for e in elements {
                collect_free_var_refs(e, bound, out);
            }
        }
        Expr::BufNew { capacity, .. }
        | Expr::Conv { expr: capacity, .. }
        | Expr::Bitcast { expr: capacity, .. }
        | Expr::Field { base: capacity, .. }
        | Expr::Unary {
            operand: capacity, ..
        } => {
            collect_free_var_refs(capacity, bound, out);
        }
        Expr::Return { value: Some(v), .. } => {
            collect_free_var_refs(v, bound, out);
        }
        Expr::Call { args, .. } => {
            for a in args {
                collect_free_var_refs(a, bound, out);
            }
        }
        Expr::Block { stmts, .. } => {
            let mut inner_bound = bound.clone();
            for item in stmts {
                if let BlockItem::Expr(e) = item {
                    match e {
                        Expr::Let { name, init, .. } => {
                            if let Some(ie) = init {
                                collect_free_var_refs(ie, &inner_bound, out);
                            }
                            inner_bound.insert(name.clone());
                        }
                        Expr::Const { name, value, .. } => {
                            collect_free_var_refs(value, &inner_bound, out);
                            inner_bound.insert(name.clone());
                        }
                        Expr::RoutineDecl(r) => {
                            let mut r_bound = inner_bound.clone();
                            for p in &r.params {
                                r_bound.insert(p.name.clone());
                            }
                            collect_free_var_refs(&r.body, &r_bound, out);
                        }
                        other => {
                            collect_free_var_refs(other, &inner_bound, out);
                        }
                    }
                }
            }
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            collect_free_var_refs(cond, bound, out);
            collect_free_var_refs(then_branch, bound, out);
            collect_free_var_refs(else_branch, bound, out);
        }
        Expr::While { cond, body, .. } => {
            collect_free_var_refs(cond, bound, out);
            collect_free_var_refs(body, bound, out);
        }
        Expr::ForEach {
            elem_name,
            list,
            body,
            ..
        } => {
            collect_free_var_refs(list, bound, out);
            let mut loop_bound = bound.clone();
            loop_bound.insert(elem_name.clone());
            collect_free_var_refs(body, &loop_bound, out);
        }
        Expr::Binary { left, right, .. }
        | Expr::With {
            base: left,
            value: right,
            ..
        } => {
            collect_free_var_refs(left, bound, out);
            collect_free_var_refs(right, bound, out);
        }
        Expr::Ternary {
            first,
            second,
            third,
            ..
        } => {
            collect_free_var_refs(first, bound, out);
            collect_free_var_refs(second, bound, out);
            collect_free_var_refs(third, bound, out);
        }
        Expr::RoutineDecl(r) => {
            let mut r_bound = bound.clone();
            for p in &r.params {
                r_bound.insert(p.name.clone());
            }
            collect_free_var_refs(&r.body, &r_bound, out);
        }
        _ => {}
    }
}

fn collect_top_value_deps(
    expr: &Expr,
    bound: &HashSet<String>,
    ident_out: &mut HashSet<String>,
    dc_out: &mut HashSet<DcChar>,
) {
    match expr {
        Expr::ValueRef { target, .. } => match target {
            SymbolTarget::Ident(n) if !bound.contains(n) => {
                ident_out.insert(n.clone());
            }
            SymbolTarget::Dc(dc) => {
                dc_out.insert(*dc);
            }
            _ => {}
        },
        Expr::Set { value, .. } => {
            collect_top_value_deps(value, bound, ident_out, dc_out);
        }
        Expr::List { elements, .. }
        | Expr::TupleNew { elements, .. }
        | Expr::StructNew {
            fields: elements, ..
        } => {
            for e in elements {
                collect_top_value_deps(e, bound, ident_out, dc_out);
            }
        }
        Expr::BufNew { capacity, .. }
        | Expr::Conv { expr: capacity, .. }
        | Expr::Bitcast { expr: capacity, .. }
        | Expr::Field { base: capacity, .. }
        | Expr::Unary {
            operand: capacity, ..
        } => {
            collect_top_value_deps(capacity, bound, ident_out, dc_out);
        }
        Expr::Return { value: Some(v), .. } => {
            collect_top_value_deps(v, bound, ident_out, dc_out);
        }
        Expr::Call { args, .. } => {
            for a in args {
                collect_top_value_deps(a, bound, ident_out, dc_out);
            }
        }
        Expr::Block { stmts, .. } => {
            let mut inner_bound = bound.clone();
            for item in stmts {
                if let BlockItem::Expr(e) = item {
                    match e {
                        Expr::Let { name, init, .. } => {
                            if let Some(ie) = init {
                                collect_top_value_deps(
                                    ie,
                                    &inner_bound,
                                    ident_out,
                                    dc_out,
                                );
                            }
                            inner_bound.insert(name.clone());
                        }
                        Expr::Const { name, value, .. } => {
                            collect_top_value_deps(
                                value,
                                &inner_bound,
                                ident_out,
                                dc_out,
                            );
                            inner_bound.insert(name.clone());
                        }
                        Expr::RoutineDecl(r) => {
                            let mut r_bound = inner_bound.clone();
                            for p in &r.params {
                                r_bound.insert(p.name.clone());
                            }
                            collect_top_value_deps(
                                &r.body, &r_bound, ident_out, dc_out,
                            );
                        }
                        other => {
                            collect_top_value_deps(
                                other,
                                &inner_bound,
                                ident_out,
                                dc_out,
                            );
                        }
                    }
                }
            }
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            collect_top_value_deps(cond, bound, ident_out, dc_out);
            collect_top_value_deps(then_branch, bound, ident_out, dc_out);
            collect_top_value_deps(else_branch, bound, ident_out, dc_out);
        }
        Expr::While { cond, body, .. } => {
            collect_top_value_deps(cond, bound, ident_out, dc_out);
            collect_top_value_deps(body, bound, ident_out, dc_out);
        }
        Expr::ForEach {
            elem_name,
            list,
            body,
            ..
        } => {
            collect_top_value_deps(list, bound, ident_out, dc_out);
            let mut loop_bound = bound.clone();
            loop_bound.insert(elem_name.clone());
            collect_top_value_deps(body, &loop_bound, ident_out, dc_out);
        }
        Expr::Binary { left, right, .. }
        | Expr::With {
            base: left,
            value: right,
            ..
        } => {
            collect_top_value_deps(left, bound, ident_out, dc_out);
            collect_top_value_deps(right, bound, ident_out, dc_out);
        }
        Expr::Ternary {
            first,
            second,
            third,
            ..
        } => {
            collect_top_value_deps(first, bound, ident_out, dc_out);
            collect_top_value_deps(second, bound, ident_out, dc_out);
            collect_top_value_deps(third, bound, ident_out, dc_out);
        }
        Expr::RoutineDecl(r) => {
            let mut r_bound = bound.clone();
            for p in &r.params {
                r_bound.insert(p.name.clone());
            }
            collect_top_value_deps(&r.body, &r_bound, ident_out, dc_out);
        }
        _ => {}
    }
}

pub(super) fn topo_sort_top_values(items: &[TopDecl]) -> Vec<&TopValueDecl> {
    let mut vals = Vec::new();
    let mut by_name = HashMap::new();
    let mut by_dc = HashMap::new();
    for item in items {
        if let TopDecl::Value(v) = item {
            let idx = vals.len();
            by_name.insert(v.name.clone(), idx);
            if let Some(dc) = v.dc_id {
                by_dc.insert(dc, idx);
            }
            vals.push(v);
        }
    }
    let mut visited = vec![false; vals.len()];
    let mut ordered = Vec::with_capacity(vals.len());

    fn visit<'a>(
        idx: usize,
        vals: &[&'a TopValueDecl],
        by_name: &HashMap<String, usize>,
        by_dc: &HashMap<DcChar, usize>,
        visited: &mut [bool],
        ordered: &mut Vec<&'a TopValueDecl>,
    ) {
        if visited.get(idx).copied() == Some(true) {
            return;
        }
        if let Some(slot) = visited.get_mut(idx) {
            *slot = true;
        }
        if let Some(v) = vals.get(idx) {
            let mut ident_deps = HashSet::new();
            let mut dc_deps = HashSet::new();
            collect_top_value_deps(
                &v.value,
                &HashSet::new(),
                &mut ident_deps,
                &mut dc_deps,
            );
            for d in ident_deps {
                if let Some(&dep_idx) = by_name.get(&d) {
                    visit(dep_idx, vals, by_name, by_dc, visited, ordered);
                }
            }
            for dc in dc_deps {
                if let Some(&dep_idx) = by_dc.get(&dc) {
                    visit(dep_idx, vals, by_name, by_dc, visited, ordered);
                }
            }
            ordered.push(v);
        }
    }

    for i in 0..vals.len() {
        visit(i, &vals, &by_name, &by_dc, &mut visited, &mut ordered);
    }
    ordered
}
