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

//! Snapshot-pinned StageL 3 linker resolving external PSR-4 `use` namespaces
//! and transitive `dc/<shorthand>` Token-Dc helpers directly from a
//! [`SeedGraphIndex`].
//!
//! Produces a topologically sorted [`ValidatedWorkspace`] ready for execution in
//! [`super::eval`], Rust transpilation, or compilation into a single linked
//! `.WASM` (`Dc 1927`..`Dc 1928`) module with zero runtime host/mailbox calls.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use crate::seed_graph::SeedGraphIndex;
use crate::{DcChar, DcShorthand};

use super::ast::{
    BlockItem, Comment, Expr, ImportTarget, Module, PositionalStructDecl,
    RoutineDecl, Span, StageLType, StructTypeRef, SymbolTarget, TestExpected,
    TopDecl, TopValueDecl,
};
use super::dc_tokens::{
    decode_anon_routine_from_dc_tokens_at_line, decode_module_from_dc_tokens,
    decode_modules_from_dc_tokens, decode_test_suite_from_dc_tokens_at_line,
    decode_top_decl_from_dc_tokens_at_line, encode_module_to_dc_tokens,
    strip_comment_frames,
};
use super::eval::{TestSuiteReport, run_validated_workspace_inline_tests};
use super::parser::{
    parse_module_with_imports, scan_direct_dc_words, scan_module_header_paths,
};
use super::validator::{
    ImportedSymbol, ModuleInput, NamespaceExports, RoutineSig, StructDef,
    ValidatedWorkspace, expr_syntactically_contains_fault,
    is_stage2_or_sr3_path, scan_imported_verb_arities,
    stage_rank_for_source_path,
    validate_module_with_registry_and_dc_imports_and_options, verify_psr4_path,
};

mod graph_assembly;
use graph_assembly::*;
mod workspace_api;
pub use workspace_api::*;

#[derive(Debug, Clone)]
enum GraphOwnerKind {
    Value {
        ty: StageLType,
        stagel_internal: bool,
    },
    Routine {
        sig: RoutineSig,
    },
    Struct {
        fields: Vec<StageLType>,
        stagel_internal: bool,
    },
}

#[derive(Debug, Clone)]
struct GraphDcOwner {
    namespace_key: String,
    original_name: String,
    kind: GraphOwnerKind,
}

impl GraphDcOwner {
    fn to_imported_symbol(&self, dc: DcChar) -> ImportedSymbol {
        match &self.kind {
            GraphOwnerKind::Value {
                ty,
                stagel_internal,
            } => ImportedSymbol::Value {
                namespace: self.namespace_key.clone(),
                original_name: self.original_name.clone(),
                ty: ty.clone(),
                dc_id: Some(dc),
                stagel_internal: *stagel_internal,
            },
            GraphOwnerKind::Routine { sig } => ImportedSymbol::Routine {
                namespace: self.namespace_key.clone(),
                original_name: self.original_name.clone(),
                sig: sig.clone(),
            },
            GraphOwnerKind::Struct {
                fields,
                stagel_internal,
            } => ImportedSymbol::Struct {
                namespace: self.namespace_key.clone(),
                original_name: self.original_name.clone(),
                fields: fields.clone(),
                dc_id: Some(dc),
                stagel_internal: *stagel_internal,
            },
        }
    }
}

fn collect_dc_refs_in_owner_kind(kind: &GraphOwnerKind, out: &mut Vec<DcChar>) {
    match kind {
        GraphOwnerKind::Value { ty, .. } => {
            collect_dc_refs_in_type(ty, out);
        }
        GraphOwnerKind::Routine { sig } => {
            collect_dc_refs_in_type(&sig.return_type, out);
            for p in &sig.params {
                collect_dc_refs_in_type(p, out);
            }
        }
        GraphOwnerKind::Struct { fields, .. } => {
            for f in fields {
                collect_dc_refs_in_type(f, out);
            }
        }
    }
}

fn top_decl_is_pub(decl: &TopDecl) -> bool {
    match decl {
        TopDecl::Routine(r) => r.is_pub,
        TopDecl::Value(v) => v.is_pub,
        TopDecl::Struct(s) => s.is_pub,
        TopDecl::Comment(_) => false,
    }
}

fn top_decl_dc_id(decl: &TopDecl) -> Option<DcChar> {
    match decl {
        TopDecl::Routine(r) => r.dc_id,
        TopDecl::Value(v) => v.dc_id,
        TopDecl::Struct(s) => s.dc_id,
        TopDecl::Comment(_) => None,
    }
}

fn set_top_decl_is_pub(decl: &mut TopDecl, is_pub: bool) {
    match decl {
        TopDecl::Routine(r) => r.is_pub = is_pub,
        TopDecl::Value(v) => v.is_pub = is_pub,
        TopDecl::Struct(s) => s.is_pub = is_pub,
        TopDecl::Comment(_) => {}
    }
}

fn type_syntactically_contains_buf(ty: &StageLType) -> bool {
    match ty {
        StageLType::Buf(_) => true,
        StageLType::List(inner) => type_syntactically_contains_buf(inner),
        StageLType::Tuple(elems) => {
            elems.iter().any(type_syntactically_contains_buf)
        }
        _ => false,
    }
}

