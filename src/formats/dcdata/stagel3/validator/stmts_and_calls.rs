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

//! Routine body, statement, lexical scope, control flow, and overload-aware
//! call validation for StageL 3 (`.sl3`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::super::ast::{
    BlockItem, Expr, RoutineDecl, Span, StageLType, SymbolTarget,
    format_dc_shorthand, is_enclosing_routine_token_dc,
};
use super::consts_and_flow::{
    AssignState, BindingEntry, BindingKind, BodyCtx, NestedVerbSummary,
    VerbTarget,
};
use super::imports_and_decls::{ModuleValidator, format_param_types};
use super::types::{BufPolicy, check_type_well_formed, types_compatible};
use super::workspace::is_stagel_internal_name;
use super::{
    ImportedSymbol, ResolvedCallTarget, ResolvedValueTarget, RoutineSig,
};
use std::collections::{HashMap, HashSet};

impl<'a> ModuleValidator<'a> {
    /// Validates a top-level routine body against its canonicalized parameters
    /// and return type.
    pub(super) fn validate_routine_body(
        &mut self,
        r: &'a RoutineDecl,
        canon_params: &[StageLType],
        canon_ret: &StageLType,
    ) -> Result<()> {
        let mut param_scope = HashMap::new();
        let mut state = AssignState::new();
        for (p, canon_pty) in r.params.iter().zip(canon_params) {
            ensure!(
                !param_scope.contains_key(&p.name)
                    && !self.name_exists_in_local_or_top(&p.name),
                "Parameter '{}' of routine '{}' at {} duplicates/shadows an existing binding or symbol",
                p.name,
                r.name,
                p.span
            );
            let id = self.alloc_binding_id()?;
            state.mark_assigned(id);
            param_scope.insert(
                p.name.clone(),
                BindingEntry {
                    id,
                    kind: BindingKind::Param,
                    ty: canon_pty.clone(),
                    decl_span: p.span,
                },
            );
        }

        self.local_scopes.push(param_scope);
        let mut ctx = BodyCtx::new(canon_ret.clone());
        ctx.self_top_routine = Some((
            r.name.clone(),
            RoutineSig {
                return_type: canon_ret.clone(),
                params: canon_params.to_vec(),
                is_pub: r.is_pub,
                dc_id: r.dc_id,
                may_fault: super::expr_syntactically_contains_fault(&r.body),
            },
        ));
        let body_res = self.check_expr(&r.body, &mut state, &mut ctx);
        self.local_scopes.pop();
        let body_ty = body_res?;

        ensure!(
            types_compatible(&body_ty, canon_ret),
            "Body of routine '{}' at {} evaluates to '{}', expected return type '{}'",
            r.name,
            r.span,
            body_ty,
            canon_ret
        );
        Ok(())
    }

    /// Validates a nested `routine` inside a `do` block and records its
    /// captured reads / nested call graph summary.
    fn validate_nested_routine_at_decl(
        &mut self,
        r: &RoutineDecl,
        nid: usize,
        canon_params: &[StageLType],
        canon_ret: &StageLType,
        enclosing_state: &AssignState,
        outer_ids: &HashSet<usize>,
    ) -> Result<()> {
        ensure!(
            r.tests.is_empty(),
            "Inline 'test' blocks are not allowed on nested routine '{}' at {}",
            r.name,
            r.span
        );

        let saved_pending = std::mem::take(&mut self.pending_nested_calls);
        let mut nested_state = enclosing_state.clone();
        for &oid in outer_ids {
            nested_state.mark_assigned(oid);
        }

        let mut param_scope = HashMap::new();
        for (p, canon_pty) in r.params.iter().zip(canon_params) {
            if self.forbid_stagel_internal && is_stagel_internal_name(&p.name) {
                self.pending_nested_calls = saved_pending;
                bail!(
                    "StageL-internal parameter name '{}' in nested routine '{}' at {} is forbidden",
                    p.name,
                    r.name,
                    p.span
                );
            }
            if param_scope.contains_key(&p.name)
                || self.name_exists_in_local_or_top(&p.name)
            {
                self.pending_nested_calls = saved_pending;
                bail!(
                    "Parameter '{}' of nested routine '{}' at {} duplicates/shadows an existing binding or symbol",
                    p.name,
                    r.name,
                    p.span
                );
            }
            let id = self.alloc_binding_id()?;
            nested_state.mark_assigned(id);
            param_scope.insert(
                p.name.clone(),
                BindingEntry {
                    id,
                    kind: BindingKind::Param,
                    ty: canon_pty.clone(),
                    decl_span: p.span,
                },
            );
        }

        self.local_scopes.push(param_scope);
        let mut ctx =
            BodyCtx::for_nested(canon_ret.clone(), outer_ids.clone());
        let body_res = self.check_expr(&r.body, &mut nested_state, &mut ctx);
        self.local_scopes.pop();
        self.pending_nested_calls = saved_pending;
        let body_ty = body_res?;

        ensure!(
            types_compatible(&body_ty, canon_ret),
            "Body of nested routine '{}' at {} evaluates to '{}', expected return type '{}'",
            r.name,
            r.span,
            body_ty,
            canon_ret
        );

        if let Some(sum) = self.nested_summaries.get_mut(&nid) {
            sum.captured_reads = ctx.captured_reads;
            if *canon_ret != StageLType::Never {
                sum.always_written = ctx.always_written;
            }
            sum.called_nested = ctx.called_nested;
            sum.captures_resolved = true;
        }
        Ok(())
    }

