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

//! Thin host-tooling execution adapter routing StageL/StageR normalization,
//! formatting, linting, workspace validation, `: @dc` artifact compilation,
//! module dependency bundling, and `Dc 1939` minimal queries directly through
//! the per-node in-graph substitutes in `ctb-sub-std-core` and `ctb-sub-std-formats`.

use ::std::cell::RefCell;
use ::std::collections::BTreeSet;
use ::std::rc::Rc;
use ::std::result::Result;
use ::std::sync::Arc;

use ctb_wasm_substitute_rt::{
    CtbList, GraphSubCtx, SubstituteVm, WASM_PAGE_BYTES, WasmLinearMemory,
    WasmSubstituteHost, WasmTrap,
};

/// Whether generated in-graph Rust substitutes were present when compiling `ctb-sub-std-formats`.
#[cfg(ctb_has_generated_substitutes)]
pub const HAS_GENERATED_SUBSTITUTES: bool = true;

/// Whether generated in-graph Rust substitutes were present when compiling `ctb-sub-std-formats`.
#[cfg(not(ctb_has_generated_substitutes))]
pub const HAS_GENERATED_SUBSTITUTES: bool = false;

/// Raw lint diagnostic item `(file_utf8, one_based_line, message_utf8)`.
pub type RawLintItem = (Arc<[u8]>, u64, Arc<[u8]>);

/// Raw unassigned `: @dc` declaration site `(file_idx, one_based_line, kind_utf8, name_utf8)`.
pub type RawUnassignedSite = (u64, u64, Arc<[u8]>, Arc<[u8]>);

type CapHandlerFn = Rc<dyn Fn(&[u8]) -> Vec<u8>>;

::std::thread_local! {
    static ACTIVE_CAP_HANDLER: RefCell<Option<CapHandlerFn>> = RefCell::new(None);
}

struct CapGuard {
    prev: Option<CapHandlerFn>,
}

impl Drop for CapGuard {
    fn drop(&mut self) {
        let prev = self.prev.take();
        ACTIVE_CAP_HANDLER.with(|cell| {
            *cell.borrow_mut() = prev;
        });
    }
}

/// Executes `run` with `handler` servicing `Dc 2616` host capability calls on the current thread.
pub fn with_capability_handler<R>(
    handler: Rc<dyn Fn(&[u8]) -> Vec<u8>>,
    run: impl FnOnce() -> R,
) -> R {
    let prev = ACTIVE_CAP_HANDLER.with(|cell| cell.borrow_mut().replace(handler));
    let _guard = CapGuard { prev };
    run()
}

struct UnlimitedHostBridge;

impl WasmSubstituteHost for UnlimitedHostBridge {
    fn suspend_on_quota(
        &mut self,
        vm: &mut SubstituteVm,
    ) -> Result<(), WasmTrap> {
        vm.quota_remaining = u64::MAX / 2;
        Ok(())
    }

    fn request_capability(
        &mut self,
        vm: &mut SubstituteVm,
    ) -> Result<(), WasmTrap> {
        let req_vec = {
            let mem = vm.memory(0).ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
            let hdr = mem.load_bytes(8, 8)?;
            let &[p0, p1, p2, p3, l0, l1, l2, l3] = hdr else {
                return Err(WasmTrap::OutOfBoundsMemoryAccess);
            };
            let ptr = usize::try_from(u32::from_le_bytes([p0, p1, p2, p3]))
                .map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
            let len = usize::try_from(u32::from_le_bytes([l0, l1, l2, l3]))
                .map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
            mem.load_bytes(ptr, len)?.to_vec()
        };

        let handler = ACTIVE_CAP_HANDLER
            .with(|cell| cell.borrow().clone())
            .ok_or(WasmTrap::HostAbort)?;
        let resp = handler(&req_vec);

        let resp_ptr: usize = 16;
        let resp_ptr_u32: u32 = 16;
        let resp_len_u32 =
            u32::try_from(resp.len()).map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
        let needed = resp_ptr
            .checked_add(resp.len())
            .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
        let cur_pages = vm
            .memory(0)
            .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?
            .page_count();
        let cur_bytes = cur_pages.saturating_mul(WASM_PAGE_BYTES);
        if needed > cur_bytes {
            let extra = needed.saturating_sub(cur_bytes).div_ceil(WASM_PAGE_BYTES).max(1);
            let delta = u32::try_from(extra)
                .map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
            let mem = vm
                .memory_mut(0)
                .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
            if mem.grow_host(delta).is_none() {
                return Err(WasmTrap::OutOfBoundsMemoryAccess);
            }
        }
        let mem = vm
            .memory_mut(0)
            .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
        if !resp.is_empty() {
            mem.store_bytes(resp_ptr, &resp)?;
        }
        let [rp0, rp1, rp2, rp3] = resp_ptr_u32.to_le_bytes();
        let [rl0, rl1, rl2, rl3] = resp_len_u32.to_le_bytes();
        let hdr = [rp0, rp1, rp2, rp3, rl0, rl1, rl2, rl3];
        mem.store_bytes(0, &hdr)?;
        Ok(())
    }
}