fn top_decl_syntactically_contains_buf(decl: &TopDecl) -> bool {
    match decl {
        TopDecl::Routine(r) => {
            type_syntactically_contains_buf(&r.return_type)
                || r.params
                    .iter()
                    .any(|p| type_syntactically_contains_buf(&p.ty))
        }
        TopDecl::Value(v) => type_syntactically_contains_buf(&v.ty),
        TopDecl::Struct(s) => {
            s.fields.iter().any(type_syntactically_contains_buf)
        }
        TopDecl::Comment(_) => false,
    }
}

fn sig_for_routine_decl(r: &RoutineDecl) -> RoutineSig {
    RoutineSig {
        return_type: r.return_type.clone(),
        params: r.params.iter().map(|p| p.ty.clone()).collect(),
        is_pub: true,
        stagel_internal: r.stagel_internal,
        dc_id: r.dc_id,
        may_fault: expr_syntactically_contains_fault(&r.body),
    }
}

fn prepare_graph_top_decl(
    mut decl: TopDecl,
    override_name: Option<&str>,
    target_dc: DcChar,
) -> Result<(TopDecl, String, GraphOwnerKind)> {
    match &mut decl {
        TopDecl::Routine(r) => {
            if let Some(name) = override_name {
                r.name = name.to_owned();
            }
            r.is_pub = true;
            r.pub_dc_syntax = false;
            r.dc_id = Some(target_dc);
            r.tests.clear();
            let orig_name = r.name.clone();
            let sig = sig_for_routine_decl(r);
            Ok((decl, orig_name, GraphOwnerKind::Routine { sig }))
        }
        TopDecl::Value(v) => {
            if let Some(name) = override_name {
                v.name = name.to_owned();
            }
            v.is_pub = true;
            v.pub_dc_syntax = false;
            v.dc_id = Some(target_dc);
            let orig_name = v.name.clone();
            let ty = v.ty.clone();
            let stagel_internal = v.stagel_internal;
            Ok((
                decl,
                orig_name,
                GraphOwnerKind::Value {
                    ty,
                    stagel_internal,
                },
            ))
        }
        TopDecl::Struct(s) => {
            if let Some(name) = override_name {
                s.name = name.to_owned();
            }
            s.is_pub = true;
            s.pub_dc_syntax = false;
            s.dc_id = Some(target_dc);
            let orig_name = s.name.clone();
            let fields = s.fields.clone();
            let stagel_internal = s.stagel_internal;
            Ok((
                decl,
                orig_name,
                GraphOwnerKind::Struct {
                    fields,
                    stagel_internal,
                },
            ))
        }
        TopDecl::Comment(_) => {
            bail!(
                "Decoded StageL graph comment for {target_dc} cannot be a named declaration"
            )
        }
    }
}

enum DecodedGraphEntry {
    StageL(EitherDeclOrModule),
    StageROnly,
}

enum EitherDeclOrModule {
    Decl(TopDecl),
    Module(Module),
}

/// Decodes a StageL Token-Dc decomposition from `seed_graph` into either a
/// pure StageL 3 `TopDecl`/`Module` or [`DecodedGraphEntry::StageROnly`].
fn decode_graph_stagel_entry(
    seed_graph: &SeedGraphIndex,
    target_sh: DcShorthand,
) -> Result<Option<DecodedGraphEntry>> {
    decode_graph_stagel_entry_at_line_with_names(seed_graph, target_sh, 1, true)
}

fn decode_graph_stagel_entry_at_line(
    seed_graph: &SeedGraphIndex,
    target_sh: DcShorthand,
    decl_line: usize,
) -> Result<Option<DecodedGraphEntry>> {
    decode_graph_stagel_entry_at_line_with_names(
        seed_graph, target_sh, decl_line, true,
    )
}

