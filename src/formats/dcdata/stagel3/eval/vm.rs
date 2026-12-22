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

//! Workspace runtime VM, lexical environments, tail-call trampoline, and
//! expression evaluator for StageL 3 (`.sl3`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::super::ast::{
    BinaryOp, BlockItem, Expr, RoutineDecl, Span, StageLType, SymbolTarget,
    TestCase, TestExpected, TopDecl, TopValueDecl,
};
use super::super::validator::{
    ImportedSymbol, RoutineKey, ValidatedModule, ValidatedWorkspace, ValueKey,
};
use super::ops::{
    eval_binary, eval_bitcast, eval_conv, eval_ternary, eval_unary,
};
use super::{
    BufStorage, EvalConfig, RoutineOutcome, TestCaseReport, TestSuiteReport,
    Value,
};
use crate::DcChar;

type Cell = Rc<RefCell<Option<Value>>>;
type TypeKey = (Option<String>, String);

#[derive(Debug, Clone)]
pub(super) struct LexFrame {
    parent: Option<Rc<LexFrame>>,
    pub(super) vars: HashMap<String, Cell>,
    nested_verbs: Option<Rc<RefCell<HashMap<String, ClosureVerb>>>>,
}

impl LexFrame {
    pub(super) fn new(parent: Option<Rc<LexFrame>>) -> Self {
        Self {
            parent,
            vars: HashMap::new(),
            nested_verbs: None,
        }
    }

    fn with_capacity(parent: Option<Rc<LexFrame>>, vars_cap: usize) -> Self {
        Self {
            parent,
            vars: HashMap::with_capacity(vars_cap),
            nested_verbs: None,
        }
    }

    fn lookup_var(&self, name: &str) -> Option<Cell> {
        if let Some(c) = self.vars.get(name) {
            return Some(Rc::clone(c));
        }
        let mut cur = self.parent.as_deref();
        while let Some(fr) = cur {
            if let Some(c) = fr.vars.get(name) {
                return Some(Rc::clone(c));
            }
            cur = fr.parent.as_deref();
        }
        None
    }

    fn lookup_nested_verb(&self, name: &str) -> Option<ClosureVerb> {
        if let Some(ref map_rc) = self.nested_verbs
            && let Some(v) = map_rc.borrow().get(name)
        {
            return Some(v.clone());
        }
        let mut cur = self.parent.as_deref();
        while let Some(fr) = cur {
            if let Some(ref map_rc) = fr.nested_verbs
                && let Some(v) = map_rc.borrow().get(name)
            {
                return Some(v.clone());
            }
            cur = fr.parent.as_deref();
        }
        None
    }
}

#[derive(Debug, Clone)]
pub(super) struct ClosureVerb {
    decl: Rc<RoutineDecl>,
    module_idx: usize,
    captured_frame: Rc<LexFrame>,
}

#[derive(Debug, Clone)]
pub(super) enum CallableRoutine {
    Top { module_idx: usize, key: RoutineKey },
    Nested(ClosureVerb),
}

pub(super) enum EvalSignal {
    Value(Value),
    Return(Value),
    Break,
    Continue,
    TailCall {
        callee: CallableRoutine,
        args: Vec<Value>,
    },
    Fault(String),
}

#[derive(Debug, Clone)]
enum ResolvedDcImportTarget {
    Value { module_idx: usize, key: ValueKey },
    Routine { module_idx: usize, key: RoutineKey },
}

pub(super) struct ModuleRuntime {
    #[allow(dead_code, reason = "Retained for diagnostics and debugging")]
    pub(super) namespace_key: Option<String>,
    pub(super) constants: HashMap<ValueKey, Value>,
    pub(super) dc_constants: HashMap<DcChar, ValueKey>,
    pub(super) routines: HashMap<RoutineKey, Rc<RoutineDecl>>,
    pub(super) dc_routines: HashMap<DcChar, RoutineKey>,
    pub(super) resolved_values: HashMap<(usize, usize), (usize, ValueKey)>,
    pub(super) resolved_calls: HashMap<(usize, usize), (usize, RoutineKey)>,
    pub(super) resolved_structs: HashMap<(usize, usize), TypeKey>,
    pub(super) dc_structs: HashMap<DcChar, TypeKey>,
    pub(super) local_structs: HashMap<String, TypeKey>,
    imports_by_dc: HashMap<DcChar, ResolvedDcImportTarget>,
}

/// Multi-module StageL 3 runtime VM supporting cross-namespace calls, constant
/// evaluation, tail-call trampolining, and inline `test` execution.
pub struct StageLWorkspaceVm {
    pub(super) modules: Vec<ModuleRuntime>,
    #[allow(dead_code, reason = "Retained for namespace lookup diagnostics")]
    ns_to_indices: HashMap<String, Vec<usize>>,
    pub(super) config: EvalConfig,
}

impl StageLWorkspaceVm {
    /// Initializes a workspace VM from validated modules, eagerly evaluating all
    /// top-level `const` and `pub` constant initializers in topological order.
    pub fn from_validated_workspace(
        ws: &ValidatedWorkspace,
        config: EvalConfig,
    ) -> Result<Self> {
        let lowered_ws = ws.lowered_for_execution();
        Self::from_prelowered_workspace(&lowered_ws, config)
    }

    /// Initializes a workspace VM from an already execution-lowered workspace.
    pub(crate) fn from_prelowered_workspace(
        ws: &ValidatedWorkspace,
        config: EvalConfig,
    ) -> Result<Self> {
        let mut ns_to_indices: HashMap<String, Vec<usize>> = HashMap::new();
        for (idx, vm) in ws.modules.iter().enumerate() {
            if let Some(ref key) = vm.namespace_key {
                ns_to_indices.entry(key.clone()).or_default().push(idx);
            }
        }

        let mut vm_state = Self {
            modules: Vec::with_capacity(ws.modules.len()),
            ns_to_indices,
            config,
        };

        for (mod_idx, vm) in ws.modules.iter().enumerate() {
            let (runtime, pending_consts) = build_module_runtime(
                &vm_state.ns_to_indices,
                &vm_state.modules,
                mod_idx,
                vm,
            )?;
            vm_state.modules.push(runtime);
            eval_pending_constants(&mut vm_state, mod_idx, &pending_consts)?;
        }

        Ok(vm_state)
    }