#[cfg(ctb_has_generated_substitutes)]
fn run_with_ctx<T>(
    f: impl FnOnce(&mut GraphSubCtx<'_, '_>) -> Result<T, WasmTrap>,
) -> Result<T, WasmTrap> {
    let mut vm = SubstituteVm::new(
        vec![WasmLinearMemory::new(1, None)],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    vm.quota_remaining = u64::MAX / 2;
    vm.max_mem_pages = u64::MAX / 2;
    vm.phys_max_mem_pages = u64::MAX / 2;
    vm.begin_fast_epoch();
    let mut host = UnlimitedHostBridge;
    let mut consts = BTreeSet::new();
    let res = {
        let mut ctx = GraphSubCtx::new(&mut vm, &mut host, &mut consts);
        f(&mut ctx)
    };
    vm.end_fast_epoch();
    res
}

#[cfg(not(ctb_has_generated_substitutes))]
fn run_with_ctx<T>(
    _f: impl FnOnce(&mut GraphSubCtx<'_, '_>) -> Result<T, WasmTrap>,
) -> Result<T, WasmTrap> {
    let _ = (
        WasmLinearMemory::new(0, None),
        BTreeSet::<u128>::new(),
        &UnlimitedHostBridge,
    );
    Err(WasmTrap::HostAbort)
}

#[inline]
fn to_arc_bytes(list: &CtbList<u8>) -> Arc<[u8]> {
    Arc::from(list.as_slice())
}

#[inline]
fn to_arc_u64(list: &CtbList<u64>) -> Arc<[u64]> {
    Arc::from(list.as_slice())
}

/// Lowers StageR 3 / StageL 3 Token-Dc DcTF bytes into StageL 3 Token-Dc DcTF bytes (`f1681`).
pub fn lower_stager3_dctf_to_stagel3(
    dctf_bytes: &[u8],
) -> Result<Arc<[u8]>, WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let input = CtbList::from_slice(dctf_bytes);
            let (ok, toks) =
                ctb_sub_std_core::std::dctf::r_decodeDcStream_l8589980664(
                    ctx, &input,
                )?;
            if !ok {
                return Err(WasmTrap::Unreachable);
            }
            let lowered = ctb_sub_std_core::std::stager3_to_stagel3::r_stager3ToStagel3Tokens_l8589983114(
                ctx, &toks,
            )?;
            let enc =
                ctb_sub_std_core::std::dctf::r_encodeDcStream_l8589980662(
                    ctx, &lowered,
                )?;
            Ok(to_arc_bytes(&enc))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, dctf_bytes);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Parses raw `.sr3` source bytes into `(ok, dctf_bytes, decl_lines, err_utf8)`.