fn decode_graph_stagel_entry_at_line_with_names(
    seed_graph: &SeedGraphIndex,
    target_sh: DcShorthand,
    decl_line: usize,
    use_prog_ident: bool,
) -> Result<Option<DecodedGraphEntry>> {
    let Some((_, chars)) =
        seed_graph.resolve_stagel_decomposition_tokens(target_sh)?
    else {
        return Ok(None);
    };
    let stripped = strip_comment_frames(&chars);
    if super::stager_runner::graph_tokens_use_stager(seed_graph, &stripped)? {
        return Ok(Some(DecodedGraphEntry::StageROnly));
    }

    let is_module = stripped.first().copied().is_some_and(|first| {
        seed_graph.token_fills_canonical_or_equiv_role(
            first.to_u128(),
            crate::syntax::DcRole::BeginModule,
        )
    });
    if is_module {
        let module =
            decode_module_from_dc_tokens(&chars).with_context(|| {
                format!(
                    "Failed to decode StageL Token-Dc module on {target_sh}"
                )
            })?;
        Ok(Some(DecodedGraphEntry::StageL(EitherDeclOrModule::Module(
            module,
        ))))
    } else if stripped.first().copied().is_some_and(|first| {
        seed_graph.token_fills_canonical_or_equiv_role(
            first.to_u128(),
            crate::syntax::DcRole::BeginRoutine,
        )
    }) {
        let anon =
            decode_anon_routine_from_dc_tokens_at_line(&chars, decl_line)
                .with_context(|| {
                    format!(
                        "Failed to decode Dc 2240..2241 routine value node on {target_sh}"
                    )
                })?;
        let meta = seed_graph.resolve_stagel_routine_metadata(target_sh)?;
        let target_dc = DcChar::from_u128(target_sh.to_global_id()?);
        let pub_dc_syntax =
            matches!(target_sh, DcShorthand::Short(_) | DcShorthand::Format(_));
        let sp = Span {
            line: decl_line,
            col: 1,
        };
        let allow_std = meta
            .home_namespace
            .as_ref()
            .and_then(|segs| segs.first())
            .is_some_and(|first| first == "std");
        let name = if use_prog_ident
            && let Some(cand) = meta.name.as_deref()
            && super::parser::check_routine_decl_ident(cand, sp, allow_std)
                .is_ok()
        {
            cand.to_owned()
        } else {
            format!("__dc_{target_sh}")
        };
        let comments_before = if let Some(desc) = &meta.description {
            desc.split('\n')
                .map(|line| Comment {
                    text: line.to_owned(),
                    inline: false,
                    span: sp,
                })
                .collect()
        } else {
            Vec::new()
        };
        let tests = if let Some(suite_chars) = &meta.test_suite_tokens {
            decode_test_suite_from_dc_tokens_at_line(suite_chars, decl_line)
                .with_context(|| {
                    format!(
                        "Failed to decode Dc 1942 routine test suite on {target_sh}"
                    )
                })?
        } else {
            Vec::new()
        };
        let decl = TopDecl::Routine(RoutineDecl {
            comments_before,
            stagel_internal: meta.stagel_internal,
            is_pub: meta.is_pub,
            pub_dc_syntax,
            dc_id: Some(target_dc),
            return_type: anon.return_type,
            name,
            params: anon.params,
            inline_body: false,
            tests,
            body: anon.body,
            span: sp,
        });
        Ok(Some(DecodedGraphEntry::StageL(EitherDeclOrModule::Decl(
            decl,
        ))))
    } else {
        let mut decl =
            decode_top_decl_from_dc_tokens_at_line(&chars, decl_line)
                .with_context(|| {
                    format!(
                        "Failed to decode StageL Token-Dc declaration on {target_sh}"
                    )
                })?;
        let meta = seed_graph.resolve_stagel_routine_metadata(target_sh)?;
        let target_dc = DcChar::from_u128(target_sh.to_global_id()?);
        let pub_dc_syntax =
            matches!(target_sh, DcShorthand::Short(_) | DcShorthand::Format(_));
        let sp = Span {
            line: decl_line,
            col: 1,
        };
        let doc_comments = || -> Vec<Comment> {
            if let Some(desc) = &meta.description {
                desc.split('\n')
                    .map(|line| Comment {
                        text: line.to_owned(),
                        inline: false,
                        span: sp,
                    })
                    .collect()
            } else {
                Vec::new()
            }
        };
        let fallback_name = || -> String {
            if use_prog_ident && let Some(ref nm) = meta.name {
                return nm.clone();
            }
            format!("__dc_{target_sh}")
        };
        match &mut decl {
            TopDecl::Routine(r) => {
                if meta.stagel_internal {
                    r.stagel_internal = true;
                }
                if r.dc_id.is_none() {
                    r.dc_id = Some(target_dc);
                    r.pub_dc_syntax = pub_dc_syntax;
                }
                if r.name.is_empty() {
                    r.name = fallback_name();
                }
                if r.comments_before.is_empty() {
                    r.comments_before = doc_comments();
                }
            }
            TopDecl::Value(v) => {
                if meta.stagel_internal {
                    v.stagel_internal = true;
                }
                if v.dc_id.is_none() {
                    v.dc_id = Some(target_dc);
                    v.pub_dc_syntax = pub_dc_syntax;
                }
                if v.name.is_empty() {
                    v.name = fallback_name();
                }
                if v.comments_before.is_empty() {
                    v.comments_before = doc_comments();
                }
            }
            TopDecl::Struct(s) => {
                if meta.stagel_internal {
                    s.stagel_internal = true;
                }
                if s.dc_id.is_none() {
                    s.dc_id = Some(target_dc);
                    s.pub_dc_syntax = pub_dc_syntax;
                }
                if s.name.is_empty() {
                    s.name = fallback_name();
                }
                if s.comments_before.is_empty() {
                    s.comments_before = doc_comments();
                }
            }
            TopDecl::Comment(_) => {}
        }
        Ok(Some(DecodedGraphEntry::StageL(EitherDeclOrModule::Decl(
            decl,
        ))))
    }
}