    /// Runs all inline `test` cases across `ws` in parallel across worker threads,
    /// returning `TestCaseReport`s in exact deterministic declaration order.
    pub fn run_all_tests_parallel(
        ws: &ValidatedWorkspace,
        config: EvalConfig,
    ) -> Result<TestSuiteReport> {
        #[derive(Clone)]
        enum SyncValue {
            Bool(bool),
            U8(u8),
            I32(i32),
            U32(u32),
            I64(i64),
            U64(u64),
            Void,
            List(Vec<Self>),
            Buf { elems: Vec<Self>, frozen: bool },
            Tuple(Vec<Self>),
            Struct {
                type_key: (Option<String>, String),
                fields: Vec<Self>,
            },
        }

        impl SyncValue {
            fn from_value(val: &Value) -> Self {
                match val {
                    Value::Bool(v) => Self::Bool(*v),
                    Value::U8(v) => Self::U8(*v),
                    Value::I32(v) => Self::I32(*v),
                    Value::U32(v) => Self::U32(*v),
                    Value::I64(v) => Self::I64(*v),
                    Value::U64(v) => Self::U64(*v),
                    Value::Void => Self::Void,
                    Value::List(xs) => {
                        Self::List(xs.iter().map(Self::from_value).collect())
                    }
                    Value::Buf(b) => {
                        let br = b.borrow();
                        Self::Buf {
                            elems: br
                                .elems
                                .iter()
                                .map(Self::from_value)
                                .collect(),
                            frozen: br.frozen,
                        }
                    }
                    Value::Tuple(xs) => {
                        Self::Tuple(xs.iter().map(Self::from_value).collect())
                    }
                    Value::Struct { type_key, fields } => Self::Struct {
                        type_key: type_key.clone(),
                        fields: fields.iter().map(Self::from_value).collect(),
                    },
                }
            }

            fn to_value(&self) -> Value {
                match self {
                    Self::Bool(v) => Value::Bool(*v),
                    Self::U8(v) => Value::U8(*v),
                    Self::I32(v) => Value::I32(*v),
                    Self::U32(v) => Value::U32(*v),
                    Self::I64(v) => Value::I64(*v),
                    Self::U64(v) => Value::U64(*v),
                    Self::Void => Value::Void,
                    Self::List(xs) => Value::List(Rc::new(
                        xs.iter().map(Self::to_value).collect(),
                    )),
                    Self::Buf { elems, frozen } => {
                        Value::Buf(Rc::new(RefCell::new(BufStorage {
                            elems: elems.iter().map(Self::to_value).collect(),
                            frozen: *frozen,
                        })))
                    }
                    Self::Tuple(xs) => Value::Tuple(Rc::new(
                        xs.iter().map(Self::to_value).collect(),
                    )),
                    Self::Struct { type_key, fields } => Value::Struct {
                        type_key: type_key.clone(),
                        fields: Rc::new(
                            fields.iter().map(Self::to_value).collect(),
                        ),
                    },
                }
            }
        }

        struct SyncModuleSnapshot<'a> {
            namespace_key: Option<String>,
            constants: HashMap<ValueKey, SyncValue>,
            dc_constants: &'a HashMap<DcChar, ValueKey>,
            routines: HashMap<RoutineKey, RoutineDecl>,
            dc_routines: &'a HashMap<DcChar, RoutineKey>,
            resolved_values: &'a HashMap<(usize, usize), (usize, ValueKey)>,
            resolved_calls: &'a HashMap<(usize, usize), (usize, RoutineKey)>,
            resolved_structs: &'a HashMap<(usize, usize), TypeKey>,
            dc_structs: &'a HashMap<DcChar, TypeKey>,
            local_structs: &'a HashMap<String, TypeKey>,
            imports_by_dc: &'a HashMap<DcChar, ResolvedDcImportTarget>,
        }

