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

//! Expression type inference and StageR-to-StageL/WASM end-to-end parity tests for [`WorkspaceWasmCompiler`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl<'a> WorkspaceWasmCompiler<'a> {
    pub(super) fn infer_expr_type(
        &self,
        fctx: &FuncEmitCtx<'_>,
        expr: &Expr,
    ) -> Result<StageLType> {
        match expr {
            Expr::Bool { .. } => Ok(StageLType::B),
            Expr::Int { value, .. } => Ok(value.stage_l_type()),
            Expr::Bytes { .. } => {
                Ok(StageLType::List(Box::new(StageLType::U8)))
            }
            Expr::List { elem_ty, .. } => Ok(StageLType::List(Box::new(
                self.canon_type(fctx.mod_idx, elem_ty)?,
            ))),
            Expr::TupleNew { elements, .. } => {
                let mut slot_tys = Vec::with_capacity(elements.len());
                for el in elements {
                    let ety = self.infer_expr_type(fctx, el)?;
                    if ety == StageLType::Never {
                        return Ok(StageLType::Never);
                    }
                    slot_tys.push(self.canon_type(fctx.mod_idx, &ety)?);
                }
                Ok(StageLType::Tuple(slot_tys))
            }
            Expr::StructNew {
                target,
                fields,
                span,
            } => {
                for f in fields {
                    if self.infer_expr_type(fctx, f)? == StageLType::Never {
                        return Ok(StageLType::Never);
                    }
                }
                let vm = self
                    .workspace
                    .modules
                    .get(fctx.mod_idx)
                    .context("Invalid module index")?;
                if let Some(ty) = vm.expr_types.get(&(span.line, span.col)) {
                    Ok(vm.canonicalize_type(ty))
                } else {
                    let raw = match target {
                        SymbolTarget::Ident(name) => StageLType::Struct(
                            StructTypeRef::Ident(name.clone()),
                        ),
                        SymbolTarget::Dc(dc) => {
                            StageLType::Struct(StructTypeRef::Dc(*dc))
                        }
                    };
                    Ok(vm.canonicalize_type(&raw))
                }
            }
            Expr::Field { base, index, .. } => {
                let base_ty = self.infer_expr_type(fctx, base)?;
                if base_ty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                let canon_base = self.canon_type(fctx.mod_idx, &base_ty)?;
                let (_, layout) = self.composite_layout(&canon_base)?;
                let idx = usize::try_from(*index)
                    .context("Field index exceeds usize")?;
                let (_, _, _, slot_ty) =
                    layout.get(idx).cloned().with_context(|| {
                        format!("Field index {index} out of bounds")
                    })?;
                Ok(slot_ty)
            }
            Expr::With { base, value, .. } => {
                let base_ty = self.infer_expr_type(fctx, base)?;
                if base_ty == StageLType::Never
                    || self.infer_expr_type(fctx, value)? == StageLType::Never
                {
                    return Ok(StageLType::Never);
                }
                self.canon_type(fctx.mod_idx, &base_ty)
            }
            Expr::BufNew { elem_ty, .. } => Ok(StageLType::Buf(Box::new(
                self.canon_type(fctx.mod_idx, elem_ty)?,
            ))),
            Expr::ValueRef { ty, target, span } => {
                if let Some(explicit_ty) = ty {
                    return self.canon_type(fctx.mod_idx, explicit_ty);
                }
                let vm = self
                    .workspace
                    .modules
                    .get(fctx.mod_idx)
                    .context("Invalid module index")?;
                if let Some(resolved_ty) =
                    vm.value_ref_types.get(&(span.line, span.col))
                {
                    return Ok(resolved_ty.clone());
                }
                if let SymbolTarget::Ident(name) = target
                    && let Some(var_entry) = fctx.lookup_var(name)
                {
                    return Ok(var_entry.ty().clone());
                }
                bail!("Missing resolved type for value reference at {span}")
            }
            Expr::Let { .. }
            | Expr::Const { .. }
            | Expr::Set { .. }
            | Expr::RoutineDecl(_)
            | Expr::Nop { .. }
            | Expr::While { .. }
            | Expr::ForEach { .. } => Ok(StageLType::Void),
            Expr::Break { .. }
            | Expr::Continue { .. }
            | Expr::Return { .. }
            | Expr::Fault { .. } => Ok(StageLType::Never),
            Expr::AnonRoutine(r) => bail!(
                "Anonymous routine at {} has no standalone value type",
                r.span
            ),
            Expr::InlineCall { span, .. } => bail!(
                "Internal WASM codegen error: unlowered inline routine call at {span}"
            ),
            Expr::Call { target, span, .. } => {
                let callee = self.resolve_callee(fctx, target, *span)?;
                Ok(callee.sig().return_type.clone())
            }
            Expr::Block { stmts, .. } => {
                let exprs: Vec<&Expr> = stmts
                    .iter()
                    .filter_map(|it| match it {
                        BlockItem::Expr(e) => Some(e),
                        BlockItem::Comment(_) => None,
                    })
                    .collect();
                let Some(last) = exprs.last() else {
                    return Ok(StageLType::Void);
                };
                // Account for nested routines declared inside `stmts`
                let mut temp_routines = HashMap::new();
                for e in &exprs {
                    if let Expr::RoutineDecl(r) = e {
                        let mut canon_params =
                            Vec::with_capacity(r.params.len());
                        for p in &r.params {
                            canon_params
                                .push(self.canon_type(fctx.mod_idx, &p.ty)?);
                        }
                        temp_routines.insert(
                            r.name.clone(),
                            NestedRoutineEntry {
                                func_idx: 0,
                                declaring_routine_id: fctx.routine_uid,
                                sig: RoutineSig {
                                    return_type: self.canon_type(
                                        fctx.mod_idx,
                                        &r.return_type,
                                    )?,
                                    params: canon_params,
                                    is_pub: false,
                                    dc_id: r.dc_id,
                                    may_fault: false,
                                },
                                captures: Vec::new(),
                            },
                        );
                    }
                }
                for e in exprs.iter().take(exprs.len().saturating_sub(1)) {
                    if self.infer_expr_type_with_extra(
                        fctx,
                        e,
                        &temp_routines,
                    )? == StageLType::Never
                    {
                        return Ok(StageLType::Never);
                    }
                }
                self.infer_expr_type_with_extra(fctx, last, &temp_routines)
            }
            Expr::If {
                cond,
                then_branch,
                else_branch,
                ..
            } => {
                if self.infer_expr_type(fctx, cond)? == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                let t = self.infer_expr_type(fctx, then_branch)?;
                let e = self.infer_expr_type(fctx, else_branch)?;
                Ok(match (t, e) {
                    (StageLType::Never, other) => other,
                    (other, _) => other,
                })
            }
            Expr::Unary { op, operand, .. } => {
                let oty = self.infer_expr_type(fctx, operand)?;
                if oty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                Ok(match op {
                    UnaryOp::Neg | UnaryOp::BitNot => oty,
                    UnaryOp::Not => StageLType::B,
                    UnaryOp::Clz | UnaryOp::Ctz | UnaryOp::Popcnt => {
                        StageLType::U32
                    }
                    UnaryOp::Len => StageLType::U64,
                    UnaryOp::BufFreeze => match oty {
                        StageLType::Buf(inner) => StageLType::List(inner),
                        other => other,
                    },
                    UnaryOp::RequestCapability => {
                        StageLType::List(Box::new(StageLType::U8))
                    }
                })
            }
            Expr::Binary {
                op, left, right, ..
            } => {
                let lty = self.infer_expr_type(fctx, left)?;
                if lty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                if !matches!(op, BinaryOp::And | BinaryOp::Or)
                    && self.infer_expr_type(fctx, right)? == StageLType::Never
                {
                    return Ok(StageLType::Never);
                }
                Ok(match op {
                    BinaryOp::Add
                    | BinaryOp::Sub
                    | BinaryOp::Mul
                    | BinaryOp::Div
                    | BinaryOp::Rem
                    | BinaryOp::WrapAdd
                    | BinaryOp::WrapSub
                    | BinaryOp::WrapMul
                    | BinaryOp::BitAnd
                    | BinaryOp::BitOr
                    | BinaryOp::BitXor
                    | BinaryOp::Shl
                    | BinaryOp::Shr
                    | BinaryOp::Rotl
                    | BinaryOp::Rotr
                    | BinaryOp::Concat => lty,
                    BinaryOp::And
                    | BinaryOp::Or
                    | BinaryOp::Eq
                    | BinaryOp::Ne
                    | BinaryOp::Lt
                    | BinaryOp::Le
                    | BinaryOp::Gt
                    | BinaryOp::Ge => StageLType::B,
                    BinaryOp::Get => match lty {
                        StageLType::List(inner) | StageLType::Buf(inner) => {
                            *inner
                        }
                        other => other,
                    },
                    BinaryOp::BufFill => StageLType::Buf(Box::new(lty)),
                    BinaryOp::BufPush | BinaryOp::BufExtend => StageLType::Void,
                })
            }
            Expr::Ternary {
                op,
                first,
                second,
                third,
                ..
            } => {
                let t1 = self.infer_expr_type(fctx, first)?;
                if t1 == StageLType::Never
                    || self.infer_expr_type(fctx, second)? == StageLType::Never
                    || self.infer_expr_type(fctx, third)? == StageLType::Never
                {
                    return Ok(StageLType::Never);
                }
                Ok(match op {
                    TernaryOp::Slice => t1,
                    TernaryOp::BufSet => StageLType::Void,
                })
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
                if self.infer_expr_type(fctx, inner)? == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                self.canon_type(fctx.mod_idx, target_ty)
            }
        }
    }

    fn infer_expr_type_with_extra(
        &self,
        fctx: &FuncEmitCtx<'_>,
        expr: &Expr,
        extra_routines: &HashMap<String, NestedRoutineEntry>,
    ) -> Result<StageLType> {
        if let Expr::Call {
            target: SymbolTarget::Ident(name),
            ..
        } = expr
            && let Some(nr) = extra_routines.get(name)
        {
            return Ok(nr.sig.return_type.clone());
        }
        self.infer_expr_type(fctx, expr)
    }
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
    use super::*;
    use crate::stagel3::dc_tokens::encode_module_to_dc_tokens;
    use crate::stagel3::parser::parse_module;
    use crate::stagel3::seed_linker::{
        bundle_dc_module_for_wasm_converter, sl3_to_dc_tokens_with_seed_graph,
    };
    use crate::stagel3::wasm_codegen::compile_sl3_to_dc_wasm_with_seed_graph;
    use ctb_formats_dcdata::stagel_dc_alloc::{
        DiscoveredStagelFile, reconcile_stagel_and_csv_in_memory,
    };
    use ctb_formats_dcdata::syntax::default_syntax_resolver;
    use ctb_formats_dcdata::wat::{ImplStage, wat_to_dc_shorthands};
    use ctb_formats_dcdata::{DcChar, DcShorthand, SeedGraphIndex};
    use ctb_formats_dcstring::converters::wasm::{
        DcWasmResourceLimits, DcWasmSession, SharedWasmTaskQuota,
        WasmStepOutcome, dcmstring_to_wasm,
        expand_graph_wasm_shorthands_to_dcmstring, run_dc_wasm_pure_conversion,
        run_dc_wasm_pure_conversion_with_resolver_and_quota,
        run_graph_wasm_tokens_on_dc_slice_with_quota,
    };
    use ctb_formats_dcstring::{DcMstr, DcMstring};
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;

    fn ascii_dcmstring(s: &str) -> DcMstring {
        let mut out = DcMstring::new();
        for ch in s.chars() {
            out.push_char(DcChar::from_u128(u128::from(u32::from(ch))));
        }
        out
    }

    fn load_stagel3_to_wasm_shorthands() -> &'static [DcShorthand] {
        static CACHE: OnceLock<Vec<DcShorthand>> = OnceLock::new();
        CACHE.get_or_init(|| {
            let wat_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
                "../dcdata/data-src/stage_0_impls/f1680_stagel3_to_wasm.wat",
            );
            let wat_src = std::fs::read_to_string(&wat_path)
                .expect("Failed to read f1680_stagel3_to_wasm.wat");
            wat_to_dc_shorthands(&wat_src).expect(
                "wat_to_dc_shorthands failed on f1680_stagel3_to_wasm.wat",
            )
        })
    }

    fn load_stagel3_to_wasm_bytes() -> &'static [u8] {
        static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
        BYTES.get_or_init(|| {
            let shorthands = load_stagel3_to_wasm_shorthands();
            let resolver = default_syntax_resolver();
            let compiler_dc_wasm = expand_graph_wasm_shorthands_to_dcmstring(
                shorthands,
                resolver.as_ref(),
            )
            .expect("expand_graph_wasm_shorthands_to_dcmstring failed");
            dcmstring_to_wasm(&compiler_dc_wasm)
                .expect("dcmstring_to_wasm failed on stagel3_to_wasm.wat")
        })
    }

    fn compile_dc_tokens_via_wat_compiler(
        raw_tokens: &[DcChar],
        seed_graph: &SeedGraphIndex,
    ) -> Result<DcMstring> {
        let resolver = default_syntax_resolver();
        let bundled = bundle_dc_module_for_wasm_converter(
            raw_tokens,
            seed_graph,
            resolver.as_ref(),
        )?;
        let mut input_doc = DcMstring::new();
        for tok in bundled {
            input_doc.push_char(tok);
        }
        let limits = DcWasmResourceLimits {
            max_instructions_per_step: 200_000_000,
            max_memory_pages: 256,
            max_step_output_bytes: 16 * 1024 * 1024,
            max_session_output_bytes: 16 * 1024 * 1024,
            ..DcWasmResourceLimits::default()
        };
        let mut session = DcWasmSession::from_wasm_bytes_with_limits(
            load_stagel3_to_wasm_bytes(),
            &input_doc,
            None,
            limits,
        )?;
        match session.step()? {
            WasmStepOutcome::Complete(doc) => Ok(doc),
            other => bail!("Unexpected converter step outcome: {other:?}"),
        }
    }

    fn run_target_with_high_quota(
        wasm_doc: &DcMstr,
        input: &DcMstr,
    ) -> Result<DcMstring> {
        let resolver = default_syntax_resolver();
        let quota = SharedWasmTaskQuota::new(DcWasmResourceLimits {
            max_instructions_per_step: 200_000_000,
            max_memory_pages: 256,
            ..DcWasmResourceLimits::default()
        });
        run_dc_wasm_pure_conversion_with_resolver_and_quota(
            wasm_doc,
            input,
            resolver.as_ref(),
            Some(quota),
        )
    }

    fn run_target_with_capabilities(
        wasm_doc: &DcMstr,
        input: &DcMstr,
    ) -> Result<DcMstring> {
        let resolver = default_syntax_resolver();
        let sg = SeedGraphIndex::shared()?;
        let limits = DcWasmResourceLimits {
            max_instructions_per_step: 200_000_000,
            max_memory_pages: 256,
            ..DcWasmResourceLimits::default()
        };
        let quota = SharedWasmTaskQuota::new(limits);
        let mut session = DcWasmSession::from_dc_wasm_with_limits(
            wasm_doc,
            input,
            sg.system_block_most_recent_node_id(),
            resolver.as_ref(),
            limits,
        )?;
        session.set_shared_task_quota(quota.clone())?;
        ctb_formats_dcstring::converters::run_wasm_session_pure_with_graph_capabilities(
            &mut session,
            resolver.as_ref(),
            Some(quota),
        )
    }

    fn assert_self_hosted_matches_rust_wasm(
        sl3_src: &str,
        seed_graph: &SeedGraphIndex,
        input: &DcMstr,
    ) -> Result<DcMstring> {
        let rust_dc_wasm =
            compile_sl3_to_dc_wasm_with_seed_graph(sl3_src, seed_graph)
                .context(
                    "during host Rust compile_sl3_to_dc_wasm_with_seed_graph",
                )?;
        let rust_out = run_target_with_high_quota(&rust_dc_wasm, input)
            .context("during host Rust target WASM execution")?;

        let dc_tokens = sl3_to_dc_tokens_with_seed_graph(sl3_src, seed_graph)
            .context("during sl3_to_dc_tokens_with_seed_graph")?;
        let wat_dc_wasm =
            compile_dc_tokens_via_wat_compiler(&dc_tokens, seed_graph)
                .context("during stagel3_to_wasm.wat compiler step")?;
        let _wasm_bytes = dcmstring_to_wasm(&wat_dc_wasm).context(
            "Self-hosted stagel3_to_wasm.wat output failed dcmstring_to_wasm",
        )?;
        let wat_out = run_target_with_high_quota(&wat_dc_wasm, input)
            .context("during self-hosted compiled target WASM execution")?;

        assert_eq!(
            wat_out, rust_out,
            "Self-hosted stagel3_to_wasm.wat output differed from host Rust wasm_codegen"
        );
        Ok(wat_out)
    }

    fn assert_self_hosted_runtime_traps(
        sl3_src: &str,
        seed_graph: &SeedGraphIndex,
        input: &DcMstr,
    ) -> Result<()> {
        let dc_tokens = sl3_to_dc_tokens_with_seed_graph(sl3_src, seed_graph)?;
        let wat_dc_wasm =
            compile_dc_tokens_via_wat_compiler(&dc_tokens, seed_graph)?;
        let _wasm_bytes = dcmstring_to_wasm(&wat_dc_wasm)?;
        ensure!(
            run_target_with_high_quota(&wat_dc_wasm, input).is_err(),
            "Expected compiled WASM target to trap on input"
        );
        Ok(())
    }

    fn assert_self_hosted_compile_traps_sl3(
        raw_sl3_unvalidated: &str,
        seed_graph: &SeedGraphIndex,
    ) -> Result<()> {
        let ast = parse_module(raw_sl3_unvalidated)?;
        let raw_tokens = encode_module_to_dc_tokens(&ast)?;
        ensure!(
            compile_dc_tokens_via_wat_compiler(&raw_tokens, seed_graph)
                .is_err(),
            "Expected stagel3_to_wasm.wat to trap at compile time on invalid StageL 3 source:\n{raw_sl3_unvalidated}"
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_self_hosted_stager3_to_stagel3_and_wasm() -> Result<()> {
        let sg = SeedGraphIndex::shared()?;
        let resolver = default_syntax_resolver();

        // 1. Bootstrap self-hosted `f1681` (`StageR3ToStageL3`) to Dc-WASM via `f1680_stagel3_to_wasm.wat`.
        let f1681_dc = DcChar::from_u128(
            ctb_utilities::format_id::FormatId::StageR3ToStageL3
                .dc_id()
                .unwrap(),
        );
        let entry_tokens =
            ctb_formats_dcdata::stagel3::seed_linker::build_entry_module_for_graph_routine_dc(
                f1681_dc, sg,
            )?;
        let bundled_f1681_tokens = bundle_dc_module_for_wasm_converter(
            &entry_tokens,
            sg,
            resolver.as_ref(),
        )?;
        let mut f1681_sl3_doc = DcMstring::new();
        for tok in bundled_f1681_tokens {
            f1681_sl3_doc.push_char(tok);
        }
        let bootstrap_limits = DcWasmResourceLimits {
            max_instructions_per_step: 1_000_000_000,
            max_memory_pages: 1024,
            max_step_output_bytes: 32 * 1024 * 1024,
            max_session_output_bytes: 32 * 1024 * 1024,
            ..DcWasmResourceLimits::default()
        };
        let mut bootstrap_session = DcWasmSession::from_wasm_bytes_with_limits(
            load_stagel3_to_wasm_bytes(),
            &f1681_sl3_doc,
            None,
            bootstrap_limits,
        )?;
        let f1681_dc_wasm = match bootstrap_session
            .step()
            .context("step 1: bootstrap f1680 compiling f1681")?
        {
            WasmStepOutcome::Complete(doc) => doc,
            other => bail!("Unexpected f1680 bootstrap outcome: {other:?}"),
        };
        let f1681_wasm_bytes = dcmstring_to_wasm(&f1681_dc_wasm)?;
        assert!(
            f1681_wasm_bytes.starts_with(b"\0asm"),
            "Expected valid WASM magic from f1680 compiling f1681"
        );

        let run_f1681_wasm_raw = |sr3_tokens: &[DcChar]| -> Result<DcMstring> {
            let mut sr3_doc = DcMstring::new();
            for &tok in sr3_tokens {
                sr3_doc.push_char(tok);
            }
            let mut s = DcWasmSession::from_wasm_bytes_with_limits(
                &f1681_wasm_bytes,
                &sr3_doc,
                None,
                bootstrap_limits,
            )?;
            match s.step()? {
                WasmStepOutcome::Complete(doc) => Ok(doc),
                other => bail!("Unexpected f1681 converter outcome: {other:?}"),
            }
        };

        // 2. End-to-end StageR 3 -> `f1681` (WASM) -> `f1680` (WASM) -> `tinywasm` execution,
        //    including 5,000-depth constant-stack tail-recursive `match`, `use std/math:`, `int`/`rat`, `dcs`/`s`, and `?`.
        let sr3_prog = r#"ns app/e2e_stager.
use std/math: canAdd canNeg wrapNeg bitAnd rotl i128Min u128Max }.
use std/bigint: gcd }.

brand u64/countTag.

struct accState:
    countTag/rem.
    u64/acc.

enum tailStep:
    :halt.
    accState/cont.

v/u64/tailSum tailStep/st
    match /st
        case halt: u64:0.
        case cont accState/s:
            const u64/n unwrap field /s rem:.
            const u64/cur field /s acc:.
            if eq /n u64:0
                /cur.
            else
                tailSum tailStep:cont structNew accState:
                    acc: wrapAdd /cur u64:1
                    rem: wrap countTag: wrapSub /n u64:1
                }.