fn extract_decl_from_module(
    module: Module,
    target_dc: DcChar,
    expected_name: Option<&str>,
    target_sh: DcShorthand,
) -> Result<TopDecl> {
    let mut name_matches: Vec<TopDecl> = Vec::new();
    let mut non_comment_items: Vec<TopDecl> = Vec::new();
    for item in module.items {
        let (dc_opt, item_name) = match &item {
            TopDecl::Routine(r) => (r.dc_id, r.name.as_str()),
            TopDecl::Value(v) => (v.dc_id, v.name.as_str()),
            TopDecl::Struct(s) => (s.dc_id, s.name.as_str()),
            TopDecl::Comment(_) => continue,
        };
        if dc_opt == Some(target_dc) {
            return Ok(item);
        }
        if expected_name.is_some_and(|n| item_name == n) {
            name_matches.push(item);
        } else {
            non_comment_items.push(item);
        }
    }
    if name_matches.len() == 1
        && let Some(matched) = name_matches.pop()
    {
        return Ok(matched);
    }
    if name_matches.is_empty()
        && non_comment_items.len() == 1
        && let Some(single) = non_comment_items.pop()
    {
        return Ok(single);
    }
    bail!(
        "StageL Token-Dc module on {target_sh} does not contain an unambiguous matching item"
    )
}

fn collect_dc_refs_in_type(ty: &StageLType, out: &mut Vec<DcChar>) {
    match ty {
        StageLType::List(inner) | StageLType::Buf(inner) => {
            collect_dc_refs_in_type(inner, out);
        }
        StageLType::Tuple(elems) => {
            for el in elems {
                collect_dc_refs_in_type(el, out);
            }
        }
        StageLType::Struct(StructTypeRef::Dc(dc)) => {
            out.push(*dc);
        }
        _ => {}
    }
}

fn collect_dc_refs_in_top_decl_sig(decl: &TopDecl, out: &mut Vec<DcChar>) {
    match decl {
        TopDecl::Comment(_) => {}
        TopDecl::Struct(PositionalStructDecl { fields, .. }) => {
            for f in fields {
                collect_dc_refs_in_type(f, out);
            }
        }
        TopDecl::Value(TopValueDecl { ty, .. }) => {
            collect_dc_refs_in_type(ty, out);
        }
        TopDecl::Routine(r) => {
            collect_dc_refs_in_type(&r.return_type, out);
            for p in &r.params {
                collect_dc_refs_in_type(&p.ty, out);
            }
        }
    }
}

fn collect_dc_refs_in_module(module: &Module, out: &mut Vec<DcChar>) {
    for u in &module.uses {
        for item in &u.items {
            if let ImportTarget::Dc(dc) = item.target {
                out.push(dc);
            }
        }
    }
    for decl in &module.items {
        collect_dc_refs_in_top_decl_sig(decl, out);
        match decl {
            TopDecl::Comment(_) | TopDecl::Struct(_) => {}
            TopDecl::Value(TopValueDecl { value, .. }) => {
                collect_dc_refs_in_expr(value, out);
            }
            TopDecl::Routine(r) => {
                for tb in &r.tests {
                    for tc in &tb.cases {
                        for arg in &tc.inputs {
                            collect_dc_refs_in_expr(arg, out);
                        }
                        if let TestExpected::Expr(exp) = &tc.expected {
                            collect_dc_refs_in_expr(exp, out);
                        }
                    }
                }
                collect_dc_refs_in_expr(&r.body, out);
            }
        }
    }
}