pub fn parse_sr3_with_decl_lines(
    source_bytes: &[u8],
) -> Result<(bool, Arc<[u8]>, Arc<[u64]>, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(source_bytes);
            let (ok, dctf, lines, err) = crate::std::formats::stager::host_bridge::r_bridgeParseSr3WithDeclLines_l8590017942(ctx, &arg)?;
            Ok((ok, to_arc_bytes(&dctf), to_arc_u64(&lines), to_arc_bytes(&err)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, source_bytes);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Normalizes StageL 3 `.sl3` source bytes into `.sli3`.
pub fn normalize_sl3(input: &[u8]) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(input);
            let (ok, out) = crate::std::formats::stager::host_bridge::r_bridgeNormalizeSl3_l8590017931(ctx, &arg)?;
            Ok((ok, to_arc_bytes(&out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, input);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Normalizes StageR 3 `.sr3` source bytes into `.sri3`.
pub fn normalize_sr3(input: &[u8]) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(input);
            let (ok, out) = crate::std::formats::stager::host_bridge::r_bridgeNormalizeSr3_l8590017932(ctx, &arg)?;
            Ok((ok, to_arc_bytes(&out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, input);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Decodes a normalized `.sli3` / `.sri3` quoted literal interior.
pub fn decode_sri3_body(body: &[u8]) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(body);
            let (ok, out) = crate::std::formats::stager::host_bridge::r_bridgeDecodeSri3Body_l8590017933(ctx, &arg)?;
            Ok((ok, to_arc_bytes(&out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, body);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Lints `.sl3` (`0`), `.sr3` (`1`), `.em3` (`2`), or auto (`255`) source text.
pub fn lint_source(
    lang_kind: u8,
    rel_path_utf8: &[u8],
    source_utf8: &[u8],
) -> Result<(Arc<[u64]>, Arc<[Arc<[RawLintItem]>]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let rp = CtbList::from_slice(rel_path_utf8);
            let src = CtbList::from_slice(source_utf8);
            let (counts, buckets) = crate::std::formats::stager::host_bridge::r_bridgeLintSource_l8590017934(
                ctx, lang_kind, &rp, &src,
            )?;
            let out_buckets: Vec<Arc<[RawLintItem]>> = buckets
                .as_slice()
                .iter()
                .map(|b| {
                    let items: Vec<RawLintItem> = b
                        .as_slice()
                        .iter()
                        .map(|(f, ln, m)| (to_arc_bytes(f), *ln, to_arc_bytes(m)))
                        .collect();
                    Arc::from(items)
                })
                .collect();
            Ok((to_arc_u64(&counts), Arc::from(out_buckets)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, lang_kind, rel_path_utf8, source_utf8);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Formats a Token-Dc module (`dctf_bytes`) to `.sl3` (`is_sr = false`) or `.sr3` (`is_sr = true`).
pub fn format_module_dc_tokens(
    dctf_bytes: &[u8],
    is_sr: bool,
    strict: bool,
) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(dctf_bytes);
            let (ok, out) = crate::std::formats::stager::host_bridge::r_bridgeFormatModuleDcTokens_l8590017935(
                ctx, &arg, is_sr, strict,
            )?;
            Ok((ok, to_arc_bytes(&out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, dctf_bytes, is_sr, strict);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Formats a standalone Token-Dc top-level declaration (`dctf_bytes`).
pub fn format_top_decl_dc_tokens(
    dctf_bytes: &[u8],
    is_sr: bool,
) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(dctf_bytes);
            let (ok, out) = crate::std::formats::stager::host_bridge::r_bridgeFormatTopDeclDcTokens_l8590017936(
                ctx, &arg, is_sr,
            )?;
            Ok((ok, to_arc_bytes(&out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, dctf_bytes, is_sr);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Reconstructs and formats a `Dc 2240..2241` routine decomposition.
pub fn format_routine_decomp_dc_tokens(
    dctf_bytes: &[u8],
    name_utf8: &[u8],
    is_pub: bool,
    pub_dc_syntax: bool,
    opt_dc_dctf: &[u8],
    force_stager: bool,
) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let dt = CtbList::from_slice(dctf_bytes);
            let nm = CtbList::from_slice(name_utf8);
            let od = CtbList::from_slice(opt_dc_dctf);
            let (ok, out) = crate::std::formats::stager::host_bridge::r_bridgeFormatRoutineDecompDcTokens_l8590017937(
                ctx,
                &dt,
                &nm,
                is_pub,
                pub_dc_syntax,
                &od,
                force_stager,
            )?;
            Ok((ok, to_arc_bytes(&out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (
                ctx,
                dctf_bytes,
                name_utf8,
                is_pub,
                pub_dc_syntax,
                opt_dc_dctf,
                force_stager,
            );
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Decodes and re-encodes one or more Token-Dc modules (`dctf_bytes`).
pub fn roundtrip_modules_dc_tokens(
    dctf_bytes: &[u8],
) -> Result<(bool, Arc<[Arc<[u8]>]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(dctf_bytes);
            let (ok, mods) = crate::std::formats::stager::host_bridge::r_bridgeRoundtripModulesDcTokens_l8590017938(ctx, &arg)?;
            let out: Vec<Arc<[u8]>> =
                mods.as_slice().iter().map(to_arc_bytes).collect();
            Ok((ok, Arc::from(out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, dctf_bytes);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Decodes and re-encodes a standalone `Dc 2206..2207` test suite.
pub fn roundtrip_test_suite_dc_tokens(
    dctf_bytes: &[u8],
) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(dctf_bytes);
            let (ok, out) = crate::std::formats::stager::host_bridge::r_bridgeRoundtripTestSuiteDcTokens_l8590017939(ctx, &arg)?;
            Ok((ok, to_arc_bytes(&out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, dctf_bytes);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Parses and formats `.sl3` (`is_sr = false`) or `.sr3` (`is_sr = true`) source UTF-8.
pub fn format_source(
    source_utf8: &[u8],
    is_sr: bool,
    strict: bool,
) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(source_utf8);
            let (ok, out) = crate::std::formats::stager::host_bridge::r_bridgeFormatSource_l8590017940(
                ctx, &arg, is_sr, strict,
            )?;
            Ok((ok, to_arc_bytes(&out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, source_utf8, is_sr, strict);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Parses `.sl3` or `.sr3` source UTF-8 into module Token-Dc DcTF bytes.
pub fn parse_source_to_module_dc_tokens(
    source_utf8: &[u8],
    is_sr: bool,
) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(source_utf8);
            let (ok, out) = crate::std::formats::stager::host_bridge::r_bridgeParseSourceToModuleDcTokens_l8590017941(
                ctx, &arg, is_sr,
            )?;
            Ok((ok, to_arc_bytes(&out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, source_utf8, is_sr);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Compiles `.em3` source UTF-8/DcTF bytes into StageR 3 module Token-Dc DcTF bytes.
pub fn compile_em3_source_to_module_dc_tokens(
    source_utf8: &[u8],
) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(source_utf8);
            match crate::std::formats::em3::r_compileEm3BytesToStageR3_l8590015098(
                ctx, &arg,
            )? {
                crate::std::formats::em3::diag::E_em3DcsRes_l8590008332::V_ok(
                    toks,
                ) => {
                    let enc =
                        ctb_sub_std_core::std::dcs::r_encodeDcsDctf_l8589987672(
                            ctx, &toks,
                        )?;
                    Ok((true, to_arc_bytes(&enc)))
                }
                crate::std::formats::em3::diag::E_em3DcsRes_l8590008332::V_err(
                    diag,
                ) => {
                    let span = diag.0.f_span;
                    let msg = format!(
                        "EM3 compile error at {}:{}",
                        span.f_line, span.f_col
                    );
                    Ok((false, Arc::from(msg.into_bytes())))
                }
            }
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, source_utf8);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Returns `true` iff standalone top-level declaration `dctf_bytes` uses StageR 3.
pub fn top_decl_uses_stager(dctf_bytes: &[u8]) -> Result<bool, WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(dctf_bytes);
            crate::std::formats::stager::host_bridge::r_bridgeTopDeclUsesStager_l8590017943(ctx, &arg)
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, dctf_bytes);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Returns `true` iff standalone `Dc 2240..2241` routine `dctf_bytes` uses StageR 3.
pub fn anon_routine_uses_stager(dctf_bytes: &[u8]) -> Result<bool, WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(dctf_bytes);
            crate::std::formats::stager::host_bridge::r_bridgeAnonRoutineUsesStager_l8590017944(ctx, &arg)
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, dctf_bytes);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Validates a workspace of `(has_path, path_utf8, source_utf8)` modules.
pub fn validate_workspace(
    raw_inputs: &[(bool, Arc<[u8]>, Arc<[u8]>)],
    default_is_stager: bool,
) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let items: Vec<(bool, CtbList<u8>, CtbList<u8>)> = raw_inputs
                .iter()
                .map(|(hp, p, s)| {
                    (*hp, CtbList::from_slice(p), CtbList::from_slice(s))
                })
                .collect();
            let arg = CtbList::from_vec(items);
            let (ok, err) = crate::std::formats::stager::host_bridge::r_bridgeValidateWorkspace_l8590017946(
                ctx,
                &arg,
                default_is_stager,
            )?;
            Ok((ok, to_arc_bytes(&err)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, raw_inputs, default_is_stager);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Validates a topologically ordered list of `(forbid_sl_internal, mod_dctf, refs_dctf)` Token-Dc modules.
pub fn validate_ordered_modules(
    raw_ordered: &[(bool, Arc<[u8]>, Arc<[u8]>)],
) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let items: Vec<(bool, CtbList<u8>, CtbList<u8>)> = raw_ordered
                .iter()
                .map(|(f, m, r)| {
                    (*f, CtbList::from_slice(m), CtbList::from_slice(r))
                })
                .collect();
            let arg = CtbList::from_vec(items);
            let (ok, err) = crate::std::formats::stager::host_bridge::r_bridgeValidateOrderedModules_l8590017947(
                ctx, &arg,
            )?;
            Ok((ok, to_arc_bytes(&err)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, raw_ordered);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Inserts `: @dc l<id>` directives `(one_based_line, dec_entity_id_ascii)` into `original_utf8`.
pub fn insert_dc_directives(
    original_utf8: &[u8],
    insertions: &[(u64, Arc<[u8]>)],
) -> Result<(bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let orig = CtbList::from_slice(original_utf8);
            let ins_vec: Vec<(u64, CtbList<u8>)> = insertions
                .iter()
                .map(|(ln, id)| (*ln, CtbList::from_slice(id)))
                .collect();
            let ins = CtbList::from_vec(ins_vec);
            let (ok, out) = crate::std::formats::stager::host_bridge::r_bridgeInsertDcDirectives_l8590017949(
                ctx, &orig, &ins,
            )?;
            Ok((ok, to_arc_bytes(&out)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, original_utf8, insertions);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Scans `(path_utf8, source_utf8)` files for unassigned `: @dc` sites.
pub fn scan_unassigned(
    files: &[(Arc<[u8]>, Arc<[u8]>)],
    only_structs: bool,
) -> Result<(bool, Arc<[RawUnassignedSite]>, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let f_vec: Vec<(CtbList<u8>, CtbList<u8>)> = files
                .iter()
                .map(|(p, s)| (CtbList::from_slice(p), CtbList::from_slice(s)))
                .collect();
            let arg = CtbList::from_vec(f_vec);
            let (ok, sites, err) = crate::std::formats::stager::host_bridge::r_bridgeScanUnassigned_l8590017950(
                ctx,
                &arg,
                only_structs,
            )?;
            let out_sites: Vec<RawUnassignedSite> = sites
                .as_slice()
                .iter()
                .map(|(fi, ln, k, nm)| {
                    (*fi, *ln, to_arc_bytes(k), to_arc_bytes(nm))
                })
                .collect();
            Ok((ok, Arc::from(out_sites), to_arc_bytes(&err)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, files, only_structs);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Compiles `(path_utf8, source_utf8)` files into 11-slot System-graph declaration artifacts.
pub fn compile_artifacts(
    files: &[(Arc<[u8]>, Arc<[u8]>)],
) -> Result<(bool, Arc<[Arc<[Arc<[u8]>]>]>, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let f_vec: Vec<(CtbList<u8>, CtbList<u8>)> = files
                .iter()
                .map(|(p, s)| (CtbList::from_slice(p), CtbList::from_slice(s)))
                .collect();
            let arg = CtbList::from_vec(f_vec);
            let (ok, arts, err) = crate::std::formats::stager::host_bridge::r_bridgeCompileArtifacts_l8590017951(
                ctx, &arg,
            )?;
            let out_arts: Vec<Arc<[Arc<[u8]>]>> = arts
                .as_slice()
                .iter()
                .map(|slots| {
                    let s_vec: Vec<Arc<[u8]>> =
                        slots.as_slice().iter().map(to_arc_bytes).collect();
                    Arc::from(s_vec)
                })
                .collect();
            Ok((ok, Arc::from(out_arts), to_arc_bytes(&err)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, files);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Returns `(parse_ok, any_mod_is_stager)` for `entry_dctf`.
pub fn caller_stream_uses_stager(
    entry_dctf: &[u8],
) -> Result<(bool, bool), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(entry_dctf);
            crate::std::formats::dcstring::bundler_entry::r_bridgeCallerStreamUsesStager_l8590028897(
                ctx, &arg,
            )
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, entry_dctf);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Bundles transitive StageL/StageR dependencies ahead of `entry_dctf`.
pub fn bundle_dc_module_deps(
    entry_dctf: &[u8],
    allow_stager: bool,
) -> Result<(bool, Arc<[u8]>, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(entry_dctf);
            let (ok, out, err) = crate::std::formats::dcstring::bundler_entry::r_bridgeBundleDcModuleDeps_l8590028898(
                ctx,
                &arg,
                allow_stager,
            )?;
            Ok((ok, to_arc_bytes(&out), to_arc_bytes(&err)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, entry_dctf, allow_stager);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Bundles StageL dependencies and prepends the Stage 0 `.WASM` operator KV map.
pub fn bundle_for_wasm_converter(
    entry_dctf: &[u8],
) -> Result<(bool, Arc<[u8]>, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(entry_dctf);
            let (ok, out, err) = crate::std::formats::dcstring::bundler_entry::r_bridgeBundleForWasmConverter_l8590028899(
                ctx, &arg,
            )?;
            Ok((ok, to_arc_bytes(&out), to_arc_bytes(&err)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, entry_dctf);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Checks whether `dctf_bytes` directly or transitively uses StageR-only constructs.
pub fn graph_tokens_use_stager(
    dctf_bytes: &[u8],
) -> Result<(bool, bool, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(dctf_bytes);
            let (ok, uses_sr, err) = crate::std::formats::dcstring::bundler_entry::r_bridgeGraphTokensUseStager_l8590028900(
                ctx, &arg,
            )?;
            Ok((ok, uses_sr, to_arc_bytes(&err)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, dctf_bytes);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Inspects standalone routine `routine_dctf` (`0=none, 1=SlBytes, 2=SrBytes, 3=SlDcs, 4=SrDcs`).
pub fn inspect_graph_routine(
    routine_dctf: &[u8],
) -> Result<(bool, u8, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(routine_dctf);
            let (ok, kind, err) = crate::std::formats::dcstring::bundler_entry::r_bridgeInspectGraphRoutine_l8590028901(
                ctx, &arg,
            )?;
            Ok((ok, kind, to_arc_bytes(&err)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, routine_dctf);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Builds the Token-Dc entry module (`mode`: `0=SlBytes, 1=SrBytes, 2=SrDcs`) for `routine_dctf`.
pub fn build_routine_entry_module(
    routine_dctf: &[u8],
    mode: u8,
) -> Result<(bool, Arc<[u8]>, Arc<[u8]>), WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(routine_dctf);
            let (ok, out, err) = crate::std::formats::dcstring::bundler_entry::r_bridgeBuildRoutineEntryModule_l8590028902(
                ctx, &arg, mode,
            )?;
            Ok((ok, to_arc_bytes(&out), to_arc_bytes(&err)))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, routine_dctf, mode);
            Err(WasmTrap::HostAbort)
        }
    })
}

/// Evaluates a `Dc 1939` (or `Dc 1938`-pinned `Dc 1939`) DcTF stream via in-graph `minimal_query.sr3`.
pub fn eval_minimal_system_graph_query_dctf(
    req_dctf: &[u8],
) -> Result<Arc<[u8]>, WasmTrap> {
    run_with_ctx(|ctx| {
        #[cfg(ctb_has_generated_substitutes)]
        {
            let arg = CtbList::from_slice(req_dctf);
            let out = crate::std::formats::dcdata::minimal_query::r_bridgeEvalMinimalSystemGraphQueryDctf_l8590042821(
                ctx, &arg,
            )?;
            Ok(to_arc_bytes(&out))
        }
        #[cfg(not(ctb_has_generated_substitutes))]
        {
            let _ = (ctx, req_dctf);
            Err(WasmTrap::HostAbort)
        }
    })
}