v/result/b/verifyAll
    const u64/ts tailSum tailStep:cont structNew accState:
        rem: wrap countTag: u64:5000
        acc: u64:0
    }.
    const rat/r add makeRat? int:-6 int:8 } makeRat? int:5 int:4.
    const int/two conv? int: mul /r makeRat? int:4 int:1.
    const dcs/pure dcsFromS "x:y".
    const s/joined implode "-" explode ":" sFromDcs /pure.
    const b/okMath
        and canAdd int:1 int:2 }
            and not canAdd /i128Min i128:-1 } }
                and not canAdd /u128Max u128:1 } }
                    and not canNeg /i128Min } }
                        and eq wrapNeg /i128Min } /i128Min }
                            and eq bitAnd i128:15 i128:7 } i128:7 }
                                and eq rotl u128:1 u32:64 } u128:18446744073709551616 }
                                    eq gcd int:-12 int:18 } int:6.
    result/b:ok and /okMath and eq /ts u64:5000 } and eq /two int:2 } eq /joined "x-y".

pub v/l/u8/step l/u8/input
    if unwrapOr verifyAll } false
        concat b"OK:" /input.
    else
        b"FAIL".
"#;
        let sr3_tokens =
            ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(
                sr3_prog, sg,
            )?;
        let bundled_sr3 =
            ctb_formats_dcdata::stagel3::seed_linker::bundle_dc_module_dependencies(
                &sr3_tokens, sg,
            )?;
        let lowered_sl3_doc = run_f1681_wasm_raw(&bundled_sr3)
            .context("step 2: f1681 on sr3_prog")?;
        let lowered_sl3_tokens: Vec<DcChar> =
            lowered_sl3_doc.to_dc_string()?.chars().collect();
        let target_dc_wasm =
            compile_dc_tokens_via_wat_compiler(&lowered_sl3_tokens, sg)
                .context("step 2: f1680 on lowered sr3_prog")?;
        let out_doc =
            run_target_with_high_quota(&target_dc_wasm, &ascii_dcmstring("42"))
                .context("step 2: exec sr3_prog")?;
        assert_eq!(out_doc, ascii_dcmstring("OK:42"));

        // 2b. StageR 3 inline anonymous routine (`Dc 2240..Dc 2241`) + `?` propagation + `rec` (`Dc 2242`) tail recursion
        let sr3_anon_prog = r#"ns app/e2e_stager_anon.