        struct TestWorkItem<'a> {
            mod_idx: usize,
            namespace: Option<String>,
            routine: &'a RoutineDecl,
            rkey: RoutineKey,
            block_label: Option<String>,
            case_idx: usize,
            tc: &'a TestCase,
        }

        let base_vm = Self::from_validated_workspace(ws, config)?;

        let mut items = Vec::new();
        for (mod_idx, vm) in ws.modules.iter().enumerate() {
            for decl in &vm.module.items {
                let TopDecl::Routine(r) = decl else {
                    continue;
                };
                if r.tests.is_empty() {
                    continue;
                }
                let rkey = vm.routine_key(r);
                for tb in &r.tests {
                    for (case_idx, tc) in tb.cases.iter().enumerate() {
                        items.push(TestWorkItem {
                            mod_idx,
                            namespace: vm.namespace_key.clone(),
                            routine: r,
                            rkey: rkey.clone(),
                            block_label: tb.label.clone(),
                            case_idx,
                            tc,
                        });
                    }
                }
            }
        }

        if items.is_empty() {
            return Ok(TestSuiteReport::default());
        }

        #[cfg(target_pointer_width = "32")]
        let worker_count = 1usize;
        #[cfg(not(target_pointer_width = "32"))]
        // Reason for fallback: defaults to single-threaded execution if OS parallelism query fails.
        let worker_count = std::thread::available_parallelism()
            .map(std::num::NonZeroUsize::get)
            .unwrap_or(1)
            .min(8)
            .min(items.len());

        if worker_count <= 1 || items.len() <= 16 {
            return base_vm.run_all_tests(ws);
        }

        let snapshots: Vec<SyncModuleSnapshot<'_>> = base_vm
            .modules
            .iter()
            .map(|m| SyncModuleSnapshot {
                namespace_key: m.namespace_key.clone(),
                constants: m
                    .constants
                    .iter()
                    .map(|(k, v)| (k.clone(), SyncValue::from_value(v)))
                    .collect(),
                dc_constants: &m.dc_constants,
                routines: m
                    .routines
                    .iter()
                    .map(|(k, v)| (k.clone(), (**v).clone()))
                    .collect(),
                dc_routines: &m.dc_routines,
                resolved_values: &m.resolved_values,
                resolved_calls: &m.resolved_calls,
                resolved_structs: &m.resolved_structs,
                dc_structs: &m.dc_structs,
                local_structs: &m.local_structs,
                imports_by_dc: &m.imports_by_dc,
            })
            .collect();
        let ns_to_indices_ref = &base_vm.ns_to_indices;
        let snapshots_ref = snapshots.as_slice();
        let next_idx = std::sync::atomic::AtomicUsize::new(0);
        let items_ref = items.as_slice();
        let next_ref = &next_idx;

        let thread_batches: Vec<Result<Vec<(usize, TestCaseReport)>>> =
            std::thread::scope(|scope| -> Result<Vec<Result<Vec<(usize, TestCaseReport)>>>> {
                let mut handles = Vec::with_capacity(worker_count);
                for _ in 0..worker_count {
                    handles.push(
                        std::thread::Builder::new()
                            .stack_size(16_777_216)
                            .spawn_scoped(
                                scope,
                                move || -> Result<Vec<(usize, TestCaseReport)>> {
                                    let first_idx = next_ref.fetch_add(
                                        1,
                                        std::sync::atomic::Ordering::Relaxed,
                                    );
                                    let Some(first_item) = items_ref.get(first_idx)
                                    else {
                                        return Ok(Vec::new());
                                    };
                                    let local_modules: Vec<ModuleRuntime> = snapshots_ref
                                        .iter()
                                        .map(|s| ModuleRuntime {
                                            namespace_key: s.namespace_key.clone(),
                                            constants: s
                                                .constants
                                                .iter()
                                                .map(|(k, v)| (k.clone(), v.to_value()))
                                                .collect(),
                                            dc_constants: s.dc_constants.clone(),
                                            routines: s
                                                .routines
                                                .iter()
                                                .map(|(k, v)| (k.clone(), Rc::new(v.clone())))
                                                .collect(),
                                            dc_routines: s.dc_routines.clone(),
                                            resolved_values: s.resolved_values.clone(),
                                            resolved_calls: s.resolved_calls.clone(),
                                            resolved_structs: s.resolved_structs.clone(),
                                            dc_structs: s.dc_structs.clone(),
                                            local_structs: s.local_structs.clone(),
                                            imports_by_dc: s.imports_by_dc.clone(),
                                        })
                                        .collect();
                                    let local_vm = Self {
                                        modules: local_modules,
                                        ns_to_indices: ns_to_indices_ref.clone(),
                                        config,
                                    };
                                    let mut local_out = Vec::new();
                                    let first_rep = local_vm.run_single_test_case(
                                        first_item.mod_idx,
                                        first_item.namespace.clone(),
                                        first_item.routine,
                                        first_item.rkey.clone(),
                                        first_item.block_label.clone(),
                                        first_item.case_idx,
                                        first_item.tc,
                                    )?;
                                    local_out.push((first_idx, first_rep));
                                    loop {
                                        let idx = next_ref.fetch_add(
                                            1,
                                            std::sync::atomic::Ordering::Relaxed,
                                        );
                                        let Some(item) = items_ref.get(idx) else {
                                            break;
                                        };
                                        let rep = local_vm.run_single_test_case(
                                            item.mod_idx,
                                            item.namespace.clone(),
                                            item.routine,
                                            item.rkey.clone(),
                                            item.block_label.clone(),
                                            item.case_idx,
                                            item.tc,
                                        )?;
                                        local_out.push((idx, rep));
                                    }
                                    Ok(local_out)
                                },
                            )
                            .context("Failed to spawn parallel StageL VM test worker")?,
                    );
                }
                let mut collected = Vec::with_capacity(handles.len());
                for h in handles {
                    match h.join() {
                        Ok(res) => collected.push(res),
                        Err(_) => collected.push(Err(anyhow::anyhow!(
                            "Parallel StageL VM test worker panicked"
                        ))),
                    }
                }
                Ok(collected)
            })?;

        let mut keyed_reports = Vec::with_capacity(items.len());
        for batch_res in thread_batches {
            keyed_reports.extend(batch_res?);
        }
        keyed_reports.sort_by_key(|(idx, _)| *idx);

        let mut report = TestSuiteReport {
            passed_count: 0,
            failed_count: 0,
            cases: Vec::with_capacity(keyed_reports.len()),
        };
        for (_, case_report) in keyed_reports {
            if case_report.passed {
                report.passed_count = report.passed_count.saturating_add(1);
            } else {
                report.failed_count = report.failed_count.saturating_add(1);
            }
            report.cases.push(case_report);
        }
        Ok(report)
    }

    /// Invokes a named routine in module index `module_idx`.
    pub fn call_routine(
        &self,
        module_idx: usize,
        routine_name: &str,
        args: Vec<Value>,
    ) -> Result<RoutineOutcome> {
        let mod_rt = self
            .modules
            .get(module_idx)
            .context("Invalid module index during call")?;
        let mut by_name: Vec<&RoutineKey> = mod_rt
            .routines
            .keys()
            .filter(|k| k.name == routine_name)
            .collect();
        if by_name.len() > 1 {
            by_name.retain(|k| {
                k.params.len() == args.len()
                    && args
                        .iter()
                        .zip(&k.params)
                        .all(|(v, ty)| v.matches_stagel_type(ty))
            });
        }
        ensure!(
            by_name.len() == 1,
            "Routine '{routine_name}' not uniquely matched for runtime call ({} candidate(s))",
            by_name.len()
        );
        let key = (*by_name
            .first()
            .context("Expected single matched routine key")?)
        .clone();
        self.call_routine_by_key(module_idx, key, args)
    }

    /// Invokes a routine identified by [`RoutineKey`] in `module_idx`.
    pub fn call_routine_by_key(
        &self,
        module_idx: usize,
        key: RoutineKey,
        args: Vec<Value>,
    ) -> Result<RoutineOutcome> {
        let mut quota = self.config.compute_quota;
        self.invoke_trampoline(
            CallableRoutine::Top { module_idx, key },
            args,
            0,
            &mut quota,
        )
    }

    /// Runs all inline `test` cases across every module in `ws`.
    pub fn run_all_tests(
        &self,
        ws: &ValidatedWorkspace,
    ) -> Result<TestSuiteReport> {
        let mut report = TestSuiteReport::default();
        for (mod_idx, vm) in ws.modules.iter().enumerate() {
            for decl in &vm.module.items {
                let TopDecl::Routine(r) = decl else {
                    continue;
                };
                let rkey = vm.routine_key(r);
                for tb in &r.tests {
                    for (case_idx, tc) in tb.cases.iter().enumerate() {
                        let case_report = self.run_single_test_case(
                            mod_idx,
                            vm.namespace_key.clone(),
                            r,
                            rkey.clone(),
                            tb.label.clone(),
                            case_idx,
                            tc,
                        )?;
                        if case_report.passed {
                            report.passed_count =
                                report.passed_count.saturating_add(1);
                        } else {
                            report.failed_count =
                                report.failed_count.saturating_add(1);
                        }
                        report.cases.push(case_report);
                    }
                }
            }
        }
        Ok(report)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Passes pre-canonicalized RoutineKey alongside diagnostic test context"
    )]
    fn run_single_test_case(
        &self,
        mod_idx: usize,
        namespace: Option<String>,
        routine: &RoutineDecl,
        routine_key: RoutineKey,
        block_label: Option<String>,
        case_index: usize,
        tc: &TestCase,
    ) -> Result<TestCaseReport> {
        let make_report = |passed, detail| TestCaseReport {
            namespace: namespace.clone(),
            routine_name: routine.name.clone(),
            block_label: block_label.clone(),
            case_index,
            passed,
            detail,
        };

        let mut args = Vec::with_capacity(tc.inputs.len());
        let empty_frame = Rc::new(LexFrame::new(None));
        for inp in &tc.inputs {
            let mut quota = self.config.compute_quota;
            match self.eval_expr(
                mod_idx,
                inp,
                &empty_frame,
                false,
                0,
                &mut quota,
            )? {
                EvalSignal::Value(v) => args.push(v),
                EvalSignal::Fault(msg) => {
                    return Ok(make_report(
                        false,
                        format!("Evaluating test input trapped: {msg}"),
                    ));
                }
                _ => bail!("Control-flow keyword disallowed in test input"),
            }
        }

        let outcome = self.call_routine_by_key(mod_idx, routine_key, args)?;
        match (&tc.expected, outcome) {
            (TestExpected::Fault(_), RoutineOutcome::Trapped(msg)) => {
                Ok(make_report(true, format!("trapped as expected ({msg})")))
            }
            (TestExpected::Fault(_), RoutineOutcome::Returned(v)) => Ok(
                make_report(false, format!("expected fault trap, got {v:?}")),
            ),
            (TestExpected::Void(_), RoutineOutcome::Returned(Value::Void)) => {
                Ok(make_report(true, String::from("void ok")))
            }
            (TestExpected::Void(_), other) => Ok(make_report(
                false,
                format!("expected void completion, got {other:?}"),
            )),
            (TestExpected::Expr(_), RoutineOutcome::Trapped(msg)) => {
                Ok(make_report(
                    false,
                    format!("routine trapped unexpectedly: {msg}"),
                ))
            }
            (
                TestExpected::Expr(exp_expr),
                RoutineOutcome::Returned(actual),
            ) => {
                let mut quota = self.config.compute_quota;
                let expected = match self.eval_expr(
                    mod_idx,
                    exp_expr,
                    &empty_frame,
                    false,
                    0,
                    &mut quota,
                )? {
                    EvalSignal::Value(v) => v,
                    EvalSignal::Fault(msg) => {
                        return Ok(make_report(
                            false,
                            format!(
                                "evaluating expected output trapped: {msg}"
                            ),
                        ));
                    }
                    _ => bail!("Control-flow disallowed in test expected expr"),
                };
                if actual == expected {
                    Ok(make_report(true, format!("matched {expected:?}")))
                } else {
                    Ok(make_report(
                        false,
                        format!("expected {expected:?}, got {actual:?}"),
                    ))
                }
            }
        }
    }

    pub(super) fn consume_quota(
        &self,
        quota: &mut u64,
    ) -> std::result::Result<(), String> {
        if *quota == 0 {
            return Err(String::from("compute quota exceeded"));
        }
        *quota = quota.saturating_sub(1);
        Ok(())
    }

    pub(super) fn check_seq_limit(
        &self,
        len: usize,
        context: &str,
    ) -> Option<EvalSignal> {
        if len > self.config.max_seq_elems {
            Some(EvalSignal::Fault(format!(
                "{context} ({len}) exceeds max_seq_elems ({})",
                self.config.max_seq_elems
            )))
        } else {
            None
        }
    }

    pub(super) fn invoke_trampoline(
        &self,
        mut callee: CallableRoutine,
        mut args: Vec<Value>,
        depth: usize,
        quota: &mut u64,
    ) -> Result<RoutineOutcome> {
        if depth > self.config.max_call_depth {
            let name = match &callee {
                CallableRoutine::Top { key, .. } => key.name.as_str(),
                CallableRoutine::Nested(cv) => cv.decl.name.as_str(),
            };
            return Ok(RoutineOutcome::Trapped(format!(
                "max non-tail call depth ({}) exceeded calling '{name}'",
                self.config.max_call_depth
            )));
        }

        loop {
            if let Err(msg) = self.consume_quota(quota) {
                return Ok(RoutineOutcome::Trapped(msg));
            }
            let (mod_idx, decl, parent_frame) = match callee {
                CallableRoutine::Top { module_idx, key } => {
                    let mod_rt = self
                        .modules
                        .get(module_idx)
                        .context("Invalid module index during call")?;
                    let decl =
                        mod_rt.routines.get(&key).cloned().with_context(
                            || {
                                format!(
                                    "Routine '{}' not found at runtime",
                                    key.name
                                )
                            },
                        )?;
                    (module_idx, decl, None)
                }
                CallableRoutine::Nested(cv) => {
                    (cv.module_idx, cv.decl, Some(cv.captured_frame))
                }
            };

            let mut frame =
                LexFrame::with_capacity(parent_frame, decl.params.len());
            ensure!(
                args.len() == decl.params.len(),
                "Runtime argument count mismatch calling '{}': expected {}, got {}",
                decl.name,
                decl.params.len(),
                args.len()
            );
            for (param, val) in decl.params.iter().zip(args.drain(..)) {
                frame.vars.insert(
                    param.name.clone(),
                    Rc::new(RefCell::new(Some(val))),
                );
            }
            let frame_rc = Rc::new(frame);

            match self
                .eval_expr(mod_idx, &decl.body, &frame_rc, true, depth, quota)?
            {
                EvalSignal::Value(v) | EvalSignal::Return(v) => {
                    return Ok(RoutineOutcome::Returned(v));
                }
                EvalSignal::Fault(msg) => {
                    return Ok(RoutineOutcome::Trapped(format!(
                        "{msg} <- {}",
                        decl.name
                    )));
                }
                EvalSignal::TailCall {
                    callee: next_callee,
                    args: next_args,
                } => {
                    callee = next_callee;
                    args = next_args;
                }
                EvalSignal::Break | EvalSignal::Continue => {
                    bail!(
                        "Uncaught loop control signal exiting routine '{}'",
                        decl.name
                    );
                }
            }
        }
    }

    pub(super) fn eval_expr(
        &self,
        mod_idx: usize,
        expr: &Expr,
        frame: &Rc<LexFrame>,
        in_tail: bool,
        depth: usize,
        quota: &mut u64,
    ) -> Result<EvalSignal> {
        if let Err(msg) = self.consume_quota(quota) {
            return Ok(EvalSignal::Fault(msg));
        }

        match expr {
            Expr::Bool { value, .. } => {
                Ok(EvalSignal::Value(Value::Bool(*value)))
            }
            Expr::Int { value, .. } => {
                Ok(EvalSignal::Value(Value::from_typed_int(value)))
            }
            Expr::Bytes { value, .. } => {
                if let Some(sig) =
                    self.check_seq_limit(value.len(), "byte sequence length")
                {
                    return Ok(sig);
                }
                let elems = value.iter().copied().map(Value::U8).collect();
                Ok(EvalSignal::Value(Value::List(Rc::new(elems))))
            }
            Expr::Const { .. } | Expr::RoutineDecl(_) | Expr::Nop { .. } => {
                Ok(EvalSignal::Value(Value::Void))
            }
            Expr::AnonRoutine(r) => bail!(
                "Anonymous routine at {} cannot be evaluated without call arguments",
                r.span
            ),
            Expr::InlineCall { span, .. } => {
                bail!(
                    "Internal VM error: unlowered inline routine call at {span}"
                )
            }
            Expr::Break { .. } => Ok(EvalSignal::Break),
            Expr::Continue { .. } => Ok(EvalSignal::Continue),
            Expr::Fault { span } => {
                Ok(EvalSignal::Fault(format!("explicit fault trap at {span}")))
            }
            Expr::Let { name, init, .. } => {
                if let Some(init_expr) = init {
                    match self.eval_expr(
                        mod_idx, init_expr, frame, false, depth, quota,
                    )? {
                        EvalSignal::Value(_) => {}
                        sig => return Ok(sig),
                    }
                }
                bail!("'let' ('{name}') must execute inside a block frame")
            }
            Expr::ValueRef { ty, target, span } => {
                let val = match target {
                    SymbolTarget::Ident(name) => {
                        if let Some(cell) = frame.lookup_var(name) {
                            cell.borrow().clone().context(
                                "Uninitialized variable read at runtime",
                            )?
                        } else {
                            self.lookup_module_value(
                                mod_idx,
                                *span,
                                name,
                                ty.as_ref(),
                            )?
                        }
                    }
                    SymbolTarget::Dc(dc) => {
                        self.lookup_dc_value(mod_idx, *dc)?
                    }
                };
                Ok(EvalSignal::Value(val))
            }
            Expr::Set { name, value, .. } => {
                let new_val = match self
                    .eval_expr(mod_idx, value, frame, false, depth, quota)?
                {
                    EvalSignal::Value(v) => v,
                    sig => return Ok(sig),
                };
                let cell = frame.lookup_var(name).with_context(|| {
                    format!("Variable '{name}' missing at runtime")
                })?;
                *cell.borrow_mut() = Some(new_val);
                Ok(EvalSignal::Value(Value::Void))
            }
            Expr::Call { target, args, span } => self.eval_call(
                mod_idx, target, args, *span, frame, in_tail, depth, quota,
            ),
            Expr::Block { stmts, .. } => {
                self.eval_block(mod_idx, stmts, frame, in_tail, depth, quota)
            }
            Expr::If {
                cond,
                then_branch,
                else_branch,
                ..
            } => self.eval_if(
                mod_idx,
                cond,
                then_branch,
                else_branch,
                frame,
                in_tail,
                depth,
                quota,
            ),
            Expr::While { cond, body, .. } => {
                self.eval_while(mod_idx, cond, body, frame, depth, quota)
            }
            Expr::ForEach {
                elem_name,
                list,
                body,
                ..
            } => self.eval_foreach(
                mod_idx, elem_name, list, body, frame, depth, quota,
            ),
            Expr::Return { value, .. } => {
                if let Some(vexpr) = value {
                    match self
                        .eval_expr(mod_idx, vexpr, frame, true, depth, quota)?
                    {
                        EvalSignal::Value(v) => Ok(EvalSignal::Return(v)),
                        sig => Ok(sig),
                    }
                } else {
                    Ok(EvalSignal::Return(Value::Void))
                }
            }
            Expr::Unary { .. }
            | Expr::Binary { .. }
            | Expr::Ternary { .. }
            | Expr::Conv { .. }
            | Expr::Bitcast { .. } => {
                self.eval_op_expr(mod_idx, expr, frame, depth, quota)
            }
            Expr::List { .. }
            | Expr::BufNew { .. }
            | Expr::TupleNew { .. }
            | Expr::StructNew { .. }
            | Expr::Field { .. }
            | Expr::With { .. } => {
                self.eval_data_expr(mod_idx, expr, frame, depth, quota)
            }
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Forwards VM execution state across call arguments and tail-call check"
    )]
    fn eval_call(
        &self,
        mod_idx: usize,
        target: &SymbolTarget,
        args: &[Expr],
        span: Span,
        frame: &Rc<LexFrame>,
        in_tail: bool,
        depth: usize,
        quota: &mut u64,
    ) -> Result<EvalSignal> {
        let mut evaluated_args = Vec::with_capacity(args.len());
        for a in args {
            match self.eval_expr(mod_idx, a, frame, false, depth, quota)? {
                EvalSignal::Value(v) => evaluated_args.push(v),
                sig => return Ok(sig),
            }
        }
        let callee = self.resolve_callee(mod_idx, target, span, frame)?;
        if in_tail {
            Ok(EvalSignal::TailCall {
                callee,
                args: evaluated_args,
            })
        } else {
            match self.invoke_trampoline(
                callee,
                evaluated_args,
                depth.saturating_add(1),
                quota,
            )? {
                RoutineOutcome::Returned(v) => Ok(EvalSignal::Value(v)),
                RoutineOutcome::Trapped(msg) => Ok(EvalSignal::Fault(msg)),
            }
        }
    }

    fn eval_block(
        &self,
        mod_idx: usize,
        stmts: &[BlockItem],
        frame: &Rc<LexFrame>,
        in_tail: bool,
        depth: usize,
        quota: &mut u64,
    ) -> Result<EvalSignal> {
        let mut var_count: usize = 0;
        let mut routine_count: usize = 0;
        for item in stmts {
            match item {
                BlockItem::Expr(Expr::RoutineDecl(_)) => {
                    routine_count = routine_count.saturating_add(1);
                }
                BlockItem::Expr(Expr::Let { .. } | Expr::Const { .. }) => {
                    var_count = var_count.saturating_add(1);
                }
                _ => {}
            }
        }

        let last_expr_idx = stmts
            .iter()
            .rposition(|it| matches!(it, BlockItem::Expr(_)));
        let mut last_val = Value::Void;

        if var_count == 0 && routine_count == 0 {
            for (idx, item) in stmts.iter().enumerate() {
                let BlockItem::Expr(e) = item else {
                    continue;
                };
                let is_last = Some(idx) == last_expr_idx;
                match self.eval_expr(
                    mod_idx,
                    e,
                    frame,
                    in_tail && is_last,
                    depth,
                    quota,
                )? {
                    EvalSignal::Value(v) => {
                        if is_last {
                            last_val = v;
                        }
                    }
                    sig => return Ok(sig),
                }
            }
            return Ok(EvalSignal::Value(last_val));
        }

        let mut block_frame =
            LexFrame::with_capacity(Some(Rc::clone(frame)), var_count);
        let mut pending_routines = Vec::with_capacity(routine_count);
        for item in stmts {
            match item {
                BlockItem::Expr(Expr::RoutineDecl(r)) => {
                    pending_routines.push(Rc::new((**r).clone()));
                }
                BlockItem::Expr(Expr::Let { name, .. })
                | BlockItem::Expr(Expr::Const { name, .. }) => {
                    block_frame
                        .vars
                        .insert(name.clone(), Rc::new(RefCell::new(None)));
                }
                _ => {}
            }
        }
        let nested_map_opt = if pending_routines.is_empty() {
            None
        } else {
            let map_rc = Rc::new(RefCell::new(HashMap::with_capacity(
                pending_routines.len(),
            )));
            block_frame.nested_verbs = Some(Rc::clone(&map_rc));
            Some(map_rc)
        };

        let live_frame = Rc::new(block_frame);
        if let Some(map_rc) = nested_map_opt {
            let mut map = map_rc.borrow_mut();
            for r in pending_routines {
                map.insert(
                    r.name.clone(),
                    ClosureVerb {
                        decl: r,
                        module_idx: mod_idx,
                        captured_frame: Rc::clone(&live_frame),
                    },
                );
            }
        }

        for (idx, item) in stmts.iter().enumerate() {
            let BlockItem::Expr(e) = item else {
                continue;
            };
            let is_last = Some(idx) == last_expr_idx;
            match e {
                Expr::Let { name, init, .. } => {
                    let val = if let Some(init_e) = init {
                        match self.eval_expr(
                            mod_idx,
                            init_e,
                            &live_frame,
                            false,
                            depth,
                            quota,
                        )? {
                            EvalSignal::Value(v) => Some(v),
                            sig => return Ok(sig),
                        }
                    } else {
                        None
                    };
                    if let Some(cell) = live_frame.vars.get(name) {
                        *cell.borrow_mut() = val;
                    }
                    if is_last {
                        last_val = Value::Void;
                    }
                }
                Expr::Const { name, value, .. } => {
                    let val = match self.eval_expr(
                        mod_idx,
                        value,
                        &live_frame,
                        false,
                        depth,
                        quota,
                    )? {
                        EvalSignal::Value(v) => v,
                        sig => return Ok(sig),
                    };
                    if let Some(cell) = live_frame.vars.get(name) {
                        *cell.borrow_mut() = Some(val);
                    }
                    if is_last {
                        last_val = Value::Void;
                    }
                }
                Expr::RoutineDecl(_) => {
                    if is_last {
                        last_val = Value::Void;
                    }
                }
                _ => {
                    match self.eval_expr(
                        mod_idx,
                        e,
                        &live_frame,
                        in_tail && is_last,
                        depth,
                        quota,
                    )? {
                        EvalSignal::Value(v) => {
                            if is_last {
                                last_val = v;
                            }
                        }
                        sig => return Ok(sig),
                    }
                }
            }
        }
        Ok(EvalSignal::Value(last_val))
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Forwards VM evaluation state and tail flag across conditional branches"
    )]
    fn eval_if(
        &self,
        mod_idx: usize,
        cond: &Expr,
        then_branch: &Expr,
        else_branch: &Expr,
        frame: &Rc<LexFrame>,
        in_tail: bool,
        depth: usize,
        quota: &mut u64,
    ) -> Result<EvalSignal> {
        let cval =
            match self.eval_expr(mod_idx, cond, frame, false, depth, quota)? {
                EvalSignal::Value(v) => v,
                sig => return Ok(sig),
            };
        let Value::Bool(b) = cval else {
            bail!("'if' condition did not evaluate to bool");
        };
        let chosen = if b { then_branch } else { else_branch };
        self.eval_expr(mod_idx, chosen, frame, in_tail, depth, quota)
    }

    fn eval_while(
        &self,
        mod_idx: usize,
        cond: &Expr,
        body: &Expr,
        frame: &Rc<LexFrame>,
        depth: usize,
        quota: &mut u64,
    ) -> Result<EvalSignal> {
        loop {
            if let Err(msg) = self.consume_quota(quota) {
                return Ok(EvalSignal::Fault(msg));
            }
            let cval = match self
                .eval_expr(mod_idx, cond, frame, false, depth, quota)?
            {
                EvalSignal::Value(v) => v,
                sig => return Ok(sig),
            };
            let Value::Bool(b) = cval else {
                bail!("'while' condition did not evaluate to bool");
            };
            if !b {
                return Ok(EvalSignal::Value(Value::Void));
            }
            match self.eval_expr(mod_idx, body, frame, false, depth, quota)? {
                EvalSignal::Value(_) | EvalSignal::Continue => {}
                EvalSignal::Break => return Ok(EvalSignal::Value(Value::Void)),
                sig => return Ok(sig),
            }
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Forwards VM evaluation state across loop iterations"
    )]
    fn eval_foreach(
        &self,
        mod_idx: usize,
        elem_name: &str,
        list: &Expr,
        body: &Expr,
        frame: &Rc<LexFrame>,
        depth: usize,
        quota: &mut u64,
    ) -> Result<EvalSignal> {
        let lval =
            match self.eval_expr(mod_idx, list, frame, false, depth, quota)? {
                EvalSignal::Value(v) => v,
                sig => return Ok(sig),
            };
        let Value::List(elems) = lval else {
            bail!("'foreach' iterable did not evaluate to l/T");
        };
        for idx in 0..elems.len() {
            if let Err(msg) = self.consume_quota(quota) {
                return Ok(EvalSignal::Fault(msg));
            }
            let item = elems
                .get(idx)
                .cloned()
                .context("Validated foreach index out of bounds")?;
            let mut iter_frame =
                LexFrame::with_capacity(Some(Rc::clone(frame)), 1);
            iter_frame.vars.insert(
                elem_name.to_owned(),
                Rc::new(RefCell::new(Some(item))),
            );
            let iter_frame_rc = Rc::new(iter_frame);
            match self.eval_expr(
                mod_idx,
                body,
                &iter_frame_rc,
                false,
                depth,
                quota,
            )? {
                EvalSignal::Value(_) | EvalSignal::Continue => {}
                EvalSignal::Break => return Ok(EvalSignal::Value(Value::Void)),
                sig => return Ok(sig),
            }
        }
        Ok(EvalSignal::Value(Value::Void))
    }

    fn eval_op_expr(
        &self,
        mod_idx: usize,
        expr: &Expr,
        frame: &Rc<LexFrame>,
        depth: usize,
        quota: &mut u64,
    ) -> Result<EvalSignal> {
        let mut eval =
            |sub| self.eval_expr(mod_idx, sub, frame, false, depth, quota);
        match expr {
            Expr::Unary { op, operand, .. } => match eval(operand)? {
                EvalSignal::Value(v) => eval_unary(*op, v),
                sig => Ok(sig),
            },
            Expr::Binary {
                op, left, right, ..
            } => {
                let lv = match eval(left)? {
                    EvalSignal::Value(v) => v,
                    sig => return Ok(sig),
                };
                if matches!(op, BinaryOp::And | BinaryOp::Or) {
                    let Value::Bool(lb) = lv else {
                        bail!("Logical operand must be bool");
                    };
                    if *op == BinaryOp::And && !lb {
                        return Ok(EvalSignal::Value(Value::Bool(false)));
                    }
                    if *op == BinaryOp::Or && lb {
                        return Ok(EvalSignal::Value(Value::Bool(true)));
                    }
                    return eval(right);
                }
                let rv = match eval(right)? {
                    EvalSignal::Value(v) => v,
                    sig => return Ok(sig),
                };
                eval_binary(self, *op, lv, rv)
            }
            Expr::Ternary {
                op,
                first,
                second,
                third,
                ..
            } => {
                let v1 = match eval(first)? {
                    EvalSignal::Value(v) => v,
                    sig => return Ok(sig),
                };
                let v2 = match eval(second)? {
                    EvalSignal::Value(v) => v,
                    sig => return Ok(sig),
                };
                let v3 = match eval(third)? {
                    EvalSignal::Value(v) => v,
                    sig => return Ok(sig),
                };
                eval_ternary(*op, v1, v2, v3)
            }
            Expr::Conv {
                expr: inner,
                target_ty,
                ..
            } => match eval(inner)? {
                EvalSignal::Value(v) => eval_conv(v, target_ty),
                sig => Ok(sig),
            },
            Expr::Bitcast {
                expr: inner,
                target_ty,
                ..
            } => match eval(inner)? {
                EvalSignal::Value(v) => eval_bitcast(v, target_ty),
                sig => Ok(sig),
            },
            other => {
                bail!("Unexpected non-op expression {other:?} in eval_op_expr")
            }
        }
    }

    fn eval_data_expr(
        &self,
        mod_idx: usize,
        expr: &Expr,
        frame: &Rc<LexFrame>,
        depth: usize,
        quota: &mut u64,
    ) -> Result<EvalSignal> {
        let mod_rt = self.modules.get(mod_idx).context("Invalid module idx")?;
        let mut eval =
            |sub| self.eval_expr(mod_idx, sub, frame, false, depth, quota);
        match expr {
            Expr::List { elements, .. } => {
                if let Some(sig) =
                    self.check_seq_limit(elements.len(), "list length")
                {
                    return Ok(sig);
                }
                let mut vals = Vec::with_capacity(elements.len());
                for el in elements {
                    match eval(el)? {
                        EvalSignal::Value(v) => vals.push(v),
                        sig => return Ok(sig),
                    }
                }
                Ok(EvalSignal::Value(Value::List(Rc::new(vals))))
            }
            Expr::BufNew { capacity, .. } => {
                let cap_val = match eval(capacity)? {
                    EvalSignal::Value(v) => v,
                    sig => return Ok(sig),
                };
                let cap = cap_val.as_u64_index("bufNew")?;
                if let Some(sig) = self.check_seq_limit(cap, "bufNew capacity")
                {
                    return Ok(sig);
                }
                let storage = BufStorage {
                    elems: Vec::with_capacity(cap.min(65_536)),
                    frozen: false,
                };
                Ok(EvalSignal::Value(Value::Buf(Rc::new(RefCell::new(
                    storage,
                )))))
            }
            Expr::TupleNew { elements, .. } => {
                let mut vals = Vec::with_capacity(elements.len());
                for el in elements {
                    match eval(el)? {
                        EvalSignal::Value(v) => vals.push(v),
                        sig => return Ok(sig),
                    }
                }
                Ok(EvalSignal::Value(Value::Tuple(Rc::new(vals))))
            }
            Expr::StructNew {
                target,
                fields,
                span,
            } => {
                let type_key = resolve_struct_key(
                    &mod_rt.resolved_structs,
                    &mod_rt.local_structs,
                    &mod_rt.dc_structs,
                    target,
                    *span,
                )?;
                let mut vals = Vec::with_capacity(fields.len());
                for f in fields {
                    match eval(f)? {
                        EvalSignal::Value(v) => vals.push(v),
                        sig => return Ok(sig),
                    }
                }
                Ok(EvalSignal::Value(Value::Struct {
                    type_key,
                    fields: Rc::new(vals),
                }))
            }
            Expr::Field { index, base, span } => {
                let idx_usize = usize::try_from(*index)
                    .context("Field index exceeds usize")?;
                let base_val = match eval(base)? {
                    EvalSignal::Value(v) => v,
                    sig => return Ok(sig),
                };
                match base_val {
                    Value::Tuple(slots)
                    | Value::Struct { fields: slots, .. } => {
                        let v =
                            slots.get(idx_usize).cloned().with_context(|| {
                                format!(
                                    "Field index {index} out of bounds at runtime ({span})"
                                )
                            })?;
                        Ok(EvalSignal::Value(v))
                    }
                    other => {
                        bail!("Invalid operand {other:?} for 'field' at {span}")
                    }
                }
            }
            Expr::With {
                index,
                base,
                value,
                span,
            } => {
                let idx_usize = usize::try_from(*index)
                    .context("Field index exceeds usize")?;
                let base_val = match eval(base)? {
                    EvalSignal::Value(v) => v,
                    sig => return Ok(sig),
                };
                let repl_val = match eval(value)? {
                    EvalSignal::Value(v) => v,
                    sig => return Ok(sig),
                };
                apply_positional_with(
                    base_val, idx_usize, *index, repl_val, *span,
                )
            }
            other => {
                bail!(
                    "Unexpected non-data expression {other:?} in eval_data_expr"
                )
            }
        }
    }

    fn lookup_module_value(
        &self,
        mod_idx: usize,
        span: Span,
        name: &str,
        ty: Option<&StageLType>,
    ) -> Result<Value> {
        let mod_rt = self.modules.get(mod_idx).context("Invalid module idx")?;
        if let Some((target_mod_idx, vkey)) =
            mod_rt.resolved_values.get(&(span.line, span.col))
        {
            let target_rt = self
                .modules
                .get(*target_mod_idx)
                .context("Invalid resolved constant module idx")?;
            return target_rt.constants.get(vkey).cloned().with_context(|| {
                format!(
                    "Constant '{}/{}' not yet initialized or missing at runtime",
                    vkey.ty, vkey.name
                )
            });
        }
        if let Some(expected_ty) = ty {
            let fallback_key = ValueKey {
                name: name.to_owned(),
                ty: expected_ty.clone(),
            };
            if let Some(v) = mod_rt.constants.get(&fallback_key) {
                return Ok(v.clone());
            }
        } else if let Some((_, v)) =
            mod_rt.constants.iter().find(|(k, _)| k.name == name)
        {
            return Ok(v.clone());
        }
        bail!("Constant or variable '{name}' not found at runtime")
    }

    fn lookup_dc_value(&self, mod_idx: usize, dc: DcChar) -> Result<Value> {
        let mod_rt = self.modules.get(mod_idx).context("Invalid module idx")?;
        if let Some(vkey) = mod_rt.dc_constants.get(&dc) {
            return mod_rt
                .constants
                .get(vkey)
                .cloned()
                .context("Missing local Dc constant value");
        }
        if let Some(ResolvedDcImportTarget::Value {
            module_idx: dep_idx,
            key: vkey,
        }) = mod_rt.imports_by_dc.get(&dc)
        {
            let dep_rt =
                self.modules.get(*dep_idx).context("Invalid dep idx")?;
            return dep_rt
                .constants
                .get(vkey)
                .cloned()
                .context("Missing imported Dc constant value");
        }
        bail!("Dc value reference '{dc}' not found at runtime")
    }

    fn resolve_callee(
        &self,
        mod_idx: usize,
        target: &SymbolTarget,
        span: Span,
        frame: &LexFrame,
    ) -> Result<CallableRoutine> {
        match target {
            SymbolTarget::Ident(name) => {
                if let Some(cv) = frame.lookup_nested_verb(name) {
                    return Ok(CallableRoutine::Nested(cv));
                }
                let mod_rt =
                    self.modules.get(mod_idx).context("Invalid module idx")?;
                if let Some((target_mod_idx, rkey)) =
                    mod_rt.resolved_calls.get(&(span.line, span.col))
                {
                    return Ok(CallableRoutine::Top {
                        module_idx: *target_mod_idx,
                        key: rkey.clone(),
                    });
                }
                bail!("Routine '{name}' at {span} not found at runtime")
            }
            SymbolTarget::Dc(dc) => {
                let mod_rt =
                    self.modules.get(mod_idx).context("Invalid module idx")?;
                if let Some((target_mod_idx, rkey)) =
                    mod_rt.resolved_calls.get(&(span.line, span.col))
                {
                    return Ok(CallableRoutine::Top {
                        module_idx: *target_mod_idx,
                        key: rkey.clone(),
                    });
                }
                if let Some(rkey) = mod_rt.dc_routines.get(dc) {
                    return Ok(CallableRoutine::Top {
                        module_idx: mod_idx,
                        key: rkey.clone(),
                    });
                }
                if let Some(ResolvedDcImportTarget::Routine {
                    module_idx: dep_idx,
                    key: rkey,
                }) = mod_rt.imports_by_dc.get(dc)
                {
                    return Ok(CallableRoutine::Top {
                        module_idx: *dep_idx,
                        key: rkey.clone(),
                    });
                }
                bail!("Dc routine reference '{dc}' not found at runtime")
            }
        }
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Resolves multi-stratum constant, call, struct, and Dc imports into ModuleRuntime"
)]
fn build_module_runtime(
    ns_to_indices: &HashMap<String, Vec<usize>>,
    prev_modules: &[ModuleRuntime],
    mod_idx: usize,
    vm: &ValidatedModule,
) -> Result<(ModuleRuntime, Vec<(ValueKey, TopValueDecl)>)> {
    let prior_strata = |ns_name: &str| -> Result<&[usize]> {
        let candidates = ns_to_indices.get(ns_name).with_context(|| {
            format!("Missing compiled namespace '{ns_name}'")
        })?;
        Ok(candidates.as_slice())
    };

    let mut resolved_values = HashMap::with_capacity(vm.resolved_values.len());
    for (&span_key, rv) in &vm.resolved_values {
        let base_vkey = rv.value_key();
        if let Some(ns_name) = &rv.namespace {
            let mut resolved_pair = None;
            for &cand_idx in prior_strata(ns_name)? {
                if cand_idx >= mod_idx {
                    continue;
                }
                if prev_modules
                    .get(cand_idx)
                    .is_some_and(|rt| rt.constants.contains_key(&base_vkey))
                {
                    resolved_pair = Some((cand_idx, base_vkey.clone()));
                    break;
                }
            }
            let pair = resolved_pair.with_context(|| {
                format!(
                    "Missing resolved constant '{ns_name}::{}' across compiled strata",
                    rv.original_name
                )
            })?;
            resolved_values.insert(span_key, pair);
        } else {
            resolved_values.insert(span_key, (mod_idx, base_vkey));
        }
    }

    let mut resolved_calls = HashMap::with_capacity(vm.resolved_calls.len());
    for (&span_key, rc) in &vm.resolved_calls {
        let base_rkey = rc.routine_key();
        if let Some(ns_name) = &rc.namespace {
            let mut resolved_pair = None;
            for &cand_idx in prior_strata(ns_name)? {
                if cand_idx >= mod_idx {
                    continue;
                }
                if prev_modules
                    .get(cand_idx)
                    .is_some_and(|rt| rt.routines.contains_key(&base_rkey))
                {
                    resolved_pair = Some((cand_idx, base_rkey.clone()));
                    break;
                }
            }
            let pair = resolved_pair.with_context(|| {
                format!(
                    "Missing resolved routine '{ns_name}::{}' across compiled strata",
                    rc.routine_name
                )
            })?;
            resolved_calls.insert(span_key, pair);
        } else {
            resolved_calls.insert(span_key, (mod_idx, base_rkey));
        }
    }

    let resolved_structs = vm
        .resolved_structs
        .iter()
        .map(|(&k, s)| (k, s.canonical_key()))
        .collect();

    let mut imports_by_dc = HashMap::new();
    for (dc, sym) in &vm.dc_imports {
        let target = match sym {
            ImportedSymbol::Value {
                namespace,
                original_name,
                ty,
                ..
            } => {
                let eff_key = ValueKey {
                    name: original_name.clone(),
                    ty: ty.clone(),
                };
                let mut resolved_target = None;
                for &cand_idx in prior_strata(namespace)? {
                    if cand_idx >= mod_idx {
                        continue;
                    }
                    if let Some(rt) = prev_modules.get(cand_idx)
                        && let Some(actual_key) =
                            rt.dc_constants.get(dc).cloned().or_else(|| {
                                rt.constants
                                    .contains_key(&eff_key)
                                    .then(|| eff_key.clone())
                            })
                    {
                        resolved_target = Some(ResolvedDcImportTarget::Value {
                            module_idx: cand_idx,
                            key: actual_key,
                        });
                        break;
                    }
                }
                resolved_target.with_context(|| {
                    format!(
                        "Missing imported Dc constant '{namespace}::{original_name}'"
                    )
                })?
            }
            ImportedSymbol::Routine {
                namespace,
                original_name,
                sig,
            } => {
                let rkey = RoutineKey {
                    name: original_name.clone(),
                    params: sig.params.clone(),
                };
                let mut resolved_target = None;
                for &cand_idx in prior_strata(namespace)? {
                    if cand_idx >= mod_idx {
                        continue;
                    }
                    if let Some(rt) = prev_modules.get(cand_idx)
                        && let Some(actual_key) =
                            rt.dc_routines.get(dc).cloned().or_else(|| {
                                rt.routines
                                    .contains_key(&rkey)
                                    .then(|| rkey.clone())
                            })
                    {
                        resolved_target =
                            Some(ResolvedDcImportTarget::Routine {
                                module_idx: cand_idx,
                                key: actual_key,
                            });
                        break;
                    }
                }
                resolved_target.with_context(|| {
                    format!(
                        "Missing imported Dc routine '{namespace}::{original_name}'"
                    )
                })?
            }
            ImportedSymbol::Struct { .. } => continue,
        };
        imports_by_dc.insert(*dc, target);
    }

    let mut routines = HashMap::new();
    let mut dc_routines = HashMap::new();
    let mut dc_constants = HashMap::new();
    let mut pending_consts = Vec::new();

    for decl in &vm.module.items {
        match decl {
            TopDecl::Comment(_) | TopDecl::Struct(_) => {}
            TopDecl::Value(v) => {
                let vkey = vm.value_key(v);
                if let Some(dc) = v.dc_id {
                    dc_constants.insert(dc, vkey.clone());
                }
                pending_consts.push((vkey, v.clone()));
            }
            TopDecl::Routine(r) => {
                let rkey = vm.routine_key(r);
                if let Some(dc) = r.dc_id {
                    dc_routines.insert(dc, rkey.clone());
                }
                routines.insert(rkey, Rc::new(r.clone()));
            }
        }
    }

    let runtime = ModuleRuntime {
        namespace_key: vm.namespace_key.clone(),
        constants: HashMap::new(),
        dc_constants,
        routines,
        dc_routines,
        resolved_values,
        resolved_calls,
        resolved_structs,
        dc_structs: vm.dc_structs.clone(),
        local_structs: vm.local_structs.clone(),
        imports_by_dc,
    };
    Ok((runtime, pending_consts))
}