fn collect_dc_refs_in_expr(expr: &Expr, out: &mut Vec<DcChar>) {
    match expr {
        Expr::Bool { .. }
        | Expr::Int { .. }
        | Expr::Bytes { .. }
        | Expr::Fault { .. }
        | Expr::Nop { .. }
        | Expr::Break { .. }
        | Expr::Continue { .. } => {}
        Expr::ValueRef { ty, target, .. } => {
            if let Some(t) = ty {
                collect_dc_refs_in_type(t, out);
            }
            if let SymbolTarget::Dc(dc) = target {
                out.push(*dc);
            }
        }
        Expr::List {
            elem_ty, elements, ..
        } => {
            collect_dc_refs_in_type(elem_ty, out);
            for elem in elements {
                collect_dc_refs_in_expr(elem, out);
            }
        }
        Expr::BufNew {
            elem_ty, capacity, ..
        } => {
            collect_dc_refs_in_type(elem_ty, out);
            collect_dc_refs_in_expr(capacity, out);
        }
        Expr::Block { stmts, .. } => {
            for item in stmts {
                if let BlockItem::Expr(e) = item {
                    collect_dc_refs_in_expr(e, out);
                }
            }
        }
        Expr::Let { ty, init, .. } => {
            collect_dc_refs_in_type(ty, out);
            if let Some(init_expr) = init {
                collect_dc_refs_in_expr(init_expr, out);
            }
        }
        Expr::Const { ty, value, .. } => {
            collect_dc_refs_in_type(ty, out);
            collect_dc_refs_in_expr(value, out);
        }
        Expr::Set { ty, value, .. } => {
            if let Some(t) = ty {
                collect_dc_refs_in_type(t, out);
            }
            collect_dc_refs_in_expr(value, out);
        }
        Expr::RoutineDecl(r) => {
            collect_dc_refs_in_type(&r.return_type, out);
            for p in &r.params {
                collect_dc_refs_in_type(&p.ty, out);
            }
            collect_dc_refs_in_expr(&r.body, out);
        }
        Expr::AnonRoutine(r) => {
            collect_dc_refs_in_type(&r.return_type, out);
            for p in &r.params {
                collect_dc_refs_in_type(&p.ty, out);
            }
            collect_dc_refs_in_expr(&r.body, out);
        }
        Expr::InlineCall { routine, args, .. } => {
            collect_dc_refs_in_type(&routine.return_type, out);
            for p in &routine.params {
                collect_dc_refs_in_type(&p.ty, out);
            }
            collect_dc_refs_in_expr(&routine.body, out);
            for arg in args {
                collect_dc_refs_in_expr(arg, out);
            }
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            collect_dc_refs_in_expr(cond, out);
            collect_dc_refs_in_expr(then_branch, out);
            collect_dc_refs_in_expr(else_branch, out);
        }
        Expr::While { cond, body, .. } => {
            collect_dc_refs_in_expr(cond, out);
            collect_dc_refs_in_expr(body, out);
        }
        Expr::ForEach {
            elem_ty,
            list,
            body,
            ..
        } => {
            collect_dc_refs_in_type(elem_ty, out);
            collect_dc_refs_in_expr(list, out);
            collect_dc_refs_in_expr(body, out);
        }
        Expr::Return { value, .. } => {
            if let Some(v) = value {
                collect_dc_refs_in_expr(v, out);
            }
        }
        Expr::Unary { operand, .. } => {
            collect_dc_refs_in_expr(operand, out);
        }
        Expr::Conv {
            expr: inner,
            target_ty,
            ..
        }
        | Expr::Bitcast {
            expr: inner,
            target_ty,
            ..
        } => {
            collect_dc_refs_in_type(target_ty, out);
            collect_dc_refs_in_expr(inner, out);
        }
        Expr::Binary { left, right, .. } => {
            collect_dc_refs_in_expr(left, out);
            collect_dc_refs_in_expr(right, out);
        }
        Expr::Ternary {
            first,
            second,
            third,
            ..
        } => {
            collect_dc_refs_in_expr(first, out);
            collect_dc_refs_in_expr(second, out);
            collect_dc_refs_in_expr(third, out);
        }
        Expr::Call { target, args, .. } => {
            if let SymbolTarget::Dc(dc) = target
                && !super::ast::is_enclosing_routine_token_dc(
                    crate::syntax::default_syntax_resolver().as_ref(),
                    *dc,
                )
            {
                out.push(*dc);
            }
            for arg in args {
                collect_dc_refs_in_expr(arg, out);
            }
        }
        Expr::TupleNew { elements, .. } => {
            for el in elements {
                collect_dc_refs_in_expr(el, out);
            }
        }
        Expr::StructNew { target, fields, .. } => {
            if let SymbolTarget::Dc(dc) = target {
                out.push(*dc);
            }
            for f in fields {
                collect_dc_refs_in_expr(f, out);
            }
        }
        Expr::Field { base, .. } => {
            collect_dc_refs_in_expr(base, out);
        }
        Expr::With { base, value, .. } => {
            collect_dc_refs_in_expr(base, out);
            collect_dc_refs_in_expr(value, out);
        }
    }
}

fn collect_locally_defined_dcs(module: &Module, out: &mut HashSet<DcChar>) {
    for item in &module.items {
        if let Some(dc) = top_decl_dc_id(item) {
            out.insert(dc);
        }
    }
}

fn reconstruct_external_namespace_modules(
    seed_graph: &SeedGraphIndex,
    ns_segs: &[String],
    caller_ns_for_diag: &str,
    dc_owners: &mut HashMap<DcChar, GraphDcOwner>,
) -> Result<(Vec<Module>, NamespaceExports)> {
    let mut line_counter = 1usize;
    reconstruct_external_namespace_modules_with_line(
        seed_graph,
        ns_segs,
        caller_ns_for_diag,
        dc_owners,
        &mut line_counter,
    )
}