v/u64/topSelf u64/rem u64/acc
    if eq /rem u64:0
        /acc.
    else
        rec wrapSub /rem u64:1 } wrapAdd /acc u64:1.

v/result/u64/checkInline u64/n
    let u64/ticks u64:0.
    const u64/doubled v/result/u64? u64/rem u64/acc }
            if eq /rem u64:0
                result/u64:ok /acc.
            else
                set /ticks wrapAdd /ticks u64:1.
                rec wrapSub /rem u64:1 } wrapAdd /acc u64:2.
        } /n u64:0.
    result/u64:ok wrapAdd /doubled wrapAdd /ticks topSelf u64:5000 u64:0.

pub v/l/u8/step l/u8/input
    if eq unwrapOr checkInline u64:10000 } u64:0 } u64:35000
        concat b"ANON:" /input.
    else
        b"FAIL".
"#;
        let sr3_anon_tokens =
            ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(
                sr3_anon_prog,
                sg,
            )?;
        let bundled_sr3_anon =
            ctb_formats_dcdata::stagel3::seed_linker::bundle_dc_module_dependencies(
                &sr3_anon_tokens,
                sg,
            )?;
        let lowered_anon_doc = run_f1681_wasm_raw(&bundled_sr3_anon)
            .context("step 2b: f1681 on sr3_anon_prog")?;
        let lowered_anon_tokens: Vec<DcChar> =
            lowered_anon_doc.to_dc_string()?.chars().collect();
        let _decoded_lowered_anon =
            ctb_formats_dcdata::stagel3::dc_tokens::decode_modules_from_dc_tokens(
                &lowered_anon_tokens,
            )?;
        let anon_dc_wasm =
            compile_dc_tokens_via_wat_compiler(&lowered_anon_tokens, sg)
                .context("step 2b: f1680 on lowered sr3_anon_prog")?;
        let anon_out =
            run_target_with_high_quota(&anon_dc_wasm, &ascii_dcmstring("OK"))
                .context("step 2b: exec sr3_anon_prog")?;
        assert_eq!(anon_out, ascii_dcmstring("ANON:OK"));

        // 3. Negative checks:
        //    (a) Non-exhaustive StageR `enum` `match` traps cleanly inside WASM `f1681`.
        let bad_sr3_tokens =
            ctb_formats_dcdata::stagel3::dc_tokens::sr3_to_dc_tokens(concat!(
                "ns app/bad_match.\n",
                "enum pair:\n    :a.\n    :b.\n\n",
                "pub v/l/u8/step l/u8/input\n",
                "    const i32/_x\n        match pair:a\n            case a: i32:1.\n",
                "    /input.\n",
            ))?;
        assert!(
            run_f1681_wasm_raw(&bad_sr3_tokens).is_err(),
            "Expected non-exhaustive StageR match to trap inside WASM f1681"
        );

        //    (b) StageL-faulting Stage 1 import (`std/math::add(i32, i32)`) traps inside WASM `f1681`.
        let fault_sr3_tokens =
            ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(
                concat!(
                    "ns app/bad_fault.\n",
                    "use std/math: add as slAdd ::.\n",
                    "pub v/l/u8/step l/u8/input\n",
                    "    const i32/_boom slAdd i32:1 i32:2.\n",
                    "    /input.\n",
                ),
                sg,
            )?;
        let fault_bundled =
            ctb_formats_dcdata::stagel3::seed_linker::bundle_dc_module_dependencies(
                &fault_sr3_tokens,
                sg,
            )?;
        assert!(
            run_f1681_wasm_raw(&fault_bundled).is_err(),
            "Expected StageL-faulting import in StageR 3 to trap inside WASM f1681"
        );

        // 4. End-to-end Stage 2 overlays (`std/math` + `std/dcs`), surrogate `0xD800` DcTF roundtrip,
        //    and all 4 `numberOutside*Range` errors through WASM `f1681` -> WASM `f1680` -> `tinywasm`.
        let sr3_stage2_prog = r#"ns app/e2e_stage2_dcs.