    /// Resolves a variable/constant reference (`ValueRef`), checking definite
    /// assignment, StageL-internal gating, and nested captures.
    pub(super) fn check_value_ref(
        &mut self,
        ty: &Option<StageLType>,
        target: &SymbolTarget,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        match target {
            SymbolTarget::Ident(name) => {
                if self.forbid_stagel_internal && is_stagel_internal_name(name)
                {
                    bail!(
                        "StageL-internal value '{name}' cannot be referenced outside Stage 1 at {span}"
                    );
                }
                if let Some(entry) = self.lookup_local(name).cloned() {
                    if let Some(ann) = ty {
                        let canon_ann = self.check_and_canonicalize_type(
                            ann,
                            BufPolicy::LocalAllowed,
                            false,
                            false,
                            span,
                        )?;
                        ensure!(
                            canon_ann == entry.ty,
                            "Type annotation '{canon_ann}' on reference to '{name}' at {span} does not match declared type '{}'",
                            entry.ty
                        );
                    }
                    ensure!(
                        state.is_assigned(entry.id),
                        "Use of potentially uninitialized variable '{name}' before definite assignment at {span} (declared at {})",
                        entry.decl_span
                    );
                    if ctx.outer_ids.contains(&entry.id)
                        && !ctx.always_written.contains(&entry.id)
                    {
                        ctx.captured_reads.insert(entry.id);
                    }
                    self.value_ref_types
                        .insert((span.line, span.col), entry.ty.clone());
                    return Ok(entry.ty);
                }

                if let Some(resolved) = self.value_candidates.get(name).cloned()
                {
                    if let Some(ann) = ty {
                        let canon_ann = self.canonicalize_type(ann, span)?;
                        ensure!(
                            canon_ann == resolved.ty,
                            "Type annotation '{canon_ann}' on reference to constant '{name}' at {span} does not match declared type '{}'",
                            resolved.ty
                        );
                    }
                    self.resolved_values
                        .insert((span.line, span.col), resolved.clone());
                    self.value_ref_types
                        .insert((span.line, span.col), resolved.ty.clone());
                    return Ok(resolved.ty);
                }

                bail!("Unknown variable or constant '{name}' at {span}");
            }
            SymbolTarget::Dc(dc) => {
                if let Some(val_ty) = self.top_dc_values.get(dc).cloned() {
                    if let Some(orig_name) = self.top_dc_names.get(dc).cloned()
                        && let Some(resolved) =
                            self.value_candidates.get(&orig_name).cloned()
                    {
                        self.resolved_values
                            .insert((span.line, span.col), resolved);
                    }
                    if let Some(ann) = ty {
                        let canon_ann = self.canonicalize_type(ann, span)?;
                        ensure!(
                            canon_ann == val_ty,
                            "Type annotation '{canon_ann}' on Dc reference at {span} does not match constant type '{val_ty}'"
                        );
                    }
                    self.value_ref_types
                        .insert((span.line, span.col), val_ty.clone());
                    return Ok(val_ty);
                }
                if let Some(sym) = self.dc_imports.get(dc).cloned() {
                    match sym {
                        ImportedSymbol::Value {
                            namespace,
                            original_name,
                            ty: val_ty,
                            dc_id,
                        } => {
                            if self.forbid_stagel_internal
                                && is_stagel_internal_name(&original_name)
                            {
                                bail!(
                                    "StageL-internal imported constant '{original_name}' cannot be referenced outside Stage 1 at {span}"
                                );
                            }
                            check_type_well_formed(
                                &val_ty,
                                &self.struct_defs,
                                BufPolicy::Disallowed,
                                span,
                            )?;
                            if let Some(ann) = ty {
                                let canon_ann =
                                    self.canonicalize_type(ann, span)?;
                                ensure!(
                                    canon_ann == val_ty,
                                    "Type annotation '{canon_ann}' on Dc reference to '{original_name}' at {span} does not match constant type '{val_ty}'"
                                );
                            }
                            self.resolved_values.insert(
                                (span.line, span.col),
                                ResolvedValueTarget {
                                    namespace: Some(namespace),
                                    original_name,
                                    ty: val_ty.clone(),
                                    dc_id,
                                },
                            );
                            self.value_ref_types
                                .insert((span.line, span.col), val_ty.clone());
                            return Ok(val_ty);
                        }
                        _ => bail!(
                            "Dc reference at {span} does not refer to a constant value"
                        ),
                    }
                }
                bail!("Unresolved Dc value reference at {span}");
            }
        }
    }