fn reconstruct_external_namespace_modules_with_line(
    seed_graph: &SeedGraphIndex,
    ns_segs: &[String],
    caller_ns_for_diag: &str,
    dc_owners: &mut HashMap<DcChar, GraphDcOwner>,
    next_decl_line: &mut usize,
) -> Result<(Vec<Module>, NamespaceExports)> {
    let ns_key = ns_segs.join("/");
    let exports_map = seed_graph.resolve_stagel_namespace_exports(ns_segs)?;
    if exports_map.is_empty() {
        bail!(
            "Unresolved 'use {ns_key}:' import in module {caller_ns_for_diag}"
        );
    }

    let mut sl3_items = Vec::new();
    let mut prelim_exports = NamespaceExports::default();
    let mut any_skipped_stager = false;

    for (export_name, target_sh_list) in exports_map {
        for target_sh in target_sh_list {
            let decl_line = *next_decl_line;
            *next_decl_line = next_decl_line.saturating_add(1);
            let gid = target_sh.to_global_id()?;
            let target_dc = DcChar::from_u128(gid);
            let decoded = decode_graph_stagel_entry_at_line(
                seed_graph, target_sh, decl_line,
            )?
            .with_context(|| {
                format!(
                    "Exported symbol '{export_name}' ({target_sh}) in namespace '{ns_key}' has no active StageL Token-Dc decomposition"
                )
            })?;
            let entry = match decoded {
                DecodedGraphEntry::StageROnly => {
                    any_skipped_stager = true;
                    continue;
                }
                DecodedGraphEntry::StageL(e) => e,
            };
            let raw_decl = match entry {
                EitherDeclOrModule::Decl(d) => d,
                EitherDeclOrModule::Module(m) => extract_decl_from_module(
                    m,
                    target_dc,
                    Some(&export_name),
                    target_sh,
                )?,
            };
            let (prepared_decl, orig_name, kind) = prepare_graph_top_decl(
                raw_decl,
                Some(&export_name),
                target_dc,
            )?;
            let owner = GraphDcOwner {
                namespace_key: ns_key.clone(),
                original_name: orig_name.clone(),
                kind: kind.clone(),
            };
            match &kind {
                GraphOwnerKind::Value {
                    ty,
                    stagel_internal,
                } => {
                    ensure!(
                        !prelim_exports.values.contains_key(&orig_name),
                        "Duplicate exported constant '{orig_name}' in namespace '{ns_key}'"
                    );
                    prelim_exports.values.insert(
                        orig_name.clone(),
                        (ty.clone(), Some(target_dc), *stagel_internal),
                    );
                }
                GraphOwnerKind::Routine { sig } => {
                    prelim_exports
                        .routines
                        .entry(orig_name.clone())
                        .or_default()
                        .push(sig.clone());
                }
                GraphOwnerKind::Struct {
                    fields,
                    stagel_internal,
                } => {
                    ensure!(
                        !prelim_exports.structs.contains_key(&orig_name),
                        "Duplicate exported struct '{orig_name}' in namespace '{ns_key}'"
                    );
                    prelim_exports.structs.insert(
                        orig_name.clone(),
                        StructDef {
                            namespace: Some(ns_key.clone()),
                            original_name: orig_name.clone(),
                            fields: fields.clone(),
                            is_pub: true,
                            stagel_internal: *stagel_internal,
                            dc_id: Some(target_dc),
                            span: Span { line: 1, col: 1 },
                        },
                    );
                }
            }
            prelim_exports
                .by_dc
                .insert(target_dc, owner.to_imported_symbol(target_dc));
            dc_owners.insert(target_dc, owner);
            sl3_items.push(prepared_decl);
        }
    }

    if sl3_items.is_empty() && any_skipped_stager {
        bail!(
            "Namespace '{ns_key}' imported by {caller_ns_for_diag} only exports StageR 3 items, which cannot be used by a StageL 3 caller"
        );
    }

    let mut modules = Vec::new();
    if !sl3_items.is_empty() {
        modules.push(Module {
            leading_comments: Vec::new(),
            namespace: Some(ns_segs.to_vec()),
            uses: Vec::new(),
            items: sl3_items,
        });
    }
    Ok((modules, prelim_exports))
}

fn topo_sort_all_modules(
    labels: &[String],
    deps: &[Vec<usize>],
) -> Result<Vec<usize>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Mark {
        Unvisited,
        Visiting,
        Visited,
    }

    fn dfs(
        node: usize,
        labels: &[String],
        deps: &[Vec<usize>],
        marks: &mut [Mark],
        stack: &mut Vec<usize>,
        order: &mut Vec<usize>,
    ) -> Result<()> {
        let mark = *marks.get(node).context("Invalid DFS node")?;
        match mark {
            Mark::Visited => return Ok(()),
            Mark::Visiting => {
                let mut cycle_names = Vec::new();
                for &idx in stack.iter() {
                    if let Some(lbl) = labels.get(idx) {
                        cycle_names.push(lbl.clone());
                    }
                }
                if let Some(lbl) = labels.get(node) {
                    cycle_names.push(lbl.clone());
                }
                bail!(
                    "Cyclic StageL 3 dependency cycle detected: {}",
                    cycle_names.join(" -> ")
                );
            }
            Mark::Unvisited => {}
        }
        if let Some(slot) = marks.get_mut(node) {
            *slot = Mark::Visiting;
        }
        stack.push(node);
        let node_deps =
            deps.get(node).context("Missing DFS dependency list")?;
        for &dep in node_deps {
            dfs(dep, labels, deps, marks, stack, order)?;
        }
        stack.pop();
        if let Some(slot) = marks.get_mut(node) {
            *slot = Mark::Visited;
        }
        order.push(node);
        Ok(())
    }

    let mut marks = vec![Mark::Unvisited; labels.len()];
    let mut stack = Vec::new();
    let mut order = Vec::with_capacity(labels.len());
    for i in 0..labels.len() {
        if marks.get(i) == Some(&Mark::Unvisited) {
            dfs(i, labels, deps, &mut marks, &mut stack, &mut order)?;
        }
    }
    Ok(order)
}

#[derive(Debug, Clone)]
struct CallerSpec {
    module: Module,
    forbid_stagel_internal: bool,
    stage_rank: Option<u8>,
    ordered_stream: bool,
    input_index: usize,
}