use std/math: canAdd min max signum abs gcd lcm }.
use std/dcs: dcFromU128 u128FromDc classifyDc dcKind dcIsUnicode dcUnicode dcShort dcFormat dcLong formatId dcFromInt dcFromUnicode dcFromShort dcFromFormat formatIdFromShorthand formatIdShorthand parseDcShorthand formatDcShorthand dcsSingleton dcsFromList dcsToList encodeDcsDctf decodeDcsDctf }.

v/u32/errCode error/e
    match /e
        case numberOutsideDcRange: u32:1.
        case numberOutsideShortDcRange: u32:2.
        case numberOutsideFormatRange: u32:3.
        case numberOutsideUnicodeRange: u32:4.
        else u32:0.

v/b/checkStage2AndSurr
    const b/okMath
        and canAdd u64:1 u64:2 }
            and eq min i32:-5 i32:3 } i32:-5 }
                and eq max u64:4 u64:9 } u64:9 }
                    and eq signum i64:-7 } i64:-1 }
                        and eq gcd int:-12 int:18 } int:6 }
                            and eq lcm int:-12 int:18 } int:36 }
                                eq abs i32:-2147483648 } result/i32:err error:overflow.
    const dc/s1 dcFromU128 u128:55296.
    const dc/s2 dc:ud800.
    const dc/sp unwrapOr parseDcShorthand "ud800" } dc:u0.
    const dcs/seq dcsFromList l/dc: /s1 dc:256 dc:f657 }.
    const b/okDctf
        match decodeDcsDctf encodeDcsDctf /seq
            case ok dcs/dec: eq /dec /seq.
            case err error/ignoredErr: false.
    const b/okKind
        match classifyDc /s2
            case unicode u32/cp: eq /cp u32:55296.
            else false.
    const b/okFmt
        match formatIdFromShorthand "f657"
            case ok formatId/fid: and eq formatIdShorthand /fid } "f657" } eq dcFromFormat /fid } dc:f657.
            case err error/ignoredErr: false.
    const b/okOpts
        and eq dcUnicode /s1 } option/u32:some u32:55296 } }
            and eq dcShort dc:256 } option/u32:some u32:256 } }
                and isSome dcFormat dc:f657 } }
                    and eq dcLong dc:l8589934592 } option/u128:some u128:8589934592 } }
                        and eq len dcsToList dcsSingleton /s1 } } } u64:1 }
                            dcIsUnicode /s1.
    const b/e1
        match dcFromInt int:-1
            case err error/e: eq errCode /e } u32:1.
            else false.
    const b/e2
        match dcFromShort u32:1114112
            case err error/e: eq errCode /e } u32:2.
            else false.
    const b/e3
        match formatIdFromShorthand "f1114112"
            case err error/e: eq errCode /e } u32:3.
            else false.
    const b/e4
        match dcFromUnicode u32:1114112
            case err error/e: eq errCode /e } u32:4.
            else false.
    const b/okErrs and /e1 and /e2 and /e3 /e4.
    and /okMath
        and eq /s1 /s2 }
            and eq /sp /s1 }
                and eq u128FromDc /s1 } u128:55296 }
                    and eq formatDcShorthand /s1 } "ud800" }
                        and /okKind
                            and /okOpts
                                and /okDctf
                                    and /okFmt
                                        /okErrs.