fn eval_pending_constants(
    vm: &mut StageLWorkspaceVm,
    mod_idx: usize,
    pending: &[(ValueKey, TopValueDecl)],
) -> Result<()> {
    let mut remaining: Vec<(ValueKey, TopValueDecl)> = pending.to_vec();
    let empty_frame = Rc::new(LexFrame::new(None));
    while !remaining.is_empty() {
        let before = remaining.len();
        let mut next_remaining = Vec::new();
        for (vkey, v) in remaining {
            let mut quota = vm.config.compute_quota;
            match vm.eval_expr(
                mod_idx,
                &v.value,
                &empty_frame,
                false,
                0,
                &mut quota,
            ) {
                Ok(EvalSignal::Value(val)) => {
                    if let Some(m) = vm.modules.get_mut(mod_idx) {
                        m.constants.insert(vkey, val);
                    }
                }
                Ok(EvalSignal::Fault(msg)) => {
                    bail!(
                        "Constant '{}' trapped during initialization: {msg}",
                        v.name
                    );
                }
                Ok(_) => {
                    bail!("Invalid signal evaluating constant '{}'", v.name)
                }
                Err(_) => next_remaining.push((vkey, v)),
            }
        }
        if next_remaining.len() == before {
            bail!(
                "Failed to evaluate module constants (unresolved constant dependency)"
            );
        }
        remaining = next_remaining;
    }
    Ok(())
}

