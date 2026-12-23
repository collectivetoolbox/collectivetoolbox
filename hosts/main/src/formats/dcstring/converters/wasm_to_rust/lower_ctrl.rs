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

//! Stack management, structured control-flow frames, and call lowering for [`FuncLowerer`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl<'a> FuncLowerer<'a> {
    pub(super) fn new(
        fn_idx: usize,
        module: &'a AnalyzedModule<'a>,
        is_cross_tail_step: bool,
        use_self_tail_loop: bool,
    ) -> Result<Self> {
        let sig = module
            .fn_sigs
            .get(fn_idx)
            .context("Function signature out of bounds during lowering")?;
        let body = module
            .code_bodies
            .get(fn_idx)
            .context("Function body out of bounds during lowering")?;
        let num_params = sig.params.len();
        let mut locals = sig.params.clone();
        locals.extend_from_slice(&body.non_param_locals);

        let initial_indent = if use_self_tail_loop { 2 } else { 1 };
        let fn_results = sig.results.clone();
        let fn_frame = CtrlFrame {
            kind: CtrlKind::Function,
            label_id: 0,
            indent: initial_indent,
            params: Vec::new(),
            results: fn_results.clone(),
            stack_base: 0,
            parent_unreachable: false,
            unreachable: false,
        };

        Ok(Self {
            fn_idx,
            fn_results,
            module,
            locals,
            num_params,
            val_stack: Vec::new(),
            ctrl_stack: vec![fn_frame],
            used_slots: BTreeSet::new(),
            planner: V2CheckpointPlanner::new(),
            body_out: String::new(),
            next_label: 1,
            next_temp: 0,
            is_cross_tail_step,
            use_self_tail_loop,
        })
    }

    fn current_frame(&self) -> Result<&CtrlFrame> {
        self.ctrl_stack
            .last()
            .context("Control stack unexpectedly empty during WASM lowering")
    }

    fn current_frame_mut(&mut self) -> Result<&mut CtrlFrame> {
        self.ctrl_stack
            .last_mut()
            .context("Control stack unexpectedly empty during WASM lowering")
    }

    fn is_unreachable(&self) -> Result<bool> {
        Ok(self.current_frame()?.unreachable)
    }

    pub(super) fn set_unreachable(&mut self) -> Result<()> {
        self.current_frame_mut()?.unreachable = true;
        Ok(())
    }

    pub(super) fn current_indent(&self) -> usize {
        // Reason for fallback: ctrl_stack always holds at least Function frame.
        self.ctrl_stack.last().map_or(1, |f| f.indent)
    }

    pub(super) fn emit_line(&mut self, line: &str) {
        let indent = self.current_indent();
        for _ in 0..indent {
            self.body_out.push_str("    ");
        }
        self.body_out.push_str(line);
        self.body_out.push('\n');
    }

    pub(super) fn emit_line_at(&mut self, indent: usize, line: &str) {
        for _ in 0..indent {
            self.body_out.push_str("    ");
        }
        self.body_out.push_str(line);
        self.body_out.push('\n');
    }

    pub(super) fn alloc_temp(&mut self) -> String {
        let id = self.next_temp;
        self.next_temp = self.next_temp.saturating_add(1);
        format!("__t{id}")
    }

    fn use_slot(&mut self, depth: usize, ty: RustValTy) -> String {
        self.used_slots.insert((depth, ty));
        slot_ident(depth, ty)
    }

    fn materialize_at(&mut self, depth: usize) {
        let taken = match self.val_stack.get_mut(depth) {
            Some(entry @ StackVal::Pure { .. }) => {
                let ty = match entry {
                    StackVal::Slot(t) | StackVal::Pure { ty: t, .. } => *t,
                };
                Some(std::mem::replace(entry, StackVal::Slot(ty)))
            }
            _ => None,
        };
        if let Some(StackVal::Pure { ty, expr, .. }) = taken {
            self.spill_reading_slot(depth, ty);
            let slot = self.use_slot(depth, ty);
            self.emit_line(&format!("{slot} = {expr};"));
        }
    }

    fn spill_reading_slot(&mut self, target_depth: usize, target_ty: RustValTy) {
        let limit = self.val_stack.len().min(target_depth);
        for i in 0..limit {
            let reads_target = matches!(
                self.val_stack.get(i),
                Some(StackVal::Pure { slots_read, .. })
                    if slots_read.contains(&(target_depth, target_ty))
            );
            if reads_target {
                self.materialize_at(i);
            }
        }
    }

    pub(super) fn spill_reading_local(&mut self, local_idx: usize) {
        let len = self.val_stack.len();
        for i in 0..len {
            let reads_local = matches!(
                self.val_stack.get(i),
                Some(StackVal::Pure { locals_read, .. })
                    if locals_read.contains(&local_idx)
            );
            if reads_local {
                self.materialize_at(i);
            }
        }
    }

    pub(super) fn flush_all_pure(&mut self) {
        let len = self.val_stack.len();
        for i in 0..len {
            if matches!(self.val_stack.get(i), Some(StackVal::Pure { .. })) {
                self.materialize_at(i);
            }
        }
    }

    pub(super) fn push_impure(&mut self, ty: RustValTy, expr: &str) {
        let depth = self.val_stack.len();
        self.spill_reading_slot(depth, ty);
        let slot = self.use_slot(depth, ty);
        self.val_stack.push(StackVal::Slot(ty));
        self.emit_line(&format!("{slot} = {expr};"));
    }

    pub(super) fn push_pure(
        &mut self,
        ty: RustValTy,
        expr: String,
        locals_read: BTreeSet<usize>,
        slots_read: BTreeSet<(usize, RustValTy)>,
    ) {
        if expr.len() > MAX_FOLDED_EXPR_LEN {
            self.push_impure(ty, &expr);
        } else {
            self.val_stack.push(StackVal::Pure {
                ty,
                expr,
                locals_read,
                slots_read,
            });
        }
    }

    pub(super) fn push_const(&mut self, ty: RustValTy, expr: String) {
        self.push_pure(ty, expr, BTreeSet::new(), BTreeSet::new());
    }

    #[allow(
        clippy::type_complexity,
        reason = "Returns popped expression with its ValueType, local read-set, and stack-slot read-set"
    )]
    pub(super) fn pop_expr(
        &mut self,
        expected: Option<RustValTy>,
    ) -> Result<(
        String,
        RustValTy,
        BTreeSet<usize>,
        BTreeSet<(usize, RustValTy)>,
    )> {
        let item = self
            .val_stack
            .pop()
            .context("WebAssembly value stack underflow during lowering")?;
        let depth = self.val_stack.len();
        match item {
            StackVal::Slot(ty) => {
                if let Some(exp) = expected {
                    ensure!(
                        ty == exp,
                        "WebAssembly stack type mismatch: expected {exp:?}, found {ty:?}"
                    );
                }
                let slot = self.use_slot(depth, ty);
                Ok((
                    slot,
                    ty,
                    BTreeSet::new(),
                    BTreeSet::from([(depth, ty)]),
                ))
            }
            StackVal::Pure {
                ty,
                expr,
                locals_read,
                slots_read,
            } => {
                if let Some(exp) = expected {
                    ensure!(
                        ty == exp,
                        "WebAssembly stack type mismatch: expected {exp:?}, found {ty:?}"
                    );
                }
                Ok((expr, ty, locals_read, slots_read))
            }
        }
    }

    fn peek_top_n_exprs(&mut self, types: &[RustValTy]) -> Result<Vec<String>> {
        let n = types.len();
        ensure!(
            self.val_stack.len() >= n,
            "WebAssembly stack underflow reading {n} branch operands"
        );
        let start = self.val_stack.len().saturating_sub(n);
        let mut exprs = Vec::with_capacity(n);
        for (i, &ty) in types.iter().enumerate() {
            let depth = start.saturating_add(i);
            let entry = self
                .val_stack
                .get(depth)
                .context("Stack slot index out of range")?
                .clone();
            match entry {
                StackVal::Slot(actual) => {
                    ensure!(
                        actual == ty,
                        "Branch operand type mismatch: expected {ty:?}, found {actual:?}"
                    );
                    exprs.push(self.use_slot(depth, ty));
                }
                StackVal::Pure {
                    ty: actual, expr, ..
                } => {
                    ensure!(
                        actual == ty,
                        "Branch operand type mismatch: expected {ty:?}, found {actual:?}"
                    );
                    exprs.push(expr);
                }
            }
        }
        Ok(exprs)
    }

    fn maybe_emit_ordinary_deduct(&mut self) -> Result<()> {
        let emit_check = self.planner.before_ordinary_op();
        if emit_check && !self.is_unreachable()? {
            self.emit_line("vm.deduct_1(host)?;");
        }
        Ok(())
    }

    fn decode_blocktype_sig(
        &self,
        bt: WasmBlockType,
    ) -> Result<(Vec<RustValTy>, Vec<RustValTy>)> {
        match bt {
            WasmBlockType::Empty => Ok((Vec::new(), Vec::new())),
            WasmBlockType::ValType(b) => {
                Ok((Vec::new(), vec![RustValTy::from_wire_byte(b)?]))
            }
            WasmBlockType::TypeIdx(idx) => {
                let sig = self
                    .module
                    .block_types
                    .get(usize::try_from(idx)?)
                    .with_context(|| {
                        format!("WASM blocktype index {idx} out of bounds")
                    })?;
                Ok((sig.params.clone(), sig.results.clone()))
            }
        }
    }

    pub(super) fn return_expr_from_slots(&self, slots: &[String]) -> String {
        let inner = match slots {
            [] => "()".to_owned(),
            [single] => single.clone(),
            many => format!("({})", many.join(", ")),
        };
        if self.is_cross_tail_step {
            let ret_slug = ret_sig_slug(&self.fn_results);
            format!("TailStep_{ret_slug}::Done({inner})")
        } else {
            inner
        }
    }

    pub(super) fn return_expr_from_top(&mut self) -> Result<String> {
        let ret_types = self.fn_results.clone();
        let exprs = self.peek_top_n_exprs(&ret_types)?;
        Ok(self.return_expr_from_slots(&exprs))
    }

    pub(super) fn emit_branch_to_depth(
        &mut self,
        depth: u32,
        indent: usize,
    ) -> Result<()> {
        let depth_usize = usize::try_from(depth)?;
        let frame_idx = self
            .ctrl_stack
            .len()
            .checked_sub(depth_usize.saturating_add(1))
            .with_context(|| {
                format!("WebAssembly branch depth {depth_usize} out of range")
            })?;
        let target = self
            .ctrl_stack
            .get(frame_idx)
            .context("Branch target frame missing")?
            .clone();
        let arity_types = if target.kind == CtrlKind::Loop {
            target.params
        } else {
            target.results
        };
        let src_exprs = self.peek_top_n_exprs(&arity_types)?;

        if target.kind == CtrlKind::Function {
            let ret_expr = self.return_expr_from_slots(&src_exprs);
            self.emit_line_at(indent, &format!("return Ok({ret_expr});"));
            return Ok(());
        }

        let mut temps = Vec::with_capacity(arity_types.len());
        for src in &src_exprs {
            let t = self.alloc_temp();
            self.emit_line_at(indent, &format!("let {t} = {src};"));
            temps.push(t);
        }
        for (i, (t, &ty)) in temps.iter().zip(arity_types.iter()).enumerate() {
            let dst = self.use_slot(target.stack_base.saturating_add(i), ty);
            self.emit_line_at(indent, &format!("{dst} = {t};"));
        }
        if target.kind == CtrlKind::Loop {
            self.emit_line_at(
                indent,
                &format!("continue 'blk_{};", target.label_id),
            );
        } else {
            self.emit_line_at(
                indent,
                &format!("break 'blk_{};", target.label_id),
            );
        }
        Ok(())
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Dispatches core WebAssembly opcodes identically to V2CheckpointPlanner"
    )]
    pub(super) fn lower_body(&mut self, bytes: &[u8]) -> Result<String> {
        let is_cap_yield = self.module.cap_yield_func_idx == Some(self.fn_idx);
        if is_cap_yield {
            self.emit_line("vm.sync_fast_budget();");
            self.emit_line("let __cap_res = host.request_capability(vm);");
            self.emit_line("vm.rearm_fast_budget();");
            self.emit_line("__cap_res?;");
            let ret_expr = self.return_expr_from_slots(&[]);
            self.emit_line(&format!("return Ok({ret_expr});"));
            return Ok(self.finalize_function_source());
        }

        if !self.use_self_tail_loop {
            self.emit_line("vm.deduct_1(host)?;");
        } else {
            self.emit_line_at(1, "'self_tail: loop {");
            self.emit_line("vm.deduct_1(host)?;");
            for idx in self.num_params..self.locals.len() {
                let ty = *self
                    .locals
                    .get(idx)
                    .context("Local variable index out of range")?;
                self.emit_line(&format!(
                    "let mut l{idx}: {} = {};",
                    ty.rust_ty(),
                    ty.zero_expr()
                ));
            }
        }

        let mut pos = 0usize;
        while pos < bytes.len() {
            let opcode = read_byte(bytes, &mut pos)?;

            // 1. Structural `else` (0x05)
            if opcode == 0x05 {
                self.planner.on_else();
                let (frame_indent, parent_unreach, then_unreach, stack_base, params) = {
                    let top = self.current_frame()?;
                    ensure!(
                        matches!(top.kind, CtrlKind::If { has_else: false }),
                        "Unexpected `else` (0x05) without matching `if`"
                    );
                    (
                        top.indent,
                        top.parent_unreachable,
                        top.unreachable,
                        top.stack_base,
                        top.params.clone(),
                    )
                };
                if !parent_unreach {
                    if !then_unreach {
                        self.flush_all_pure();
                    }
                    let outer_indent = frame_indent.saturating_sub(1);
                    self.emit_line_at(outer_indent, "} else {");
                    self.val_stack.truncate(stack_base);
                    for &ty in &params {
                        let d = self.val_stack.len();
                        let _ = self.use_slot(d, ty);
                        self.val_stack.push(StackVal::Slot(ty));
                    }
                }
                let top_mut = self.current_frame_mut()?;
                top_mut.kind = CtrlKind::If { has_else: true };
                top_mut.unreachable = parent_unreach;
                continue;
            }

            // 2. Structural `end` (0x0B)
            if opcode == 0x0B {
                self.planner.on_end();
                let should_flush_block_results = {
                    let top = self.current_frame()?;
                    top.kind != CtrlKind::Function
                        && !top.parent_unreachable
                        && !top.unreachable
                };
                if should_flush_block_results {
                    self.flush_all_pure();
                }
                let popped = self.ctrl_stack.pop().context(
                    "Unexpected `end` (0x0B) with empty control stack",
                )?;
                if popped.kind == CtrlKind::Function {
                    if !popped.unreachable {
                        let ret_expr = self.return_expr_from_top()?;
                        self.emit_line_at(
                            popped.indent,
                            &format!("return Ok({ret_expr});"),
                        );
                    }
                    if self.use_self_tail_loop {
                        if popped.unreachable {
                            self.emit_line_at(
                                popped.indent,
                                "return Err(WasmTrap::Unreachable);",
                            );
                        }
                        self.emit_line_at(1, "}");
                    }
                    break;
                }

                if !popped.parent_unreachable {
                    let outer_indent = popped.indent.saturating_sub(1);
                    match popped.kind {
                        CtrlKind::Block => {
                            self.emit_line_at(outer_indent, "}");
                        }
                        CtrlKind::Loop => {
                            self.emit_line_at(
                                popped.indent,
                                &format!("break 'blk_{};", popped.label_id),
                            );
                            self.emit_line_at(outer_indent, "}");
                        }
                        CtrlKind::If { .. } => {
                            let if_indent = outer_indent.saturating_sub(1);
                            self.emit_line_at(outer_indent, "}");
                            self.emit_line_at(if_indent, "}");
                        }
                        CtrlKind::Function => {}
                    }
                    self.val_stack.truncate(popped.stack_base);
                    for &ty in &popped.results {
                        let d = self.val_stack.len();
                        let _ = self.use_slot(d, ty);
                        self.val_stack.push(StackVal::Slot(ty));
                    }
                }
                continue;
            }

            // 3. `loop` (0x03)
            if opcode == 0x03 {
                let bt = read_blocktype(bytes, &mut pos)?;
                let (params, results) = self.decode_blocktype_sig(bt)?;
                self.planner.on_loop_header();
                let parent_unreach = self.is_unreachable()?;
                let label_id = self.next_label;
                self.next_label = self.next_label.saturating_add(1);
                let base_indent = self.current_indent();
                let stack_base = if parent_unreach {
                    self.val_stack.len()
                } else {
                    ensure!(
                        self.val_stack.len() >= params.len(),
                        "Stack underflow entering `loop` block parameters"
                    );
                    self.flush_all_pure();
                    self.val_stack.len().saturating_sub(params.len())
                };
                if !parent_unreach {
                    self.emit_line_at(
                        base_indent,
                        &format!("'blk_{label_id}: loop {{"),
                    );
                    self.emit_line_at(
                        base_indent.saturating_add(1),
                        "vm.deduct_1(host)?;",
                    );
                }
                self.ctrl_stack.push(CtrlFrame {
                    kind: CtrlKind::Loop,
                    label_id,
                    indent: if parent_unreach {
                        base_indent
                    } else {
                        base_indent.saturating_add(1)
                    },
                    params,
                    results,
                    stack_base,
                    parent_unreachable: parent_unreach,
                    unreachable: parent_unreach,
                });
                continue;
            }

            // 4. `block` (0x02) and `if` (0x04)
            if opcode == 0x02 || opcode == 0x04 {
                let bt = read_blocktype(bytes, &mut pos)?;
                let (params, results) = self.decode_blocktype_sig(bt)?;
                let emit_check = self.planner.before_block_or_if();
                let parent_unreach = self.is_unreachable()?;
                if emit_check && !parent_unreach {
                    self.emit_line("vm.deduct_1(host)?;");
                }
                let label_id = self.next_label;
                self.next_label = self.next_label.saturating_add(1);
                let base_indent = self.current_indent();

                if opcode == 0x02 {
                    let stack_base = if parent_unreach {
                        self.val_stack.len()
                    } else {
                        ensure!(
                            self.val_stack.len() >= params.len(),
                            "Stack underflow entering `block` parameters"
                        );
                        self.flush_all_pure();
                        self.val_stack.len().saturating_sub(params.len())
                    };
                    if !parent_unreach {
                        self.emit_line_at(
                            base_indent,
                            &format!("'blk_{label_id}: {{"),
                        );
                    }
                    self.ctrl_stack.push(CtrlFrame {
                        kind: CtrlKind::Block,
                        label_id,
                        indent: if parent_unreach {
                            base_indent
                        } else {
                            base_indent.saturating_add(1)
                        },
                        params,
                        results,
                        stack_base,
                        parent_unreachable: parent_unreach,
                        unreachable: parent_unreach,
                    });
                } else {
                    let cond_expr = if !parent_unreach {
                        Some(self.pop_expr(Some(RustValTy::I32))?.0)
                    } else {
                        None
                    };
                    let stack_base = if parent_unreach {
                        self.val_stack.len()
                    } else {
                        ensure!(
                            self.val_stack.len() >= params.len(),
                            "Stack underflow entering `if` parameters"
                        );
                        self.flush_all_pure();
                        self.val_stack.len().saturating_sub(params.len())
                    };
                    if let Some(cond) = cond_expr {
                        self.emit_line_at(
                            base_indent,
                            &format!("'blk_{label_id}: {{"),
                        );
                        self.emit_line_at(
                            base_indent.saturating_add(1),
                            &format!("if {cond} != 0 {{"),
                        );
                    }
                    self.ctrl_stack.push(CtrlFrame {
                        kind: CtrlKind::If { has_else: false },
                        label_id,
                        indent: if parent_unreach {
                            base_indent
                        } else {
                            base_indent.saturating_add(2)
                        },
                        params,
                        results,
                        stack_base,
                        parent_unreachable: parent_unreach,
                        unreachable: parent_unreach,
                    });
                }
                continue;
            }

            // 5. `memory.grow` (0x40) — dynamic bulk/grow checkpoint
            if opcode == 0x40 {
                self.planner.before_bulk_or_grow_op();
                let mem_idx = usize::try_from(read_uleb_u32(bytes, &mut pos)?)?;
                if !self.is_unreachable()? {
                    let (delta_expr, _, _, _) =
                        self.pop_expr(Some(RustValTy::I32))?;
                    let res = format!(
                        "vm.memory_grow({mem_idx}, {delta_expr}, host)?"
                    );
                    self.push_impure(RustValTy::I32, &res);
                }
                continue;
            }

            // 6. `0xFC` extended operations
            if opcode == 0xFC {
                let subop = read_uleb_u32(bytes, &mut pos)?;
                self.lower_fc_subop(subop, bytes, &mut pos)?;
                continue;
            }

            // All remaining instructions are ordinary operations for V2 metering.
            self.maybe_emit_ordinary_deduct()?;
            if self.is_unreachable()? {
                skip_instruction_immediates(opcode, bytes, &mut pos)?;
                continue;
            }
            self.lower_ordinary_op(opcode, bytes, &mut pos)?;
        }

        Ok(self.finalize_function_source())
    }

    fn lower_fc_subop(
        &mut self,
        subop: u32,
        bytes: &[u8],
        pos: &mut usize,
    ) -> Result<()> {
        match subop {
            8 => {
                // `memory.init $seg_idx $mem_idx`
                self.planner.before_bulk_or_grow_op();
                let seg_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let mem_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                if !self.is_unreachable()? {
                    let (len, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (src, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (dst, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    self.emit_line(&format!(
                        "vm.memory_init({mem_idx}, {seg_idx}, {dst}, {src}, {len}, host)?;"
                    ));
                }
            }
            10 => {
                // `memory.copy $dst_mem $src_mem`
                self.planner.before_bulk_or_grow_op();
                let dst_mem = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let src_mem = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                if !self.is_unreachable()? {
                    let (len, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (src, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (dst, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    self.emit_line(&format!(
                        "vm.memory_copy({dst_mem}, {src_mem}, {dst}, {src}, {len}, host)?;"
                    ));
                }
            }
            11 => {
                // `memory.fill $mem_idx`
                self.planner.before_bulk_or_grow_op();
                let mem_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                if !self.is_unreachable()? {
                    let (len, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (val, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (dst, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    self.emit_line(&format!(
                        "vm.memory_fill({mem_idx}, {dst}, {val}, {len}, host)?;"
                    ));
                }
            }
            12 => {
                // `table.init $seg_idx $table_idx`
                self.planner.before_bulk_or_grow_op();
                let seg_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let tbl_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                if !self.is_unreachable()? {
                    let (len, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (src, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (dst, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    self.emit_line(&format!(
                        "vm.table_init({tbl_idx}, {seg_idx}, {dst}, {src}, {len}, host)?;"
                    ));
                }
            }
            14 => {
                // `table.copy $dst_tbl $src_tbl`
                self.planner.before_bulk_or_grow_op();
                let dst_tbl = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let src_tbl = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                if !self.is_unreachable()? {
                    let (len, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (src, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (dst, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    self.emit_line(&format!(
                        "vm.table_copy({dst_tbl}, {src_tbl}, {dst}, {src}, {len}, host)?;"
                    ));
                }
            }
            15 => {
                // `table.grow $table_idx`
                self.planner.before_bulk_or_grow_op();
                let tbl_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                if !self.is_unreachable()? {
                    let (delta, _, _, _) =
                        self.pop_expr(Some(RustValTy::I32))?;
                    let (init_val, _, _, _) =
                        self.pop_expr(Some(RustValTy::Ref))?;
                    let res = format!(
                        "vm.table_grow({tbl_idx}, {init_val}, {delta}, host)?"
                    );
                    self.push_impure(RustValTy::I32, &res);
                }
            }
            17 => {
                // `table.fill $table_idx`
                self.planner.before_bulk_or_grow_op();
                let tbl_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                if !self.is_unreachable()? {
                    let (len, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    let (val, _, _, _) = self.pop_expr(Some(RustValTy::Ref))?;
                    let (dst, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                    self.emit_line(&format!(
                        "vm.table_fill({tbl_idx}, {dst}, {val}, {len}, host)?;"
                    ));
                }
            }
            0..=7 => {
                self.maybe_emit_ordinary_deduct()?;
                if !self.is_unreachable()? {
                    let (helper, src_ty, dst_ty) = match subop {
                        0 => (
                            "i32_trunc_sat_f32_s",
                            RustValTy::F32,
                            RustValTy::I32,
                        ),
                        1 => (
                            "i32_trunc_sat_f32_u",
                            RustValTy::F32,
                            RustValTy::I32,
                        ),
                        2 => (
                            "i32_trunc_sat_f64_s",
                            RustValTy::F64,
                            RustValTy::I32,
                        ),
                        3 => (
                            "i32_trunc_sat_f64_u",
                            RustValTy::F64,
                            RustValTy::I32,
                        ),
                        4 => (
                            "i64_trunc_sat_f32_s",
                            RustValTy::F32,
                            RustValTy::I64,
                        ),
                        5 => (
                            "i64_trunc_sat_f32_u",
                            RustValTy::F32,
                            RustValTy::I64,
                        ),
                        6 => (
                            "i64_trunc_sat_f64_s",
                            RustValTy::F64,
                            RustValTy::I64,
                        ),
                        _ => (
                            "i64_trunc_sat_f64_u",
                            RustValTy::F64,
                            RustValTy::I64,
                        ),
                    };
                    let (a, _, lr, sr) = self.pop_expr(Some(src_ty))?;
                    self.push_pure(
                        dst_ty,
                        format!("ops::{helper}({a})"),
                        lr,
                        sr,
                    );
                }
            }
            9 => {
                let seg_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                self.maybe_emit_ordinary_deduct()?;
                if !self.is_unreachable()? {
                    self.emit_line(&format!("vm.data_drop({seg_idx});"));
                }
            }
            13 => {
                let seg_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                self.maybe_emit_ordinary_deduct()?;
                if !self.is_unreachable()? {
                    self.emit_line(&format!("vm.elem_drop({seg_idx});"));
                }
            }
            16 => {
                let tbl_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                self.maybe_emit_ordinary_deduct()?;
                if !self.is_unreachable()? {
                    self.push_impure(
                        RustValTy::I32,
                        &format!("vm.table_size({tbl_idx})?"),
                    );
                }
            }
            other => {
                bail!(
                    "Unsupported 0xFC sub-opcode {other} in native substitute transpiler"
                );
            }
        }
        Ok(())
    }

    pub(super) fn emit_call_and_push_results(
        &mut self,
        call_expr: &str,
        results: &[RustValTy],
        depth_managed: bool,
    ) {
        if depth_managed {
            match results {
                [] => {
                    self.emit_line(&format!("{call_expr}?;"));
                }
                [single] => {
                    self.push_impure(*single, &format!("{call_expr}?"));
                }
                many => {
                    let temps: Vec<String> =
                        (0..many.len()).map(|_| self.alloc_temp()).collect();
                    self.emit_line(&format!(
                        "let ({}) = {call_expr}?;",
                        temps.join(", ")
                    ));
                    for (t, &ty) in temps.iter().zip(many.iter()) {
                        self.push_impure(ty, t);
                    }
                }
            }
            return;
        }
        self.emit_line("vm.enter_call()?;");
        self.emit_line(&format!("let __call_res = {call_expr};"));
        self.emit_line("vm.exit_call();");
        match results {
            [] => {
                self.emit_line("__call_res?;");
            }
            [single] => {
                self.push_impure(*single, "__call_res?");
            }
            many => {
                let temps: Vec<String> =
                    (0..many.len()).map(|_| self.alloc_temp()).collect();
                self.emit_line(&format!(
                    "let ({}) = __call_res?;",
                    temps.join(", ")
                ));
                for (t, &ty) in temps.iter().zip(many.iter()) {
                    self.push_impure(ty, t);
                }
            }
        }
    }
}