pub v/l/u8/step l/u8/input
    if checkStage2AndSurr
        concat b"OVL:" /input.
    else
        b"FAIL".
"#;
        let s2_tokens =
            ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(
                sr3_stage2_prog,
                sg,
            )?;
        let s2_bundled =
            ctb_formats_dcdata::stagel3::seed_linker::bundle_dc_module_dependencies(
                &s2_tokens,
                sg,
            )?;
        let s2_lowered_doc = run_f1681_wasm_raw(&s2_bundled)?;
        let s2_lowered_tokens: Vec<DcChar> =
            s2_lowered_doc.to_dc_string()?.chars().collect();
        let s2_target_wasm =
            compile_dc_tokens_via_wat_compiler(&s2_lowered_tokens, sg)?;
        let s2_out = run_target_with_high_quota(
            &s2_target_wasm,
            &ascii_dcmstring("99"),
        )?;
        assert_eq!(s2_out, ascii_dcmstring("OVL:99"));

        // 5. Pure `.sl3` bundle for `f1680` must exclude Stage 2 `.sr3` strata, and
        //    cross-stratum `pub` collisions must trap inside BOTH WASM `f1681` and WASM `f1680`.
        let pure_sl3_toks =
            ctb_formats_dcdata::stagel3::seed_linker::sl3_to_dc_tokens_with_seed_graph(
                concat!(
                    "ns app/pure_sl3.\n",
                    "use std/math: canAdd ::.\n",
                    "use std/dcs: dcFromU128 ::.\n",
                    "pub v/l/u8/step l/u8/input :: /input.\n",
                ),
                sg,
            )?;
        let pure_dep_bundle =
            ctb_formats_dcdata::stagel3::seed_linker::bundle_dc_module_dependencies(
                &pure_sl3_toks,
                sg,
            )?;
        let pure_bundle_mods =
            ctb_formats_dcdata::stagel3::dc_tokens::decode_modules_from_dc_tokens(
                &pure_dep_bundle,
            )?;
        assert!(
            !pure_bundle_mods.is_empty()
                && !pure_dep_bundle
                    .contains(&ctb_formats_dcdata::dc::DC_BEGIN_STAGER_MODULE),
            "Pure StageL 3 bundle for f1680 must exclude StageR 3 modules"
        );
        let pure_target_wasm =
            compile_dc_tokens_via_wat_compiler(&pure_sl3_toks, sg)?;
        let pure_out = run_target_with_high_quota(
            &pure_target_wasm,
            &ascii_dcmstring("ok"),
        )?;
        assert_eq!(pure_out, ascii_dcmstring("ok"));

        for (label, s1_col, s2_col) in [
            (
                "same-param routine",
                "ns app/wcol.\npub v/u32/f u32/x :: /x.\n",
                "ns app/wcol.\npub v/u32/f u32/x :: /x.\n",
            ),
            (
                "differing-arity routine",
                "ns app/wcol.\npub v/u32/f u32/x :: /x.\n",
                "ns app/wcol.\npub v/u32/f u32/x u32/y :: /x.\n",
            ),
            (
                "pub const",
                "ns app/wcol.\npub u32/K u32:1.\n",
                "ns app/wcol.\npub u32/K u32:2.\n",
            ),
            (
                "pub type",
                "ns app/wcol.\npub struct item: u32.\n",
                "ns app/wcol.\npub type u32/item.\n",
            ),
        ] {
            let m1 = parse_module(s1_col)?;
            let mut sr_col_tokens = encode_module_to_dc_tokens(&m1)?;
            sr_col_tokens.extend(
                ctb_formats_dcdata::stagel3::dc_tokens::sr3_to_dc_tokens(
                    s2_col,
                )?,
            );
            assert!(
                run_f1681_wasm_raw(&sr_col_tokens).is_err(),
                "[{label}] WASM f1681 must trap on cross-stratum pub collision"
            );

            // Lower `s2_col` as pure StageL 3 to confirm WASM `f1680` also traps directly on cross-stratum `pub` collisions.
            let m2_sl_src = s2_col
                .replace("pub type u32/item.\n", "pub struct item: u32.\n");
            let m2_sl = parse_module(&m2_sl_src)?;
            let mut sl_col_tokens = encode_module_to_dc_tokens(&m1)?;
            sl_col_tokens.extend(encode_module_to_dc_tokens(&m2_sl)?);
            assert!(
                compile_dc_tokens_via_wat_compiler(&sl_col_tokens, sg).is_err(),
                "[{label}] WASM f1680 must trap on cross-stratum pub collision"
            );
        }

        // 6. StageR 3 `Dc 2616` (`requestCapability`) on BOTH `dcs -> result/dcs` and `s -> result/s`
        //    lowered via self-hosted `f1681` + `f1680` and driven by Option B graph capabilities.
        let sr3_cap_prog = r#"ns app/cap_sr3.