    /// Validates a mutable local declaration (`let TYPE/name [init]`).
    pub(super) fn check_let(
        &mut self,
        ty: &StageLType,
        name: &str,
        init: Option<&Expr>,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        if self.forbid_stagel_internal && is_stagel_internal_name(name) {
            bail!(
                "StageL-internal variable name '{name}' cannot be declared outside Stage 1 at {span}"
            );
        }
        ensure!(
            !self.name_exists_in_local_or_top(name),
            "Local variable '{name}' at {span} duplicates/shadows an existing binding or symbol"
        );

        let canon_ty = self.check_and_canonicalize_type(
            ty,
            BufPolicy::LocalAllowed,
            false,
            false,
            span,
        )?;

        let id = self.alloc_binding_id()?;
        if let Some(init_expr) = init {
            let init_ty = self.check_subexpr(init_expr, state, ctx)?;
            ensure!(
                types_compatible(&init_ty, &canon_ty),
                "Variable '{name}' at {span} has declared type '{canon_ty}', initialized with '{init_ty}'"
            );
            state.mark_assigned(id);
        }

        if let Some(scope) = self.local_scopes.last_mut() {
            scope.insert(
                name.to_owned(),
                BindingEntry {
                    id,
                    kind: BindingKind::Let,
                    ty: canon_ty,
                    decl_span: span,
                },
            );
        }
        Ok(StageLType::Void)
    }

    /// Validates a runtime-immutable local binding (`immu TYPE/name value`).
    pub(super) fn check_local_const(
        &mut self,
        ty: &StageLType,
        name: &str,
        value: &Expr,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        if self.forbid_stagel_internal && is_stagel_internal_name(name) {
            bail!(
                "StageL-internal constant name '{name}' cannot be declared outside Stage 1 at {span}"
            );
        }
        ensure!(
            !self.name_exists_in_local_or_top(name),
            "Local constant '{name}' at {span} duplicates/shadows an existing binding or symbol"
        );

        let canon_ty = self.check_and_canonicalize_type(
            ty,
            BufPolicy::LocalAllowed,
            false,
            false,
            span,
        )?;

        let val_ty = self.check_subexpr(value, state, ctx)?;
        ensure!(
            types_compatible(&val_ty, &canon_ty),
            "Local constant '{name}' at {span} has declared type '{canon_ty}', initialized with '{val_ty}'"
        );

        let id = self.alloc_binding_id()?;
        state.mark_assigned(id);
        if let Some(scope) = self.local_scopes.last_mut() {
            scope.insert(
                name.to_owned(),
                BindingEntry {
                    id,
                    kind: BindingKind::Const,
                    ty: canon_ty,
                    decl_span: span,
                },
            );
        }
        Ok(StageLType::Void)
    }

    /// Validates mutable variable assignment (`set [TYPE/]name value`).
    pub(super) fn check_set(
        &mut self,
        ty: &Option<StageLType>,
        name: &str,
        value: &Expr,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let Some(entry) = self.lookup_local(name).cloned() else {
            if self.value_candidates.contains_key(name) {
                bail!("Cannot reassign module constant '{name}' at {span}");
            }
            bail!("Unknown variable '{name}' in 'set' at {span}");
        };
        match entry.kind {
            BindingKind::Let => {}
            BindingKind::Const => {
                bail!("Cannot reassign immutable constant '{name}' at {span}");
            }
            BindingKind::Param => {
                bail!(
                    "Cannot reassign immutable routine parameter '{name}' at {span}"
                );
            }
        }

        if let Some(ann) = ty {
            let canon_ann = self.check_and_canonicalize_type(
                ann,
                BufPolicy::LocalAllowed,
                false,
                false,
                span,
            )?;
            ensure!(
                canon_ann == entry.ty,
                "Type annotation '{canon_ann}' on 'set' for '{name}' at {span} does not match declared type '{}'",
                entry.ty
            );
        }

        let val_ty = self.check_subexpr(value, state, ctx)?;
        ensure!(
            types_compatible(&val_ty, &entry.ty),
            "Cannot assign value of type '{val_ty}' to variable '{name}' of type '{}' at {span}",
            entry.ty
        );
        state.mark_assigned(entry.id);
        if ctx.outer_ids.contains(&entry.id) {
            ctx.always_written.insert(entry.id);
        }
        Ok(StageLType::Void)
    }