/// Links pre-parsed StageL 3 `Module`s against external namespaces and
/// transitive `dc/<shorthand>` Token-Dc helpers in `seed_graph`, returning a
/// topologically ordered [`ValidatedWorkspace`].
pub fn link_parsed_modules_with_seed_graph(
    caller_modules: Vec<Module>,
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    let tagged = caller_modules
        .into_iter()
        .enumerate()
        .map(|(input_index, module)| CallerSpec {
            module,
            forbid_stagel_internal: false,
            stage_rank: None,
            ordered_stream: false,
            input_index,
        })
        .collect();
    link_parsed_modules_with_seed_graph_and_flags(tagged, seed_graph)
}

#[cfg(test)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
mod tests {
    use super::*;
    use crate::support::graph_ledger::single_valued_property_set;
    use crate::support::stagel_dc_alloc::{
        DiscoveredStagelFile, ImplStage, reconcile_stagel_and_csv_in_memory,
    };
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn make_mem_file(
        stage: ImplStage,
        psr4_rel: &str,
        src: &str,
    ) -> DiscoveredStagelFile {
        DiscoveredStagelFile {
            stage,
            disk_path: PathBuf::from(psr4_rel),
            repo_rel_path: format!(
                "src/formats/dcdata/data-src/{}/{psr4_rel}",
                stage.dir_name()
            ),
            psr4_rel_path: psr4_rel.to_owned(),
            raw_bytes: src.as_bytes().to_vec(),
            source: src.to_owned(),
        }
    }

    fn extract_assigned_dc_shorthand(
        source: &str,
        decl_prefix: &str,
    ) -> Result<String> {
        let lines: Vec<&str> = source.lines().collect();
        for pair in lines.windows(2) {
            if pair[1].trim_start().starts_with(decl_prefix) {
                let dc = pair[0]
                    .trim()
                    .strip_prefix(": @dc ")
                    .with_context(|| {
                        format!(
                            "Missing ': @dc ' comment above '{decl_prefix}' (saw '{}')",
                            pair[0]
                        )
                    })?;
                return Ok(dc.to_owned());
            }
        }
        bail!("Declaration '{decl_prefix}' not found in reconciled source")
    }