use std/dcs: decodeDcsDctf encodeDcsDctf }.

v/dcs/stepDcs dcs/req
    match requestCapability /req
        case err error/e1: conv dcs: l/dc: dc:u21 }.
        case ok dcs/r1:
            match requestCapability sFromDcs /req
                case err error/e2: conv dcs: l/dc: dc:u22 }.
                case ok s/r2: concat /r1 dcsFromS /r2.

pub v/l/u8/step l/u8/input
    match decodeDcsDctf /input
        case err error/ignored: l/u8: u8:63 }.
        case ok dcs/req: encodeDcsDctf stepDcs /req.
"#;
        let sr3_cap_tokens =
            ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(
                sr3_cap_prog,
                sg,
            )?;
        let sr3_cap_bundled =
            ctb_formats_dcdata::stagel3::seed_linker::bundle_dc_module_dependencies(
                &sr3_cap_tokens,
                sg,
            )?;
        let sr3_cap_lowered = run_f1681_wasm_raw(&sr3_cap_bundled)?;
        let sr3_cap_lowered_tokens: Vec<DcChar> =
            sr3_cap_lowered.to_dc_string()?.chars().collect();
        let sr3_cap_wasm =
            compile_dc_tokens_via_wat_compiler(&sr3_cap_lowered_tokens, sg)?;

        let wm = sg
            .system_block_most_recent_node_id()
            .context("Expected non-empty seed graph watermark")?;
        let mut cap_in = DcMstring::new();
        cap_in.push_char(ctb_formats_dcdata::dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY);
        cap_in.push_char(
            ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
        );
        cap_in.push_char(ctb_formats_dcdata::dc::DC_WILDCARD_PATTERN);
        let mut expected_cap_out = DcMstring::new();
        for _ in 0..2 {
            expected_cap_out.push_char(
                ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            );
            expected_cap_out.push_char(DcChar::from_u128(wm));
        }
        let sr3_cap_out = run_target_with_capabilities(&sr3_cap_wasm, &cap_in)?;
        assert_eq!(sr3_cap_out, expected_cap_out);

        Ok(())
    }
}