    /// Validates a direct routine call (`SymbolTarget::Ident` or
    /// `SymbolTarget::Dc`), supporting nested routines, overloaded top/imported
    /// routines, and tail-call span tracking.
    pub(super) fn check_call(
        &mut self,
        target: &SymbolTarget,
        args: &[Expr],
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let was_in_tail = ctx.in_tail;
        let mut arg_tys = Vec::with_capacity(args.len());
        for a in args {
            arg_tys.push(self.check_subexpr(a, state, ctx)?);
        }

        match target {
            SymbolTarget::Ident(name) => {
                if self.forbid_stagel_internal && is_stagel_internal_name(name)
                {
                    bail!(
                        "StageL-internal routine '{name}' cannot be called outside Stage 1 at {span}"
                    );
                }

                if let Some(verb) = self.lookup_nested_routine(name).cloned() {
                    verb.sig.check_call_arg_types(
                        &arg_tys,
                        &format!("Nested routine '{name}'"),
                        &format!("nested routine '{name}'"),
                        span,
                    )?;
                    ctx.called_nested.insert(verb.id);
                    self.pending_nested_calls.push((
                        verb.id,
                        span,
                        state.clone(),
                    ));
                    if let Some(summary) =
                        self.nested_summaries.get(&verb.id).cloned()
                        && summary.captures_resolved
                    {
                        for cap_id in &summary.captured_reads {
                            ensure!(
                                state.is_assigned(*cap_id),
                                "Calling nested routine '{name}' at {span} before captured 'let' variable is definitely assigned"
                            );
                            if ctx.outer_ids.contains(cap_id)
                                && !ctx.always_written.contains(cap_id)
                            {
                                ctx.captured_reads.insert(*cap_id);
                            }
                        }
                        for &written_id in &summary.always_written {
                            state.mark_assigned(written_id);
                            ctx.always_written.insert(written_id);
                        }
                    }
                    if was_in_tail {
                        self.tail_calls.insert((span.line, span.col));
                    }
                    return Ok(verb.sig.return_type);
                }

                if self.routine_candidates.contains_key(name) {
                    return self.resolve_ident_overload_call(
                        name,
                        &arg_tys,
                        was_in_tail,
                        span,
                    );
                }

                bail!("Unknown routine '{name}' at {span}");
            }
            SymbolTarget::Dc(dc) => {
                if is_enclosing_routine_token_dc(self.syntax_resolver, *dc) {
                    let Some((orig_name, sig)) = ctx.self_top_routine.clone()
                    else {
                        bail!(
                            "'rec' / 'dc/{}' recursive call at {span} is only allowed inside a routine body",
                            format_dc_shorthand(*dc)
                        );
                    };
                    if self.forbid_stagel_internal && sig.may_fault {
                        bail!(
                            "Faulting routine '{orig_name}' cannot be called in total Stage 2 module at {span}"
                        );
                    }
                    sig.check_call_arg_types(
                        &arg_tys,
                        &format!("Self-recursive call to '{orig_name}'"),
                        &format!("self-call to '{orig_name}'"),
                        span,
                    )?;
                    self.resolved_calls.insert(
                        (span.line, span.col),
                        ResolvedCallTarget {
                            namespace: None,
                            routine_name: orig_name,
                            sig: sig.clone(),
                        },
                    );
                    if was_in_tail {
                        self.tail_calls.insert((span.line, span.col));
                    }
                    return Ok(sig.return_type);
                }

                if let Some(sig) = self.top_dc_routines.get(dc).cloned() {
                    let orig_name = self
                        .top_dc_names
                        .get(dc)
                        .cloned()
                        .with_context(|| {
                            format!(
                                "Internal error: missing top-level routine name for 'dc/{}' at {span}",
                                format_dc_shorthand(*dc)
                            )
                        })?;
                    if self.forbid_stagel_internal && sig.may_fault {
                        bail!(
                            "Faulting routine '{orig_name}' cannot be called in total Stage 2 module at {span}"
                        );
                    }
                    sig.check_call_arg_types(
                        &arg_tys,
                        "Routine Dc reference",
                        "Dc call",
                        span,
                    )?;
                    self.resolved_calls.insert(
                        (span.line, span.col),
                        ResolvedCallTarget {
                            namespace: None,
                            routine_name: orig_name,
                            sig: sig.clone(),
                        },
                    );
                    if was_in_tail {
                        self.tail_calls.insert((span.line, span.col));
                    }
                    return Ok(sig.return_type);
                }

                if let Some(sym) = self.dc_imports.get(dc).cloned() {
                    match sym {
                        ImportedSymbol::Routine {
                            namespace,
                            original_name,
                            sig,
                        } => {
                            if self.forbid_stagel_internal
                                && is_stagel_internal_name(&original_name)
                            {
                                bail!(
                                    "StageL-internal routine '{original_name}' cannot be called outside Stage 1 at {span}"
                                );
                            }
                            if self.forbid_stagel_internal && sig.may_fault {
                                bail!(
                                    "Faulting routine '{original_name}' cannot be called in total Stage 2 module at {span}"
                                );
                            }
                            check_type_well_formed(
                                &sig.return_type,
                                &self.struct_defs,
                                BufPolicy::Disallowed,
                                span,
                            )?;
                            for pty in &sig.params {
                                check_type_well_formed(
                                    pty,
                                    &self.struct_defs,
                                    BufPolicy::Disallowed,
                                    span,
                                )?;
                            }
                            sig.check_call_arg_types(
                                &arg_tys,
                                &format!("Imported routine '{original_name}'"),
                                &format!("'{original_name}'"),
                                span,
                            )?;
                            self.resolved_calls.insert(
                                (span.line, span.col),
                                ResolvedCallTarget {
                                    namespace: Some(namespace),
                                    routine_name: original_name,
                                    sig: sig.clone(),
                                },
                            );
                            if was_in_tail {
                                self.tail_calls.insert((span.line, span.col));
                            }
                            return Ok(sig.return_type);
                        }
                        _ => bail!(
                            "Dc reference at {span} does not refer to a routine"
                        ),
                    }
                }

                bail!("Unresolved Dc routine call at {span}");
            }
        }
    }