    #[crate::ctb_test]
    fn test_stager_workspace_linking_and_dc_token_roundtrip() -> Result<()> {
        let scripts = BTreeSet::new();
        let mut files = vec![
            make_mem_file(
                ImplStage::Stage1,
                "std/base_vals.sl3",
                concat!(
                    "ns std/base_vals.\n\n",
                    "pub u64/BASE_OFFSET u64:10.\n",
                    "pub v/u64/addBase u64/x\n",
                    "    wrapAdd /x /BASE_OFFSET.\n",
                ),
            ),
            make_mem_file(
                ImplStage::Stage2,
                "impls_demo/shapes.sr3",
                concat!(
                    "ns impls_demo/shapes.\n",
                    "use std/base_vals: addBase }.\n\n",
                    "pub brand u64/meter.\n",
                    "pub type u64/nonZero.\n",
                    "pub struct rect: meter/w meter/h.\n",
                    "pub enum shape:\n",
                    "    :empty.\n",
                    "    rect/boxShape.\n\n",
                    "pub rect/UNIT_SQUARE structNew rect: w: wrap meter: u64:1 } h: wrap meter: u64:1 } }.\n\n",
                    "pub v/result/nonZero/mkNz u64/n\n",
                    "    if eq /n u64:0\n",
                    "        result/nonZero:err error:parseFailure.\n",
                    "    else\n",
                    "        result/nonZero:ok wrap nonZero: /n.\n\n",
                    "pub v/u64/areaPlusBase shape/sh\n",
                    "    match /sh\n",
                    "        case empty: addBase u64:0.\n",
                    "        case boxShape rect/r: addBase wrapMul unwrap field /r w: } } unwrap field /r h:.\n",
                ),
            ),
        ];

        let (nodes, _alloc, _stats) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        let shapes_src = &files[1].source;
        let meter_dc =
            extract_assigned_dc_shorthand(shapes_src, "pub brand u64/meter")?;
        let nz_dc =
            extract_assigned_dc_shorthand(shapes_src, "pub type u64/nonZero")?;
        let rect_dc =
            extract_assigned_dc_shorthand(shapes_src, "pub struct rect")?;
        let shape_dc =
            extract_assigned_dc_shorthand(shapes_src, "pub enum shape")?;
        let unit_sq_dc =
            extract_assigned_dc_shorthand(shapes_src, "pub rect/UNIT_SQUARE")?;
        let mk_nz_dc = extract_assigned_dc_shorthand(
            shapes_src,
            "pub v/result/nonZero/mkNz",
        )?;
        let area_dc = extract_assigned_dc_shorthand(
            shapes_src,
            "pub v/u64/areaPlusBase",
        )?;

        let single_props = single_valued_property_set();
        let idx =
            SeedGraphIndex::from_nodes_with_single_props(nodes, &single_props);

        let dc_only_caller = format!(
            concat!(
                "ns app/dc_caller.\n\n",
                "pub v/result/u64/runDc u64/raw\n",
                "    test runs direct Dc imports across nominal types and Stage1 dep\n",
                "        in u64:3\n",
                "        out result/u64:ok u64:27\n",
                "    immu dc/{nz}/_checked dc/{mknz}? /raw.\n",
                "    immu dc/{rect}/r1 structNew dc/{rect}: w: wrap dc/{meter}: u64:3 }} h: wrap dc/{meter}: u64:2 }} }}.\n",
                "    immu dc/{shape}/s1 dc/{shape}:boxShape /r1.\n",
                "    immu u64/a1 dc/{area} /s1.\n",
                "    immu u64/a2 dc/{area} dc/{shape}:boxShape /dc/{unit_sq}.\n",
                "    result/u64:ok wrapAdd /a1 /a2.\n",
            ),
            meter = meter_dc,
            nz = nz_dc,
            rect = rect_dc,
            shape = shape_dc,
            unit_sq = unit_sq_dc,
            mknz = mk_nz_dc,
            area = area_dc,
        );
        let tokens = sr3_to_dc_tokens_with_seed_graph(&dc_only_caller, &idx)?;
        let dc_ws = validate_dc_tokens_with_seed_graph(&tokens, &idx)?;
        assert!(dc_ws.modules.len() >= 3);
        let dc_report =
            eval_sr3_inline_tests_with_seed_graph(&dc_only_caller, &idx)?;
        assert_eq!(dc_report.ensure_all_passed()?, 1);

        let helper_src = concat!(
            "ns app/helper.\n",
            "use impls_demo/shapes: meter rect shape areaPlusBase }.\n\n",
            "pub v/u64/scaledArea rect/r u64/k\n",
            "    wrapMul areaPlusBase shape:boxShape /r } } /k.\n",
        );
        let main_src = format!(
            concat!(
                "ns app/main.\n",
                "use app/helper: scaledArea }}.\n",
                "use impls_demo/shapes: meter rect }}.\n\n",
                "pub v/result/u64/compute u64/w u64/h\n",
                "    test combines multi-module use and direct dc linking\n",
                "        in u64:4 u64:5\n",
                "        out result/u64:ok u64:41\n",
                "    immu dc/{nz}/_nz dc/{mknz}? /w.\n",
                "    immu rect/r structNew rect: w: wrap meter: /w }} h: wrap meter: /h }} }}.\n",
                "    immu u64/scaled scaledArea /r u64:1.\n",
                "    immu u64/base dc/{area} dc/{shape}:empty.\n",
                "    result/u64:ok wrapAdd wrapAdd /scaled /base }} unwrap field /dc/{unit_sq} w:.\n",
            ),
            nz = nz_dc,
            mknz = mk_nz_dc,
            area = area_dc,
            shape = shape_dc,
            unit_sq = unit_sq_dc,
        );
        let inputs = [
            ModuleInput {
                source_path: Some("app/helper.sr3"),
                source: helper_src,
            },
            ModuleInput {
                source_path: Some("app/main.sr3"),
                source: &main_src,
            },
        ];
        let ws =
            parse_and_validate_stager_workspace_with_seed_graph(&inputs, &idx)?;
        assert!(ws.modules.len() >= 4);
        let ws_report =
            eval_stager_workspace_inline_tests_with_seed_graph(&inputs, &idx)?;
        assert_eq!(ws_report.ensure_all_passed()?, 1);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_stager_shared_seed_graph_import_and_stage1_internal_gating()
    -> Result<()> {
        let seed_graph = SeedGraphIndex::shared()?;

        let math_exports = seed_graph.resolve_stagel_namespace_exports(&[
            String::from("std"),
            String::from("math"),
        ])?;
        let u8_max_sh = math_exports
            .get("u8Max")
            .and_then(|v| v.first())
            .expect("std/math must export u8Max");
        let good_src = format!(
            "ns app/math_ok.\nuse std/math: u8Max ::.\n\npub v/b/checkMax\n    test imports public u8Max from shared seed graph\n        in.\n        out true\n    eq /u8Max u8/dc/{u8_max_sh}.\n"
        );
        let rep = eval_sr3_inline_tests_with_seed_graph(&good_src, &seed_graph)?;
        assert_eq!(rep.ensure_all_passed()?, 1);

        let bad_use_src = r#"ns app/math_bad_use.
use std/math: modStageLInternal ::.

pub v/u8/bad u8/a u8/rhs
    modStageLInternal /a /rhs.
"#;
        let err_use = parse_and_validate_sr3_module_with_seed_graph(
            bad_use_src,
            &seed_graph,
        )
        .unwrap_err()
        .to_string();
        assert!(
            err_use.contains("StageL-internal"),
            "Expected StageL-internal error for 'use', got: {err_use}"
        );

        let bad_dc_src = r#"ns app/math_bad_dc.

pub v/u8/bad
    dc/l8589978542 u8:7 u8:3.
"#;
        let err_dc = parse_and_validate_sr3_module_with_seed_graph(
            bad_dc_src,
            &seed_graph,
        )
        .unwrap_err()
        .to_string();
        assert!(
            err_dc.contains("StageL-internal"),
            "Expected StageL-internal error for 'dc/...', got: {err_dc}"
        );
        Ok(())
    }
}