fn apply_positional_with(
    base_val: Value,
    idx_usize: usize,
    index: u32,
    repl_val: Value,
    span: Span,
) -> Result<EvalSignal> {
    match base_val {
        Value::Tuple(slots) => {
            let mut next_slots = (*slots).clone();
            let slot = next_slots.get_mut(idx_usize).with_context(|| {
                format!("Field index {index} out of bounds in 'with' ({span})")
            })?;
            *slot = repl_val;
            Ok(EvalSignal::Value(Value::Tuple(Rc::new(next_slots))))
        }
        Value::Struct { type_key, fields } => {
            let mut next_fields = (*fields).clone();
            let slot = next_fields.get_mut(idx_usize).with_context(|| {
                format!("Field index {index} out of bounds in 'with' ({span})")
            })?;
            *slot = repl_val;
            Ok(EvalSignal::Value(Value::Struct {
                type_key,
                fields: Rc::new(next_fields),
            }))
        }
        other => bail!("Invalid operand {other:?} for 'with' at {span}"),
    }
}

fn resolve_struct_key(
    resolved_map: &HashMap<(usize, usize), TypeKey>,
    local_map: &HashMap<String, TypeKey>,
    dc_map: &HashMap<DcChar, TypeKey>,
    target: &SymbolTarget,
    span: Span,
) -> Result<TypeKey> {
    if let Some(key) = resolved_map.get(&(span.line, span.col)) {
        return Ok(key.clone());
    }
    match target {
        SymbolTarget::Ident(name) => {
            local_map.get(name).cloned().with_context(|| {
                format!("Struct '{name}' not found at runtime at {span}")
            })
        }
        SymbolTarget::Dc(dc) => dc_map.get(dc).cloned().with_context(|| {
            format!("Struct '{dc}' not found at runtime at {span}")
        }),
    }
}