    /// Resolves a routine call or StageL 3 overloaded operator against
    /// `self.routine_candidates`, enforcing `forbid_stagel_internal` /
    /// `may_fault` totality and recording `resolved_calls` / `tail_calls`.
    pub(super) fn resolve_ident_overload_call(
        &mut self,
        name: &str,
        arg_tys: &[StageLType],
        was_in_tail: bool,
        span: Span,
    ) -> Result<StageLType> {
        let Some(cands) = self.routine_candidates.get(name).cloned() else {
            bail!("Unknown routine '{name}' at {span}");
        };
        let Some(first_cand) = cands.first() else {
            bail!("Unknown routine '{name}' at {span}");
        };
        let expected_arity = first_cand.sig.params.len();
        ensure!(
            arg_tys.len() == expected_arity,
            "Routine '{name}' at {span} expects {expected_arity} argument(s), found {}",
            arg_tys.len()
        );

        let matches: Vec<&ResolvedCallTarget> = cands
            .iter()
            .filter(|cand| cand.sig.matches_arg_types(arg_tys))
            .collect();

        if matches.is_empty() {
            let sigs_desc = cands
                .iter()
                .map(|c| {
                    format!(
                        "({}) -> {}",
                        format_param_types(&c.sig.params),
                        c.sig.return_type
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            bail!(
                "No matching overload for routine '{name}' at {span} with argument types ({}) (Call argument type mismatch; available signatures: {sigs_desc})",
                format_param_types(arg_tys)
            );
        }
        if matches.len() > 1 {
            bail!(
                "Ambiguous call to overloaded routine '{name}' at {span} with argument types ({})",
                format_param_types(arg_tys)
            );
        }
        let Some(winner) = matches.first().copied() else {
            bail!("Internal empty overload match for '{name}'");
        };
        if self.forbid_stagel_internal
            && (is_stagel_internal_name(&winner.routine_name)
                || winner.sig.may_fault)
        {
            bail!(
                "Faulting or StageL-internal routine '{}' cannot be called in total Stage 2 module at {span}",
                winner.routine_name
            );
        }
        self.resolved_calls
            .insert((span.line, span.col), winner.clone());
        if was_in_tail {
            self.tail_calls.insert((span.line, span.col));
        }
        Ok(winner.sig.return_type.clone())
    }

    /// Validates a two-phase `do ... ::` lexical block, pre-declaring nested
    /// routines, tracking statement flow, and checking transitive nested read
    /// initialization invariants.
    #[allow(
        clippy::too_many_lines,
        reason = "Two-phase block scoping, nested capture verification, and cleanup"
    )]
    pub(super) fn check_block(
        &mut self,
        stmts: &[BlockItem],
        _span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let exprs: Vec<&Expr> = stmts
            .iter()
            .filter_map(|item| match item {
                BlockItem::Expr(e) => Some(e),
                BlockItem::Comment(_) => None,
            })
            .collect();

        if exprs.is_empty() {
            return Ok(StageLType::Void);
        }

        let block_in_tail = ctx.in_tail;
        let saved_pending = std::mem::take(&mut self.pending_nested_calls);
        self.local_scopes.push(HashMap::new());
        self.routine_scopes.push(HashMap::new());

        let block_res: Result<StageLType> = (|| {
            let mut pre_routines: Vec<(usize, &RoutineDecl)> = Vec::new();
            let mut decl_ids_by_pos: HashMap<usize, usize> = HashMap::new();

            // Phase 1: Pre-declare all nested routines in this block.
            for (idx, e) in exprs.iter().enumerate() {
                let Expr::RoutineDecl(r) = *e else {
                    continue;
                };
                if self.forbid_stagel_internal
                    && is_stagel_internal_name(&r.name)
                {
                    bail!(
                        "StageL-internal nested routine '{}' cannot be declared outside Stage 1 at {}",
                        r.name,
                        r.span
                    );
                }
                ensure!(
                    !r.is_pub && !r.pub_dc_syntax && r.dc_id.is_none(),
                    "Nested routine '{}' at {} cannot carry 'pub' or Dc annotations",
                    r.name,
                    r.span
                );
                ensure!(
                    !self.name_exists_in_local_or_top(&r.name),
                    "Nested routine '{}' at {} duplicates/shadows an existing binding, routine, or import",
                    r.name,
                    r.span
                );

                let canon_ret = self.check_and_canonicalize_type(
                    &r.return_type,
                    BufPolicy::LocalAllowed,
                    true,
                    true,
                    r.span,
                )?;
                let mut seen_params = HashSet::new();
                let mut param_tys = Vec::with_capacity(r.params.len());
                for p in &r.params {
                    if self.forbid_stagel_internal
                        && is_stagel_internal_name(&p.name)
                    {
                        bail!(
                            "StageL-internal parameter name '{}' in nested routine '{}' at {} is forbidden",
                            p.name,
                            r.name,
                            p.span
                        );
                    }
                    ensure!(
                        seen_params.insert(p.name.clone()),
                        "Duplicate parameter '{}' in nested routine '{}' at {}",
                        p.name,
                        r.name,
                        p.span
                    );
                    let canon_pty = self.check_and_canonicalize_type(
                        &p.ty,
                        BufPolicy::LocalAllowed,
                        false,
                        false,
                        p.span,
                    )?;
                    param_tys.push(canon_pty);
                }

                let nid = self.alloc_binding_id()?;
                self.nested_summaries
                    .insert(nid, NestedVerbSummary::default());
                if let Some(scope) = self.routine_scopes.last_mut() {
                    scope.insert(
                        r.name.clone(),
                        VerbTarget {
                            id: nid,
                            sig: RoutineSig {
                                return_type: canon_ret,
                                params: param_tys,
                                is_pub: false,
                                dc_id: r.dc_id,
                                may_fault:
                                    super::expr_syntactically_contains_fault(
                                        &r.body,
                                    ),
                            },
                        },
                    );
                }
                decl_ids_by_pos.insert(idx, nid);
                pre_routines.push((nid, r));
            }

            // Phase 2: Validate statements sequentially in lexical order.
            let mut last_ty = StageLType::Void;
            let mut terminated = false;
            for (idx, e) in exprs.iter().enumerate() {
                let is_last = idx.checked_add(1) == Some(exprs.len());
                if let Expr::RoutineDecl(r) = *e {
                    ctx.in_tail = false;
                    let nid = decl_ids_by_pos
                        .get(&idx)
                        .copied()
                        .context("Missing pre-registered nested routine ID")?;
                    let sig = self
                        .routine_scopes
                        .last()
                        .and_then(|s| s.get(&r.name))
                        .map(|v| v.sig.clone())
                        .context("Missing pre-registered nested routine sig")?;
                    let outer_ids: HashSet<usize> = self
                        .local_scopes
                        .iter()
                        .flat_map(|s| s.values().map(|entry| entry.id))
                        .collect();
                    self.validate_nested_routine_at_decl(
                        r,
                        nid,
                        &sig.params,
                        &sig.return_type,
                        state,
                        &outer_ids,
                    )?;
                    self.expr_types
                        .insert((r.span.line, r.span.col), StageLType::Void);
                    if is_last {
                        last_ty = StageLType::Void;
                    }
                } else {
                    ctx.in_tail = block_in_tail && is_last;
                    let ety = self.check_expr(e, state, ctx)?;
                    if ety == StageLType::Never {
                        terminated = true;
                    }
                    if is_last {
                        last_ty = ety;
                    }
                }
            }

            // Propagate captured reads across nested-to-nested calls before
            // verifying every pending call site in this block.
            let summary_ids: Vec<usize> =
                self.nested_summaries.keys().copied().collect();
            loop {
                let mut changed = false;
                for &id in &summary_ids {
                    let Some(cur) = self.nested_summaries.get(&id).cloned()
                    else {
                        continue;
                    };
                    let mut extra_reads = Vec::new();
                    for &callee in &cur.called_nested {
                        if let Some(callee_sum) =
                            self.nested_summaries.get(&callee)
                        {
                            for &rid in &callee_sum.captured_reads {
                                if !cur.captured_reads.contains(&rid) {
                                    extra_reads.push(rid);
                                }
                            }
                        }
                    }
                    if !extra_reads.is_empty()
                        && let Some(slot) = self.nested_summaries.get_mut(&id)
                    {
                        slot.captured_reads.extend(extra_reads);
                        changed = true;
                    }
                }
                if !changed {
                    break;
                }
            }

            let pending = std::mem::take(&mut self.pending_nested_calls);
            let mut called_nids = HashSet::new();
            for (nid, call_span, assign_at_call) in pending {
                called_nids.insert(nid);
                if let Some(summary) = self.nested_summaries.get(&nid) {
                    for &req_id in &summary.captured_reads {
                        ensure!(
                            assign_at_call.is_assigned(req_id),
                            "Nested routine called at {call_span} reads enclosing variable that may be uninitialized at this call site"
                        );
                        if ctx.outer_ids.contains(&req_id)
                            && !ctx.always_written.contains(&req_id)
                        {
                            ctx.captured_reads.insert(req_id);
                        }
                    }
                }
            }

            for (nid, r) in pre_routines {
                if !called_nids.contains(&nid)
                    && let Some(sum) = self.nested_summaries.get(&nid)
                {
                    for &cap_id in &sum.captured_reads {
                        if Self::lookup_is_declared_in_scope(
                            self.local_scopes.last(),
                            cap_id,
                        ) && !state.is_assigned(cap_id)
                        {
                            bail!(
                                "Nested routine '{}' at {} reads uninitialized 'let' variable",
                                r.name,
                                r.span
                            );
                        }
                    }
                }
            }

            Ok(if terminated {
                StageLType::Never
            } else {
                last_ty
            })
        })();

        ctx.in_tail = block_in_tail;
        self.pending_nested_calls = saved_pending;
        self.routine_scopes.pop();
        self.local_scopes.pop();

        block_res
    }

    /// Validates an `if COND THEN ELSE` branch expression with 4-way `never`
    /// unification and path-sensitive flow intersection.
    pub(super) fn check_if(
        &mut self,
        cond: &Expr,
        then_branch: &Expr,
        else_branch: &Expr,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let cond_ty = self.check_subexpr(cond, state, ctx)?;
        ensure!(
            cond_ty == StageLType::B || cond_ty == StageLType::Never,
            "'if' condition must have type 'b', found '{cond_ty}' at {span}"
        );

        let mut then_state = state.clone();
        let mut then_ctx = ctx.fork_child(ctx.in_tail, ctx.loop_depth);
        let then_ty =
            self.check_expr(then_branch, &mut then_state, &mut then_ctx)?;

        let mut else_state = state.clone();
        let mut else_ctx = ctx.fork_child(ctx.in_tail, ctx.loop_depth);
        let else_ty =
            self.check_expr(else_branch, &mut else_state, &mut else_ctx)?;

        ctx.captured_reads.extend(then_ctx.captured_reads);
        ctx.captured_reads.extend(else_ctx.captured_reads);
        ctx.called_nested.extend(then_ctx.called_nested);
        ctx.called_nested.extend(else_ctx.called_nested);

        match (then_ty == StageLType::Never, else_ty == StageLType::Never) {
            (true, true) => {
                then_state.intersect_with(&else_state);
                *state = then_state;
                Ok(StageLType::Never)
            }
            (true, false) => {
                *state = else_state;
                ctx.always_written.extend(else_ctx.always_written);
                Ok(else_ty)
            }
            (false, true) => {
                *state = then_state;
                ctx.always_written.extend(then_ctx.always_written);
                Ok(then_ty)
            }
            (false, false) => {
                ensure!(
                    then_ty == else_ty,
                    "'if' branches have mismatched types '{then_ty}' and '{else_ty}' at {span}"
                );
                then_state.intersect_with(&else_state);
                *state = then_state;
                for id in &then_ctx.always_written {
                    if else_ctx.always_written.contains(id) {
                        ctx.always_written.insert(*id);
                    }
                }
                Ok(then_ty)
            }
        }
    }

    /// Validates a pre-test `while COND BODY` loop.
    pub(super) fn check_while(
        &mut self,
        cond: &Expr,
        body: &Expr,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let cond_ty = self.check_subexpr(cond, state, ctx)?;
        ensure!(
            cond_ty == StageLType::B || cond_ty == StageLType::Never,
            "'while' condition must have type 'b', found '{cond_ty}' at {span}"
        );

        let mut body_state = state.clone();
        let next_depth = ctx
            .loop_depth
            .checked_add(1)
            .context("Loop nesting depth overflow")?;
        let mut body_ctx = ctx.fork_child(false, next_depth);
        let body_ty = self.check_expr(body, &mut body_state, &mut body_ctx)?;
        ctx.captured_reads.extend(body_ctx.captured_reads);
        ctx.called_nested.extend(body_ctx.called_nested);

        ensure!(
            body_ty == StageLType::Void || body_ty == StageLType::Never,
            "'while' body must have type 'void', found '{body_ty}' at {span}"
        );
        Ok(StageLType::Void)
    }

    /// Validates an immutable `foreach T/elem LIST BODY` loop over `l/T`.
    pub(super) fn check_foreach(
        &mut self,
        elem_ty: &StageLType,
        elem_name: &str,
        list: &Expr,
        body: &Expr,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        if self.forbid_stagel_internal && is_stagel_internal_name(elem_name) {
            bail!(
                "StageL-internal loop variable '{elem_name}' cannot be declared outside Stage 1 at {span}"
            );
        }
        ensure!(
            !self.name_exists_in_local_or_top(elem_name),
            "Loop variable '{elem_name}' at {span} duplicates/shadows an existing binding or symbol"
        );

        let canon_elem = self.check_and_canonicalize_type(
            elem_ty,
            BufPolicy::Disallowed,
            false,
            false,
            span,
        )?;

        let list_ty = self.check_subexpr(list, state, ctx)?;
        if list_ty != StageLType::Never {
            ensure!(
                list_ty == StageLType::List(Box::new(canon_elem.clone())),
                "'foreach' requires sequence 'l/{canon_elem}', found '{list_ty}' at {span}"
            );
        }

        let elem_id = self.alloc_binding_id()?;
        let mut loop_scope = HashMap::new();
        loop_scope.insert(
            elem_name.to_owned(),
            BindingEntry {
                id: elem_id,
                kind: BindingKind::Const,
                ty: canon_elem,
                decl_span: span,
            },
        );

        let mut body_state = state.clone();
        body_state.mark_assigned(elem_id);
        let next_depth = ctx
            .loop_depth
            .checked_add(1)
            .context("Loop nesting depth overflow")?;
        let mut body_ctx = ctx.fork_child(false, next_depth);

        self.local_scopes.push(loop_scope);
        let body_res = self.check_expr(body, &mut body_state, &mut body_ctx);
        self.local_scopes.pop();
        ctx.captured_reads.extend(body_ctx.captured_reads);
        ctx.called_nested.extend(body_ctx.called_nested);
        let body_ty = body_res?;

        ensure!(
            body_ty == StageLType::Void || body_ty == StageLType::Never,
            "'foreach' body must have type 'void', found '{body_ty}' at {span}"
        );
        Ok(StageLType::Void)
    }

    /// Validates `ret` / `return [EXPR]`.
    pub(super) fn check_return(
        &mut self,
        value: Option<&Expr>,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let Some(val_expr) = value else {
            ensure!(
                ctx.return_type == StageLType::Void
                    || ctx.return_type == StageLType::Never,
                "Bare 'return' at {span} is only allowed in 'void' routines (expected '{}')",
                ctx.return_type
            );
            return Ok(StageLType::Never);
        };

        let prev_tail = ctx.in_tail;
        ctx.in_tail = true;
        let val_res = self.check_expr(val_expr, state, ctx);
        ctx.in_tail = prev_tail;
        let val_ty = val_res?;

        ensure!(
            types_compatible(&val_ty, &ctx.return_type),
            "'return' expression at {span} evaluates to '{val_ty}', expected routine return type '{}'",
            ctx.return_type
        );
        Ok(StageLType::Never)
    }
}
