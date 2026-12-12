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

//! Generated native Rust WebAssembly substitute chunk `85899_88792_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_9463222754b7_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i64_lt_s(l0, 0i64) != 0 {
            l1 = ops::i64_sub(0i64, l0);
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
            l2 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            let __t0 = 1i32;
            let __t1 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
        } else {
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 3usize, l0, host)?;
            let __t2 = s_i64_0;
            return dispatch.tail_step_p_i64_ret_i32(c_map, 1usize, __t2);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_9463222754b7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9463222754b7_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e8d866d5258f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_gt_u(l1, 4i64) != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l2)?;
            ops::i32_store(vm, 0, l4, 4u32, l3)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    'blk_2: {
        if ops::i64_gt_u(l1, 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, 0i64, host)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l6 = s_i64_0;
    'blk_3: {
        if ops::i64_gt_u(l1, 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, 1i64, host)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l7 = s_i64_0;
    'blk_4: {
        if ops::i64_gt_u(l1, 2i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, 2i64, host)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l8 = s_i64_0;
    'blk_5: {
        if ops::i64_gt_u(l1, 3i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, 3i64, host)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l9 = s_i64_0;
    l10 = 1i32;
    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l7, 32i32, host)?;
    s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l9, 32i32, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, ops::i64_or(l6, s_i64_1), ops::i64_or(l8, s_i64_2), host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l12 = s_i32_0;
    ops::i32_store8(vm, 0, l12, 0u32, l10)?;
    ops::i32_store(vm, 0, l12, 4u32, l11)?;
    l13 = l12;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_425cd097561c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l2 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l1)?;
            ops::i32_store(vm, 0, l4, 4u32, l2)?;
            ops::i32_store8(vm, 0, l4, 8u32, l3)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l8 = s_i32_0;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        } else {
            l11 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l12 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store8(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_c7a3f49cc1f7_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, 0i64, i64::MIN, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l8 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    l9 = s_i32_0;
                    l10 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store8(vm, 0, l11, 0u32, l8)?;
                    ops::i32_store(vm, 0, l11, 4u32, l9)?;
                    ops::i32_store8(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = l11;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
                    l12 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l13 = 0i32;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l14 = s_i32_0;
                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                            l15 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l16 = s_i32_0;
                            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                            ops::i32_store(vm, 0, l16, 4u32, l14)?;
                            ops::i32_store8(vm, 0, l16, 8u32, l15)?;
                            s_i32_0 = l16;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                            let __t0 = s_i32_0;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
                        }
                    }
                }
            }
        } else {
            let __t1 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t1);
        }
    }
    l17 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
    }

    #[inline(never)]
    pub fn f_c7a3f49cc1f7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c7a3f49cc1f7_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_21e3fee9494e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = 0i32;
            l3 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i64_store(vm, 0, l5, 8u32, l3)?;
            ops::i32_store8(vm, 0, l5, 16u32, l4)?;
            s_i32_0 = l5;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l6 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
    }

    #[inline(never)]
    pub fn f_21e3fee9494e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_21e3fee9494e_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_839a490a910a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = 0i32;
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l6 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
    }

    #[inline(never)]
    pub fn f_839a490a910a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_839a490a910a_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_75fc823a89d1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = 0i32;
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store8(vm, 0, l5, 1u32, l3)?;
            ops::i32_store8(vm, 0, l5, 2u32, l4)?;
            s_i32_0 = l5;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l6 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
    }

    #[inline(never)]
    pub fn f_75fc823a89d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_75fc823a89d1_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cd4bd7b4d705_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i64_0 = ops::i64_div_u(ops::i64_extend_i32_u(s_i32_0), 5i64)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, 2i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l2 = s_i32_0;
    l3 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 1i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                l8 = ops::i64_extend_i32_u(ops::i32_and(l7, 255i32));
                l9 = 0i64;
                s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
                l10 = ops::i64_extend_i32_u(s_i32_0);
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(ops::i64_lt_u(l9, l10)) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l2, l9, host)?;
                        s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), 6i32, host)?;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, l8, host)?;
                        l11 = s_i64_0;
                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_and(l11, 4294967295i64), host)?;
                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l2, l9, s_i32_2, host)?;
                        s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 7usize, l11, 32i32, host)?;
                        l8 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l9, 1i64, host)?;
                        l9 = s_i64_0;
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                'blk_6: {
                    if ops::i64_ne(l8, 0i64) != 0 {
                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l8, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l2, s_i32_1, host)?;
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l2, host)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 10usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_cd4bd7b4d705(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cd4bd7b4d705_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_98dff3b8d075(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, l3) != 0 {
            l4 = -1i32;
            return Ok(l4);
        } else {
        }
    }
    'blk_2: {
        if ops::i64_gt_u(l2, l3) != 0 {
            l5 = 1i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = l2;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l6, 0i64)) != 0 {
                break 'blk_3;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l6, host)?;
            l8 = s_i32_0;
            'blk_5: {
                if ops::i32_lt_u(l7, l8) != 0 {
                    l9 = -1i32;
                    return Ok(l9);
                } else {
                }
            }
            'blk_6: {
                if ops::i32_gt_u(l7, l8) != 0 {
                    l10 = 1i32;
                    return Ok(l10);
                } else {
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l11 = 0i32;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_6d4f85b73052(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_ne(l2, l3) != 0 {
            'blk_2: {
                if l2 != 0 {
                    s_i32_0 = -1i32;
                } else {
                    s_i32_0 = 1i32;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
            l4 = s_i32_0;
            'blk_3: {
                if l2 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
                } else {
                    s_i32_0 = l4;
                }
            }
        }
    }
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_b877ff870bd7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = ops::i32_lt_s(s_i32_0, 0i32);
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_c98619de64a4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = ops::i32_le_s(s_i32_0, 0i32);
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_194959f8417c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = ops::i32_gt_s(s_i32_0, 0i32);
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_932fef2939d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = ops::i32_ge_s(s_i32_0, 0i32);
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_c36970612d37(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
            l1 = ops::i32_eqz(s_i32_0);
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l2 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l3 = s_i32_0;
            ops::i32_store8(vm, 0, l3, 0u32, l1)?;
            ops::i32_store(vm, 0, l3, 4u32, l2)?;
            s_i32_0 = l3;
        }
    }
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_09800fe9ca29(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_gt_u(l2, l3) != 0 {
            s_i64_0 = l2;
        } else {
            s_i64_0 = l3;
        }
    }
    l4 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l5 = s_i32_0;
    l6 = 0i64;
    l7 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l4)) != 0 {
                break 'blk_2;
            }
            'blk_4: {
                if ops::i64_lt_u(l7, l2) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l7, host)?;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l8 = s_i64_0;
            'blk_5: {
                if ops::i64_lt_u(l7, l3) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, l7, host)?;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l9 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l8, l9, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, l6, host)?;
            l10 = s_i64_0;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_and(l10, 4294967295i64), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l10, 32i32, host)?;
            l6 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 1i64, host)?;
            l7 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_6: {
        if ops::i64_ne(l6, 0i64) != 0 {
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, s_i32_1, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_1bc4d6d542b5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
            l7 = ops::i64_extend_i32_u(s_i32_0);
            'blk_3: {
                if ops::i64_lt_u(l6, l3) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l6, host)?;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, l5, host)?;
            l8 = s_i64_0;
            'blk_4: {
                if ops::i64_ge_u(l7, l8) != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l7, l8, host)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, s_i32_1, host)?;
                    l5 = 0i64;
                } else {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 4294967296i64, host)?;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_1, l8, host)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, s_i32_1, host)?;
                    l5 = 1i64;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 8usize, __t0);
    }

    #[inline(never)]
    pub fn f_1bc4d6d542b5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1bc4d6d542b5_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e807d4f07d67_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l2, 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i64_eq(l3, 0i64);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, 0i32, s_i64_1, host)?;
    l6 = s_i32_0;
    l7 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l7, host)?;
            l8 = ops::i64_extend_i32_u(s_i32_0);
            l9 = 0i64;
            l10 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l10, l3)) != 0 {
                        break 'blk_5;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l7, l10, host)?;
                    l11 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, l11, host)?;
                    l12 = ops::i64_extend_i32_u(s_i32_0);
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l10, host)?;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l8, ops::i64_extend_i32_u(s_i32_2), host)?;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_1, l9, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l12, s_i64_1, host)?;
                    l13 = s_i64_0;
                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_and(l13, 4294967295i64), host)?;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l6, l11, s_i32_2, host)?;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 9usize, l13, 32i32, host)?;
                    l9 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l10, 1i64, host)?;
                    l10 = s_i64_0;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l7, l3, host)?;
            l14 = s_i64_0;
            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, l14, host)?;
            s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_2), l9, host)?;
            s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host)?;
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l6, l14, s_i32_2, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l7, 1i64, host)?;
            l7 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l6, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 11usize, __t0);
    }

    #[inline(never)]
    pub fn f_e807d4f07d67(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_e807d4f07d67_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8074c95e219b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l5 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l2, l3) != 0 {
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            let __t0 = l2;
            let __t1 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            l6 = s_i32_0;
            'blk_2: {
                if ops::i32_eq(l6, 0i32) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                } else {
                    'blk_3: {
                        if ops::i32_gt_s(l6, 0i32) != 0 {
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l5, host)?;
                            let __t2 = l2;
                            let __t3 = s_i32_1;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t2, __t3);
                        } else {
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l4, host)?;
                            let __t4 = l3;
                            let __t5 = s_i32_1;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t4, __t5);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        }
    }
    l7 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
    }

    #[inline(never)]
    pub fn f_8074c95e219b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8074c95e219b_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e2cb674e6388_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_e2cb674e6388(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_e2cb674e6388_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_02663eb4ba1f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_1, s_i32_2, host)?;
    let __t0 = s_i32_0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_02663eb4ba1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_02663eb4ba1f_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3d62550f8c7b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, 0i32) != 0 {
            l3 = 1i32;
            return Ok(l3);
        } else {
        }
    }
    l4 = l2;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l4, 0i64)) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, l4, host)?;
            l6 = s_i32_0;
            'blk_4: {
                if ops::i32_gt_u(l5, l6) != 0 {
                    l7 = 1i32;
                    return Ok(l7);
                } else {
                }
            }
            'blk_5: {
                if ops::i32_lt_u(l5, l6) != 0 {
                    l8 = 0i32;
                    return Ok(l8);
                } else {
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l9 = 1i32;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_7b2673a6e437(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_lt_s(l2, 0i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            l4 = l3;
            l5 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l2, 0i32) != 0 {
            l8 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 16u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l15 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l16 = ops::i64_extend_i32_u(s_i32_0);
    'blk_3: {
        if ops::i64_eq(l16, 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, 0i64, host)?;
            l17 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, l15, host)?;
            l18 = s_i32_0;
            l19 = 0i64;
            l20 = l15;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l20, 0i64)) != 0 {
                        break 'blk_4;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l20, 1i64, host)?;
                    l20 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l19, 32i32, host)?;
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l20, host)?;
                    l21 = ops::i64_or(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                    s_i64_2 = ops::i64_div_u(l21, l17)?;
                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host)?;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l18, l20, s_i32_2, host)?;
                    s_i64_0 = ops::i64_rem_u(l21, l17)?;
                    l19 = s_i64_0;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            'blk_6: {
                if ops::i64_eq(l19, 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    s_i32_0 = l22;
                } else {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l19, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l24, 16u32, l23)?;
                    s_i32_0 = l24;
                }
            }
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l18, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l26 = s_i32_0;
            l27 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l26)?;
            ops::i32_store(vm, 0, l28, 4u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, l15, host)?;
    l30 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l16, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, s_i64_1, host)?;
    l31 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l15, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l32 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, 32i32, ops::i32_clz(l32), host)?;
    l33 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l15, 1i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, s_i64_0, 32i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, l33, host)?;
    l34 = s_i64_0;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l34, 0i64)) != 0 {
                break 'blk_7;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l34, 1i64, host)?;
            l34 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 14usize, l34, 5i32, host)?;
            l35 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_and(l34, 31i64), host)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l35, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l36, host)?;
            l37 = ops::i32_and(s_i32_0, 1i32);
            l38 = l37;
            l39 = 0i64;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_le_u(l39, l16)) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l31, l39, host)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l40, 31i32, host)?;
                    l41 = s_i32_0;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, ops::i32_and(l40, 2147483647i32), 1i32, host)?;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l31, l39, ops::i32_or(s_i32_2, l38), host)?;
                    l38 = l41;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l39, 1i64, host)?;
                    l39 = s_i64_0;
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l31, l1, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l42 = 0i64;
                    l43 = 0i64;
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l43, l16)) != 0 {
                                break 'blk_12;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l31, l43, host)?;
                            l44 = ops::i64_extend_i32_u(s_i32_0);
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, l43, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, ops::i64_extend_i32_u(s_i32_0), l42, host)?;
                            l45 = s_i64_0;
                            'blk_14: {
                                if ops::i64_ge_u(l44, l45) != 0 {
                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l44, l45, host)?;
                                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host)?;
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l31, l43, s_i32_2, host)?;
                                    l42 = 0i64;
                                } else {
                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l44, 4294967296i64, host)?;
                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_2, l45, host)?;
                                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host)?;
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l31, l43, s_i32_2, host)?;
                                    l42 = 1i64;
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l43, 1i64, host)?;
                            l43 = s_i64_0;
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l31, l16, host)?;
                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_2), l42, host)?;
                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host)?;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l31, l16, s_i32_2, host)?;
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l30, l35, host)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, 1i32, l36, host)?;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l30, l35, ops::i32_or(s_i32_2, s_i32_3), host)?;
                } else {
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l30, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    l46 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l31, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, l46)?;
    ops::i32_store(vm, 0, l48, 4u32, l47)?;
    l49 = l48;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_177e46f9a897(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    l7 = s_i32_0;
    l8 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    s_i32_1 = ops::i32_load(vm, 0, l7, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    l9 = s_i32_0;
    l10 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l11 = s_i32_0;
    ops::i32_store8(vm, 0, l11, 0u32, l8)?;
    ops::i32_store(vm, 0, l11, 4u32, l9)?;
    ops::i32_store8(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_9aaed9dd0ad1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    l7 = s_i32_0;
    l8 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    l9 = s_i32_0;
    l10 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l11 = s_i32_0;
    ops::i32_store8(vm, 0, l11, 0u32, l8)?;
    ops::i32_store(vm, 0, l11, 4u32, l9)?;
    ops::i32_store8(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_8f8506d6df3c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l2;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, s_i32_1, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 1i32;
            l10 = l4;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_0b8a7b76bb50_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            if ops::i32_eqz(ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
            l4 = s_i32_0;
            l2 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l3 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    let __t0 = 0i32;
    let __t1 = l2;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_0b8a7b76bb50(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0b8a7b76bb50_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4d14c603695c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = ops::i32_eqz(s_i32_0);
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_80218036d01f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_80218036d01f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_80218036d01f_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d065510bc248_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    let __t0 = 0i64;
    let __t1 = 0i64;
    return dispatch.tail_step_p_i64_i64_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d065510bc248(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d065510bc248_step(vm, dispatch, g_map, c_map, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ccb73782b634_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    let __t0 = l0;
    let __t1 = 0i64;
    return dispatch.tail_step_p_i64_i64_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_ccb73782b634(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ccb73782b634_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bc264705c688_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l3 = s_i32_3;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_4;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_6;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_8;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_9;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_10;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = s_i32_2;
    let __t3 = l3;
    let __t4 = l4;
    let __t5 = s_i32_5;
    let __t6 = l5;
    let __t7 = l2;
    let __t8 = l6;
    let __t9 = l7;
    let __t10 = l8;
    return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6, __t7, __t8, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_bc264705c688(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_bc264705c688_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_67ca762420fc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_2;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    let __t0 = 24i32;
    let __t1 = 0i32;
    let __t2 = l0;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_67ca762420fc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_67ca762420fc_step(vm, dispatch, g_map, c_map, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b0762cdcd3df(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_e543f68ef40c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = l0;
    'blk_1: {
        if l1 != 0 {
            s_i32_1 = 517i32;
        } else {
            s_i32_1 = 518i32;
        }
    }
    let __t0 = s_i32_0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_e543f68ef40c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_e543f68ef40c_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9cfc53e27b92(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_1, s_i32_2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_dc76c533e5c1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            let __t0 = l0;
            let __t1 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
        } else {
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            let __t2 = l0;
            let __t3 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_void(c_map, 2usize, __t2, __t3);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_dc76c533e5c1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_dc76c533e5c1_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f9883dba1401(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_e707f6501dd7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_865afc4e958b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i64_eq(l0, 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l1 = s_i32_0;
            ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
            ops::i32_store(vm, 0, l1, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l1, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l1, 16u32, 48i32)?;
            l2 = l1;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 20i64, host)?;
    l3 = s_i32_0;
    l4 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l4, 0i64)) != 0 {
                break 'blk_2;
            }
            s_i64_2 = ops::i64_rem_u(l4, 10i64)?;
            s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_2, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, 48i32, s_i32_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
            s_i64_0 = ops::i64_div_u(l4, 10i64)?;
            l4 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l6, 0i64)) != 0 {
                break 'blk_4;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l3, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, s_i32_1, host)?;
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_e2695469eab4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, 0i64, host)?;
    l1 = s_i64_0;
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l1, 1i64, host)?;
    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, l0, 0i64, s_i64_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 22i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l2, 16u32, 95i32)?;
    ops::i32_store8(vm, 0, l2, 17u32, 95i32)?;
    ops::i32_store8(vm, 0, l2, 18u32, 115i32)?;
    ops::i32_store8(vm, 0, l2, 19u32, 114i32)?;
    ops::i32_store8(vm, 0, l2, 20u32, 95i32)?;
    ops::i32_store8(vm, 0, l2, 21u32, 103i32)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l2, s_i32_1, host)?;
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_6f4087bcf2a4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l1 = s_i32_0;
    l2 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i64_gt_u(l2, 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 47i32, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
            l3 = s_i32_0;
            l4 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 4i32)), 0u32)?;
                    l8 = s_i32_0;
                    'blk_6: {
                        s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
                        l9 = s_i64_0;
                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_and(l9, 255i64), host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
                        'blk_7: {
                            if ops::i64_gt_u(l9, 255i64) != 0 {
                                s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l9, 8i32, host)?;
                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_and(s_i64_1, 255i64), host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
                                s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l9, 16i32, host)?;
                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_and(s_i64_1, 255i64), host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
                            } else {
                            }
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l2, 1i64, host)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_c2f490ba8f53_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 511i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 229i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 310i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 516i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 228i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 513i32, host)?;
    l2 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i64_gt_u(l2, 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 513i32, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 511i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 228i32, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 264i32, host)?;
            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l2, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_1, s_i32_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 512i32, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l2, 1i64, host)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 311i32, host)?;
    let __t0 = l0;
    let __t1 = 512i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_c2f490ba8f53(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_c2f490ba8f53_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6a416ba3c780(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, l2);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
        }
    }
    l4 = s_i64_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_591757d01125(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l3, 517i32) != 0 {
            l4 = 1i32;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
            l5 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            'blk_3: {
                if ops::i32_eq(l3, 518i32) != 0 {
                    l7 = 0i32;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
                    l8 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store8(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    s_i32_0 = l9;
                } else {
                    return Err(WasmTrap::Unreachable);
                }
            }
        }
    }
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_5403bf57dcc5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 316i32) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            l6 = l5;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l2, 1i64, host)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l2, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            l11 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l11)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            l14 = l13;
            s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
            l15 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_d32e82123751(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l3, 8u32)?;
            l5 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_8fb4d43ce770(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 270i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l2, host)?;
            l3 = s_i32_0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            s_i64_0 = ops::i64_load(vm, 0, l3, 8u32)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l2, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                    l12 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l12)?;
                    ops::i32_store(vm, 0, l16, 4u32, l13)?;
                    ops::i32_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
                    l18 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i32_0 = l19;
                }
            }
        }
    }
    l20 = s_i32_0;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_5606f59d90e1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_2: {
                if ops::i32_ne(s_i32_0, 199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 8u32)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            s_i32_0 = ops::i64_ne(s_i64_0, 0i64);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            l5 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l3, 16u32)?;
            l6 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        }
    }
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_83524e516c8f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l1, 511i32, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 229i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, s_i64_1, 310i32, host)?;
    l2 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l2, host)?;
    l2 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_3: {
        if ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 516i32) != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 228i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 2i64, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 513i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
                    l2 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 4i64, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l4)) != 0 {
                break 'blk_8;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_10: {
                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l5 = s_i32_0;
            'blk_11: {
                if ops::i32_eq(l5, 311i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
                    l2 = s_i64_0;
                    l4 = 1i32;
                } else {
                    'blk_12: {
                        if ops::i32_eq(l5, 513i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
                            l2 = s_i64_0;
                        } else {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l2, 511i32, host)?;
                            l2 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_13: {
                                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 228i32);
                                }
                            }
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                            l6 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                    'blk_16: {
                                        if ops::i32_ne(s_i32_0, 264i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
                                        }
                                    }
                                }
                            }
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l6, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                            s_i64_1 = ops::i64_load(vm, 0, l6, 16u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, s_i64_1, 512i32, host)?;
                            l2 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l2, 512i32, host)?;
    l2 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_18: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l3, host)?;
            l7 = s_i32_0;
            l8 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_39282a7f20e8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
    l6 = s_i32_0;
    'blk_3: {
        if ops::i32_eq(l6, 262i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_4: {
                if ops::i32_eq(l6, 264i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l6, 640i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l6, 2576i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_7: {
                                        if ops::i32_eq(l6, 2577i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_8: {
                                                if ops::i32_ge_u(l6, 2672i32) != 0 {
                                                    s_i32_0 = ops::i32_le_u(l6, 2679i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_78390cdd8efa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 262i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
            l3 = s_i64_0;
            l4 = 1i64;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l4, 0i64)) != 0 {
                        break 'blk_3;
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_5: {
                        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l5 = s_i32_0;
                    'blk_6: {
                        if ops::i32_eq(l5, 255i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 2i64, host)?;
                            l3 = s_i64_0;
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l5, 262i32) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
                                } else {
                                    'blk_8: {
                                        if ops::i32_eq(l5, 263i32) != 0 {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                                            l4 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                            l3 = s_i64_0;
                        }
                    }
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l6 = l3;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l2, host)?;
    l7 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
    l8 = s_i64_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_050c71bf3dac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l5, 1425i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 0i32, host)?;
                    l6 = s_i32_0;
                    l7 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store(vm, 0, l8, 0u32, l6)?;
                    ops::i64_store(vm, 0, l8, 8u32, l7)?;
                    l9 = l8;
                    return Ok(l9);
                } else {
                }
            }
            'blk_4: {
                if ops::i32_eq(l5, 1426i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 1i32, host)?;
                    l10 = s_i32_0;
                    l11 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = l12;
                    return Ok(l13);
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l5, 1424i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 2i32, host)?;
                    l14 = s_i32_0;
                    l15 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    return Ok(l17);
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l5, 203i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 3i32, host)?;
                    l18 = s_i32_0;
                    l19 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
                    return Ok(l21);
                } else {
                }
            }
            'blk_7: {
                if ops::i32_eq(l5, 208i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 4i32, host)?;
                    l22 = s_i32_0;
                    l23 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    return Ok(l25);
                } else {
                }
            }
            'blk_8: {
                if ops::i32_eq(l5, 207i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 5i32, host)?;
                    l26 = s_i32_0;
                    l27 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    return Ok(l29);
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l5, 210i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 6i32, host)?;
                    l30 = s_i32_0;
                    l31 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    l33 = l32;
                    return Ok(l33);
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l5, 209i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 7i32, host)?;
                    l34 = s_i32_0;
                    l35 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    return Ok(l37);
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l5, 212i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                    l38 = s_i32_0;
                    l39 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    l41 = l40;
                    return Ok(l41);
                } else {
                }
            }
            'blk_12: {
                if ops::i32_eq(l5, 211i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 9i32, host)?;
                    l42 = s_i32_0;
                    l43 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    return Ok(l45);
                } else {
                }
            }
            'blk_13: {
                if ops::i32_eq(l5, 199i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 10i32, host)?;
                    l46 = s_i32_0;
                    l47 = l4;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l46)?;
                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    return Ok(l49);
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l5, 345i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 11i32, host)?;
                    vm.deduct_1(host)?;
                    l50 = s_i32_0;
                    l51 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    return Ok(l53);
                } else {
                }
            }
            vm.deduct_1(host)?;
            'blk_15: {
                if ops::i32_eq(l5, 484i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 14i32, host)?;
                    l54 = s_i32_0;
                    l55 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    return Ok(l57);
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l3, host)?;
    l58 = s_i32_0;
    'blk_16: {
        if ops::i32_eq(l58, 262i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_050c71bf3dac(vm, dispatch, g_map, c_map, l0, l4, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l59 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l59, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 9usize, l0, s_i64_1, 263i32, host)?;
            l60 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
            l61 = s_i32_0;
            l62 = l60;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l61)?;
            ops::i64_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            return Ok(l64);
        } else {
        }
    }
    'blk_17: {
        if ops::i32_eq(l58, 640i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
            l65 = s_i32_0;
            l66 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, l65)?;
            ops::i64_store(vm, 0, l67, 8u32, l66)?;
            l68 = l67;
            return Ok(l68);
        } else {
        }
    }
    'blk_18: {
        if ops::i32_eq(l58, 264i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 13i32, host)?;
            l69 = s_i32_0;
            l70 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, l69)?;
            ops::i64_store(vm, 0, l71, 8u32, l70)?;
            l72 = l71;
            return Ok(l72);
        } else {
        }
    }
    'blk_19: {
        if ops::i32_eq(l58, 2676i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 15i32, host)?;
            l73 = s_i32_0;
            l74 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, l73)?;
            ops::i64_store(vm, 0, l75, 8u32, l74)?;
            l76 = l75;
            return Ok(l76);
        } else {
        }
    }
    'blk_20: {
        if ops::i32_eq(l58, 2576i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_21: {
                if ops::i32_eq(l58, 2577i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_22: {
                        if ops::i32_eq(l58, 2674i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l58, 2675i32);
                        }
                    }
                }
            }
        }
    }
    'blk_23: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_050c71bf3dac(vm, dispatch, g_map, c_map, l0, l4, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l77 = s_i32_0;
            'blk_24: {
                if ops::i32_eq(l58, 2576i32) != 0 {
                    s_i32_0 = 16i32;
                } else {
                    'blk_25: {
                        if ops::i32_eq(l58, 2577i32) != 0 {
                            s_i32_0 = 17i32;
                        } else {
                            'blk_26: {
                                if ops::i32_eq(l58, 2674i32) != 0 {
                                    s_i32_0 = 19i32;
                                } else {
                                    s_i32_0 = 20i32;
                                }
                            }
                        }
                    }
                }
            }
            l78 = s_i32_0;
            l79 = l78;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            l80 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
            l81 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 20i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l82, 16u32, l81)?;
            l83 = l82;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
            l84 = s_i32_0;
            ops::i32_store8(vm, 0, l84, 0u32, l79)?;
            ops::i32_store(vm, 0, l84, 4u32, l80)?;
            ops::i32_store(vm, 0, l84, 8u32, l83)?;
            l85 = l84;
            s_i64_0 = ops::i64_load(vm, 0, l77, 8u32)?;
            l86 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, l85)?;
            ops::i64_store(vm, 0, l87, 8u32, l86)?;
            l88 = l87;
            return Ok(l88);
        } else {
        }
    }
    'blk_27: {
        if ops::i32_eq(l58, 2672i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 9usize, l0, l4, 310i32, host)?;
            l89 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l89, host)?;
            l89 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_28: {
                if ops::i64_lt_u(l89, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l89, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 6i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_29: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l89, host)?;
                    l90 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l90, 8u32)?;
                    l89 = s_i64_0;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l0, l89, host)?;
            l89 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 13usize, 4i64, host)?;
            vm.deduct_1(host)?;
            l91 = s_i32_0;
            l92 = 1i32;
            l93 = 0i32;
            'blk_30: {
                'blk_31: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l93)) != 0 {
                        break 'blk_30;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l89, host)?;
                    l89 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_32: {
                        if ops::i64_ge_u(l89, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l89, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    l94 = s_i32_0;
                    'blk_33: {
                        if ops::i32_eq(l94, 311i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l89, 1i64, host)?;
                            l89 = s_i64_0;
                            l93 = 1i32;
                        } else {
                            'blk_34: {
                                if ops::i32_eq(l94, 312i32) != 0 {
                                    'blk_35: {
                                        if l92 != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                            l92 = 1i32;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l89, 1i64, host)?;
                                            l89 = s_i64_0;
                                        }
                                    }
                                } else {
                                    'blk_36: {
                                        if ops::i32_eqz(l92) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                            vm.enter_call()?;
                                            let __call_res = Self::f_050c71bf3dac(vm, dispatch, g_map, c_map, l0, l89, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l95 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l95, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l91, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l95, 8u32)?;
                                            l89 = s_i64_0;
                                            l92 = 0i32;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    continue 'blk_31;
                    break 'blk_31;
                }
            }
            l96 = 18i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            l97 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l91, host)?;
            l98 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
            l99 = s_i32_0;
            ops::i32_store8(vm, 0, l99, 0u32, l96)?;
            ops::i32_store(vm, 0, l99, 4u32, l97)?;
            ops::i32_store(vm, 0, l99, 8u32, l98)?;
            l100 = l99;
            l101 = l89;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, l100)?;
            ops::i64_store(vm, 0, l102, 8u32, l101)?;
            l103 = l102;
            return Ok(l103);
        } else {
        }
    }
    'blk_37: {
        if ops::i32_eq(l58, 2673i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l58, 2679i32);
        }
    }
    'blk_38: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l0, l4, host)?;
            l104 = s_i32_0;
            'blk_39: {
                if ops::i32_eq(l58, 2673i32) != 0 {
                    s_i32_0 = 21i32;
                } else {
                    s_i32_0 = 22i32;
                }
            }
            l105 = s_i32_0;
            l106 = l105;
            s_i32_0 = ops::i32_load(vm, 0, l104, 0u32)?;
            l107 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l108 = s_i32_0;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            l109 = l108;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
            l110 = s_i32_0;
            ops::i32_store8(vm, 0, l110, 0u32, l106)?;
            ops::i32_store(vm, 0, l110, 4u32, l107)?;
            ops::i32_store(vm, 0, l110, 8u32, l109)?;
            l111 = l110;
            s_i64_0 = ops::i64_load(vm, 0, l104, 8u32)?;
            l112 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, l111)?;
            ops::i64_store(vm, 0, l113, 8u32, l112)?;
            l114 = l113;
            return Ok(l114);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_bba75311b2b1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l1 = s_i32_1;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l1, 16u32, 8606216600190023279i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l3, 16u32, 7957695010998479204i64)?;
    ops::i32_store8(vm, 0, l3, 24u32, 66i32)?;
    ops::i32_store8(vm, 0, l3, 25u32, 121i32)?;
    ops::i32_store8(vm, 0, l3, 26u32, 90i32)?;
    ops::i32_store8(vm, 0, l3, 27u32, 101i32)?;
    ops::i32_store8(vm, 0, l3, 28u32, 114i32)?;
    ops::i32_store8(vm, 0, l3, 29u32, 111i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            return Ok(l4);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 11i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 11i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l5, 16u32, 8462055232039581039i64)?;
    ops::i32_store8(vm, 0, l5, 24u32, 110i32)?;
    ops::i32_store8(vm, 0, l5, 25u32, 100i32)?;
    ops::i32_store8(vm, 0, l5, 26u32, 115i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l6 = 2i32;
            return Ok(l6);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 12i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 12i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l7, 16u32, 8449437233025348198i64)?;
    ops::i32_store8(vm, 0, l7, 24u32, 102i32)?;
    ops::i32_store8(vm, 0, l7, 25u32, 102i32)?;
    ops::i32_store8(vm, 0, l7, 26u32, 101i32)?;
    ops::i32_store8(vm, 0, l7, 27u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l8 = 3i32;
            return Ok(l8);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 31i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 15i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 15i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l9, 16u32, 5000237400500629097i64)?;
    ops::i32_store8(vm, 0, l9, 24u32, 110i32)?;
    ops::i32_store8(vm, 0, l9, 25u32, 99i32)?;
    ops::i32_store8(vm, 0, l9, 26u32, 111i32)?;
    ops::i32_store8(vm, 0, l9, 27u32, 100i32)?;
    ops::i32_store8(vm, 0, l9, 28u32, 105i32)?;
    ops::i32_store8(vm, 0, l9, 29u32, 110i32)?;
    ops::i32_store8(vm, 0, l9, 30u32, 103i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l10 = 4i32;
            return Ok(l10);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l11 = s_i32_1;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 20i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 20i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l11, 16u32, 8453100805366314350i64)?;
    ops::i64_store(vm, 0, l11, 24u32, 5936663936071463796i64)?;
    ops::i32_store8(vm, 0, l11, 32u32, 97i32)?;
    ops::i32_store8(vm, 0, l11, 33u32, 110i32)?;
    ops::i32_store8(vm, 0, l11, 34u32, 103i32)?;
    ops::i32_store8(vm, 0, l11, 35u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l12 = 5i32;
            return Ok(l12);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l13 = s_i32_1;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 12i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l13, 8u32, 12i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l13, 16u32, 7593427848265884016i64)?;
    ops::i32_store8(vm, 0, l13, 24u32, 108i32)?;
    ops::i32_store8(vm, 0, l13, 25u32, 117i32)?;
    ops::i32_store8(vm, 0, l13, 26u32, 114i32)?;
    ops::i32_store8(vm, 0, l13, 27u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l13, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l14 = 6i32;
            return Ok(l14);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
    l15 = s_i32_1;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l15, 16u32, 8386658464824651381i64)?;
    ops::i32_store8(vm, 0, l15, 24u32, 101i32)?;
    ops::i32_store8(vm, 0, l15, 25u32, 100i32)?;
    ops::i32_store8(vm, 0, l15, 26u32, 78i32)?;
    ops::i32_store8(vm, 0, l15, 27u32, 111i32)?;
    ops::i32_store8(vm, 0, l15, 28u32, 110i32)?;
    ops::i32_store8(vm, 0, l15, 29u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l15, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l16 = 7i32;
            return Ok(l16);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 41i32, host)?;
    l17 = s_i32_1;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 25i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 25i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l17, 16u32, 8453100805366314350i64)?;
    ops::i64_store(vm, 0, l17, 24u32, 8027758030729343860i64)?;
    ops::i64_store(vm, 0, l17, 32u32, 7453001439825392754i64)?;
    ops::i32_store8(vm, 0, l17, 40u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l17, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l18 = 8i32;
            return Ok(l18);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l19 = s_i32_1;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 24i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 24i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l19, 16u32, 8453100805366314350i64)?;
    ops::i64_store(vm, 0, l19, 24u32, 8245886844028941172i64)?;
    ops::i64_store(vm, 0, l19, 32u32, 7306930284706161005i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l19, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l20 = 9i32;
            return Ok(l20);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 41i32, host)?;
    l21 = s_i32_1;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 25i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 25i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l21, 16u32, 8453100805366314350i64)?;
    ops::i64_store(vm, 0, l21, 24u32, 7597103515385295732i64)?;
    ops::i64_store(vm, 0, l21, 32u32, 7453001439861043043i64)?;
    ops::i32_store8(vm, 0, l21, 40u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l21, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l22 = 10i32;
            return Ok(l22);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_860b3ebc007e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l0, 2524i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_ge_u(l0, 2529i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 2532i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l0, 2543i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_5: {
                                if ops::i32_eq(l0, 2559i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_6: {
                                        if ops::i32_ge_u(l0, 2566i32) != 0 {
                                            s_i32_0 = ops::i32_le_u(l0, 2569i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_8: {
                                                if ops::i32_eq(l0, 2572i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_9: {
                                                        if ops::i32_eq(l0, 2585i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_10: {
                                                                if ops::i32_ge_u(l0, 2610i32) != 0 {
                                                                    s_i32_0 = ops::i32_le_u(l0, 2613i32);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_11: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_0 = ops::i32_eq(l0, 2616i32);
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_752942e57b0b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_ge_u(l0, 2518i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2523i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_3: {
                if ops::i32_ge_u(l0, 2527i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 2528i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_5: {
                        if ops::i32_ge_u(l0, 2533i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l0, 2540i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l0, 2546i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_8: {
                                        if ops::i32_ge_u(l0, 2553i32) != 0 {
                                            s_i32_0 = ops::i32_le_u(l0, 2558i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_9: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_10: {
                                                if ops::i32_ge_u(l0, 2560i32) != 0 {
                                                    s_i32_0 = ops::i32_le_u(l0, 2561i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_12: {
                                                        if ops::i32_eq(l0, 2563i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_13: {
                                                                if ops::i32_ge_u(l0, 2570i32) != 0 {
                                                                    s_i32_0 = ops::i32_le_u(l0, 2571i32);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_14: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_15: {
                                                                        if ops::i32_ge_u(l0, 2581i32) != 0 {
                                                                            s_i32_0 = ops::i32_le_u(l0, 2583i32);
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_16: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            'blk_17: {
                                                                                if ops::i32_eq(l0, 2609i32) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    'blk_18: {
                                                                                        if ops::i32_ge_u(l0, 2614i32) != 0 {
                                                                                            s_i32_0 = ops::i32_le_u(l0, 2615i32);
                                                                                        } else {
                                                                                            s_i32_0 = 0i32;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_73a9d0626920(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l0, 2564i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l0, 2565i32);
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_3af064485a6d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i64 = 0i64;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i64 = 0i64;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i64 = 0i64;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i64 = 0i64;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i64 = 0i64;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i64 = 0i64;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i64 = 0i64;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i64 = 0i64;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i64 = 0i64;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i64 = 0i64;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i64 = 0i64;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i64 = 0i64;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i64 = 0i64;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i64 = 0i64;
    let mut l303: i32 = 0i32;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i64 = 0i64;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i64 = 0i64;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i64 = 0i64;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i64 = 0i64;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i64 = 0i64;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i64 = 0i64;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i64 = 0i64;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut l379: i32 = 0i32;
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i32 = 0i32;
    let mut l384: i32 = 0i32;
    let mut l385: i32 = 0i32;
    let mut l386: i32 = 0i32;
    let mut l387: i32 = 0i32;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i32 = 0i32;
    let mut l391: i64 = 0i64;
    let mut l392: i32 = 0i32;
    let mut l393: i32 = 0i32;
    let mut l394: i32 = 0i32;
    let mut l395: i32 = 0i32;
    let mut l396: i64 = 0i64;
    let mut l397: i32 = 0i32;
    let mut l398: i32 = 0i32;
    let mut l399: i32 = 0i32;
    let mut l400: i32 = 0i32;
    let mut l401: i32 = 0i32;
    let mut l402: i32 = 0i32;
    let mut l403: i32 = 0i32;
    let mut l404: i32 = 0i32;
    let mut l405: i32 = 0i32;
    let mut l406: i32 = 0i32;
    let mut l407: i32 = 0i32;
    let mut l408: i64 = 0i64;
    let mut l409: i32 = 0i32;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i64 = 0i64;
    let mut l422: i32 = 0i32;
    let mut l423: i32 = 0i32;
    let mut l424: i64 = 0i64;
    let mut l425: i32 = 0i32;
    let mut l426: i32 = 0i32;
    let mut l427: i32 = 0i32;
    let mut l428: i32 = 0i32;
    let mut l429: i32 = 0i32;
    let mut l430: i32 = 0i32;
    let mut l431: i32 = 0i32;
    let mut l432: i32 = 0i32;
    let mut l433: i32 = 0i32;
    let mut l434: i32 = 0i32;
    let mut l435: i32 = 0i32;
    let mut l436: i32 = 0i32;
    let mut l437: i32 = 0i32;
    let mut l438: i32 = 0i32;
    let mut l439: i32 = 0i32;
    let mut l440: i32 = 0i32;
    let mut l441: i32 = 0i32;
    let mut l442: i32 = 0i32;
    let mut l443: i32 = 0i32;
    let mut l444: i64 = 0i64;
    let mut l445: i32 = 0i32;
    let mut l446: i32 = 0i32;
    let mut l447: i32 = 0i32;
    let mut l448: i32 = 0i32;
    let mut l449: i32 = 0i32;
    let mut l450: i32 = 0i32;
    let mut l451: i32 = 0i32;
    let mut l452: i64 = 0i64;
    let mut l453: i32 = 0i32;
    let mut l454: i32 = 0i32;
    let mut l455: i32 = 0i32;
    let mut l456: i64 = 0i64;
    let mut l457: i32 = 0i32;
    let mut l458: i32 = 0i32;
    let mut l459: i32 = 0i32;
    let mut l460: i32 = 0i32;
    let mut l461: i32 = 0i32;
    let mut l462: i32 = 0i32;
    let mut l463: i32 = 0i32;
    let mut l464: i32 = 0i32;
    let mut l465: i32 = 0i32;
    let mut l466: i32 = 0i32;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i32 = 0i32;
    let mut l471: i32 = 0i32;
    let mut l472: i32 = 0i32;
    let mut l473: i32 = 0i32;
    let mut l474: i32 = 0i32;
    let mut l475: i32 = 0i32;
    let mut l476: i32 = 0i32;
    let mut l477: i32 = 0i32;
    let mut l478: i32 = 0i32;
    let mut l479: i32 = 0i32;
    let mut l480: i32 = 0i32;
    let mut l481: i32 = 0i32;
    let mut l482: i32 = 0i32;
    let mut l483: i32 = 0i32;
    let mut l484: i32 = 0i32;
    let mut l485: i32 = 0i32;
    let mut l486: i32 = 0i32;
    let mut l487: i64 = 0i64;
    let mut l488: i32 = 0i32;
    let mut l489: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l3, host)?;
    l4 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
    l5 = s_i64_0;
    'blk_2: {
        if ops::i32_eq(l4, 517i32) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 0i32, 1i32, l6, host)?;
            l7 = s_i32_0;
            l8 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    'blk_3: {
        if ops::i32_eq(l4, 518i32) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l11 = s_i32_2;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 0i32, 0i32, l11, host)?;
            l12 = s_i32_0;
            l13 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    'blk_4: {
        if ops::i32_eq(l4, 6i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l2, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 8u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 65536i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l18 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l16, 12u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l19 = s_i32_4;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l20 = s_i32_6;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l21 = s_i32_7;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l22 = s_i32_8;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l23 = s_i32_9;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l24 = s_i32_10;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 1i32, ops::i32_or(l17, l18), s_i32_2, s_i32_3, l19, s_i32_5, l20, l21, l22, l23, l24, host)?;
            l25 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l16, 16u32)?;
            l26 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            vm.deduct_1(host)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    'blk_7: {
        if ops::i32_eq(l4, 203i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l2, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l29, 4u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l30 = s_i32_4;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l31 = s_i32_6;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l32 = s_i32_7;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l33 = s_i32_8;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l34 = s_i32_9;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l35 = s_i32_10;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 2i32, 0i32, s_i32_2, s_i32_3, l30, s_i32_5, l31, l32, l33, l34, l35, host)?;
            l36 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
            l37 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_9: {
        if ops::i32_eq(l4, 260i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l2, host)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
            l42 = s_i32_0;
            'blk_11: {
                if ops::i32_eq(l41, 264i32) != 0 {
                    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l43 = s_i32_3;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l44 = s_i32_6;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l45 = s_i32_7;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l46 = s_i32_8;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l47 = s_i32_9;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l48 = s_i32_10;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 3i32, 0i32, s_i32_2, l43, l42, s_i32_5, l44, l45, l46, l47, l48, host)?;
                    l49 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l40, 16u32)?;
                    l50 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    return Ok(l52);
                } else {
                }
            }
            'blk_12: {
                if ops::i32_eq(l41, 640i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                    s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l42, 0i64, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l53 = s_i32_3;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l54 = s_i32_4;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l55 = s_i32_6;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l56 = s_i32_7;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l57 = s_i32_8;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l58 = s_i32_9;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l59 = s_i32_10;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 4i32, 0i32, s_i32_2, l53, l54, s_i32_5, l55, l56, l57, l58, l59, host)?;
                    l60 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l40, 16u32)?;
                    l61 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, l60)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    l63 = l62;
                    return Ok(l63);
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_14: {
        if ops::i32_eq(l4, 2238i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l5, host)?;
            l64 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l64, 0u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l65 = s_i32_2;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 5i32, s_i32_1, l65, host)?;
            l66 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l64, 8u32)?;
            l67 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l66)?;
            ops::i64_store(vm, 0, l68, 8u32, l67)?;
            l69 = l68;
            return Ok(l69);
        } else {
        }
    }
    'blk_15: {
        if ops::i32_eq(l4, 2578i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l70 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l70, 8u32)?;
            l71 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l72 = s_i32_0;
            l73 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l73)) != 0 {
                        break 'blk_16;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l71, host)?;
                    l71 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_18: {
                        if ops::i64_ge_u(l71, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l71, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_19: {
                        if ops::i32_eq(s_i32_0, 2579i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l71, 1i64, host)?;
                            l71 = s_i64_0;
                            l73 = 1i32;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l71, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l74 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l74, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l72, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l74, 8u32)?;
                            l71 = s_i64_0;
                        }
                    }
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l75 = s_i32_3;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l76 = s_i32_4;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l70, 0u32)?;
            l77 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l78 = s_i32_6;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l78, 16u32, l77)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l72, host)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l79 = s_i32_8;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l80 = s_i32_9;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l81 = s_i32_10;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 6i32, 0i32, s_i32_2, l75, l76, s_i32_5, l78, s_i32_7, l79, l80, l81, host)?;
            l82 = s_i32_0;
            l83 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, l82)?;
            ops::i64_store(vm, 0, l84, 8u32, l83)?;
            l85 = l84;
            return Ok(l85);
        } else {
        }
    }
    'blk_20: {
        if ops::i32_eq(l4, 2215i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l0, l5, host)?;
            l86 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l86, 0u32)?;
            l87 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l86, 8u32)?;
            l88 = s_i64_0;
            l89 = 0i64;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    'blk_23: {
                        if ops::i64_lt_u(l89, l87) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l0, l88, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_21;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 21usize, l0, l88, host)?;
                    l88 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l89, 1i64, host)?;
                    l89 = s_i64_0;
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, l87, host)?;
            l90 = s_i32_0;
            l91 = 0i64;
            'blk_24: {
                'blk_25: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l91, l87)) != 0 {
                        break 'blk_24;
                    }
                    'blk_26: {
                        if ops::i64_gt_u(l91, 0i64) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, l88, 312i32, host)?;
                            l88 = s_i64_0;
                        } else {
                        }
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l88, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l92 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l92, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l90, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l92, 8u32)?;
                    l88 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l91, 1i64, host)?;
                    l91 = s_i64_0;
                    continue 'blk_25;
                    break 'blk_25;
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, l88, 2216i32, host)?;
            l88 = s_i64_0;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l90, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 7i32, 0i32, s_i32_2, host)?;
            l93 = s_i32_0;
            l94 = l88;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l95 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l95, 0u32, l93)?;
            ops::i64_store(vm, 0, l95, 8u32, l94)?;
            l96 = l95;
            return Ok(l96);
        } else {
        }
    }
    'blk_27: {
        if ops::i32_eq(l4, 2547i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l97 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l97, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l0, s_i64_1, host)?;
            l98 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l98, 0u32)?;
            'blk_28: {
                if ops::i64_gt_u(s_i64_0, 4294967295i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l98, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, s_i64_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l97, 0u32)?;
            l99 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l100 = s_i32_2;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l100, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l100, 16u32, l99)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 8i32, s_i32_1, l100, host)?;
            l101 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l98, 8u32)?;
            l102 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, l101)?;
            ops::i64_store(vm, 0, l103, 8u32, l102)?;
            l104 = l103;
            return Ok(l104);
        } else {
        }
    }
    'blk_29: {
        if ops::i32_eq(l4, 2548i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l105 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l105, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l0, s_i64_1, host)?;
            l106 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l106, 0u32)?;
            'blk_30: {
                if ops::i64_gt_u(s_i64_0, 4294967295i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l106, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l107 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l106, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, s_i64_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l105, 0u32)?;
            l108 = s_i32_2;
            vm.deduct_1(host)?;
            s_i32_2 = ops::i32_load(vm, 0, l107, 0u32)?;
            l109 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l110 = s_i32_2;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 16u32, l108)?;
            ops::i32_store(vm, 0, l110, 20u32, l109)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 9i32, s_i32_1, l110, host)?;
            l111 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l107, 8u32)?;
            l112 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, l111)?;
            ops::i64_store(vm, 0, l113, 8u32, l112)?;
            l114 = l113;
            return Ok(l114);
        } else {
        }
    }
    'blk_31: {
        if ops::i32_eq(l4, 2580i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l115 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l115, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l116 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l117 = s_i32_3;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l118 = s_i32_4;
            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l115, 0u32)?;
            l119 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l120 = s_i32_6;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l120, 16u32, l119)?;
            s_i32_7 = ops::i32_load(vm, 0, l116, 0u32)?;
            l121 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l122 = s_i32_7;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l122, 16u32, l121)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l123 = s_i32_8;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l124 = s_i32_9;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l125 = s_i32_10;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 10i32, 0i32, s_i32_2, l117, l118, s_i32_5, l120, l122, l123, l124, l125, host)?;
            l126 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l116, 8u32)?;
            l127 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l128 = s_i32_0;
            ops::i32_store(vm, 0, l128, 0u32, l126)?;
            ops::i64_store(vm, 0, l128, 8u32, l127)?;
            l129 = l128;
            return Ok(l129);
        } else {
        }
    }
    'blk_32: {
        if ops::i32_eq(l4, 2202i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l5, host)?;
            l130 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l132 = s_i32_0;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            l131 = l132;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_33: {
                if ops::i64_lt_u(l130, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l130, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l130, 1i64, host)?;
                    l130 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l130, host)?;
                    l133 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l133, 0u32)?;
                    l134 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l135 = s_i32_0;
                    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                    ops::i32_store(vm, 0, l135, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l135, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l135, 16u32, l134)?;
                    l131 = l135;
                    s_i64_0 = ops::i64_load(vm, 0, l133, 8u32)?;
                    l130 = s_i64_0;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l130, host)?;
            l136 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l137 = s_i32_3;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l138 = s_i32_4;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l136, 0u32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l139 = s_i32_7;
            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
            ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l140 = s_i32_8;
            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
            ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l141 = s_i32_9;
            ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
            ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l142 = s_i32_10;
            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
            ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 11i32, 0i32, s_i32_2, l137, l138, s_i32_5, l131, l139, l140, l141, l142, host)?;
            l143 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l136, 8u32)?;
            l144 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l145 = s_i32_0;
            ops::i32_store(vm, 0, l145, 0u32, l143)?;
            ops::i64_store(vm, 0, l145, 8u32, l144)?;
            l146 = l145;
            return Ok(l146);
        } else {
        }
    }
    'blk_35: {
        if ops::i32_eq(l4, 2198i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l147 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l147, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l148 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l148, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l149 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l151 = s_i32_0;
            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
            ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
            l150 = l151;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_36: {
                if ops::i64_lt_u(l149, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l149, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_37: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l149, 1i64, host)?;
                    l149 = s_i64_0;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l149, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l152 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l152, 0u32)?;
                    l153 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l154 = s_i32_0;
                    ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                    ops::i32_store(vm, 0, l154, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l154, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l154, 16u32, l153)?;
                    l150 = l154;
                    s_i64_0 = ops::i64_load(vm, 0, l152, 8u32)?;
                    l149 = s_i64_0;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l148, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l155 = s_i32_4;
            ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
            ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l147, 0u32)?;
            l156 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l157 = s_i32_6;
            ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
            ops::i32_store(vm, 0, l157, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l157, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l157, 16u32, l156)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l158 = s_i32_8;
            ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
            ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l159 = s_i32_9;
            ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
            ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l160 = s_i32_10;
            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
            ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 12i32, 0i32, s_i32_2, s_i32_3, l155, s_i32_5, l157, l150, l158, l159, l160, host)?;
            l161 = s_i32_0;
            l162 = l149;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l163 = s_i32_0;
            ops::i32_store(vm, 0, l163, 0u32, l161)?;
            ops::i64_store(vm, 0, l163, 8u32, l162)?;
            l164 = l163;
            return Ok(l164);
        } else {
        }
    }
    'blk_38: {
        if ops::i32_eq(l4, 2199i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, l0, l5, host)?;
            l165 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l165, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
            l166 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l166, 8u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l167 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l167, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l168 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l165, 0u32)?;
            l169 = s_i32_0;
            s_i32_1 = ops::i32_load8_u(vm, 0, l169, 0u32)?;
            s_i32_0 = 13i32;
            'blk_39: {
                if s_i32_1 != 0 {
                    s_i32_1 = 1i32;
                } else {
                    s_i32_1 = 0i32;
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l169, 4u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l167, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l170 = s_i32_4;
            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
            ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l166, 0u32)?;
            l171 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l172 = s_i32_6;
            ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
            ops::i32_store(vm, 0, l172, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l172, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l172, 16u32, l171)?;
            s_i32_7 = ops::i32_load(vm, 0, l168, 0u32)?;
            l173 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l174 = s_i32_7;
            ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
            ops::i32_store(vm, 0, l174, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l174, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l174, 16u32, l173)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l175 = s_i32_8;
            ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
            ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l176 = s_i32_9;
            ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
            ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l177 = s_i32_10;
            ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
            ops::i32_store(vm, 0, l177, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l177, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, l170, s_i32_5, l172, l174, l175, l176, l177, host)?;
            l178 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l168, 8u32)?;
            l179 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l180 = s_i32_0;
            ops::i32_store(vm, 0, l180, 0u32, l178)?;
            ops::i64_store(vm, 0, l180, 8u32, l179)?;
            l181 = l180;
            return Ok(l181);
        } else {
        }
    }
    'blk_40: {
        if ops::i32_eq(l4, 2201i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l5, host)?;
            l182 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l184 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
            ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
            l183 = l184;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_41: {
                if ops::i64_lt_u(l182, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l182, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_42: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l182, 1i64, host)?;
                    l182 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l182, host)?;
                    l185 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l185, 0u32)?;
                    l186 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l187 = s_i32_0;
                    ops::i32_store(vm, 0, l187, 0u32, ops::i32_add(l187, 16i32))?;
                    ops::i32_store(vm, 0, l187, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l187, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l187, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l187, 16u32, l186)?;
                    l183 = l187;
                    s_i64_0 = ops::i64_load(vm, 0, l185, 8u32)?;
                    l182 = s_i64_0;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l182, host)?;
            l188 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l188, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l189 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l188, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l190 = s_i32_4;
            ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
            ops::i32_store(vm, 0, l190, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l190, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l189, 0u32)?;
            l191 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l192 = s_i32_7;
            ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
            ops::i32_store(vm, 0, l192, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l192, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l192, 16u32, l191)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l193 = s_i32_8;
            ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
            ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l194 = s_i32_9;
            ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
            ops::i32_store(vm, 0, l194, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l194, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l195 = s_i32_10;
            ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
            ops::i32_store(vm, 0, l195, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l195, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 14i32, 0i32, s_i32_2, s_i32_3, l190, s_i32_5, l183, l192, l193, l194, l195, host)?;
            l196 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l189, 8u32)?;
            l197 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l198 = s_i32_0;
            ops::i32_store(vm, 0, l198, 0u32, l196)?;
            ops::i64_store(vm, 0, l198, 8u32, l197)?;
            l199 = l198;
            return Ok(l199);
        } else {
        }
    }
    'blk_43: {
        if ops::i32_eq(l4, 2203i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 26usize, l0, l2, host)?;
            l200 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l201 = s_i32_3;
            ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
            ops::i32_store(vm, 0, l201, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l201, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l202 = s_i32_4;
            ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
            ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l203 = s_i32_6;
            ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
            ops::i32_store(vm, 0, l203, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l203, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l204 = s_i32_7;
            ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
            ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l205 = s_i32_8;
            ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
            ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l206 = s_i32_9;
            ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
            ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
            s_i32_10 = ops::i32_load(vm, 0, l200, 0u32)?;
            l207 = s_i32_10;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l208 = s_i32_10;
            ops::i32_store(vm, 0, l208, 0u32, ops::i32_add(l208, 16i32))?;
            ops::i32_store(vm, 0, l208, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l208, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l208, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l208, 16u32, l207)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 15i32, 0i32, s_i32_2, l201, l202, s_i32_5, l203, l204, l205, l206, l208, host)?;
            l209 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l200, 8u32)?;
            l210 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l211 = s_i32_0;
            ops::i32_store(vm, 0, l211, 0u32, l209)?;
            ops::i64_store(vm, 0, l211, 8u32, l210)?;
            l212 = l211;
            return Ok(l212);
        } else {
        }
    }
    'blk_44: {
        if ops::i32_eq(l4, 2211i32) != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l5, host)?;
            l213 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l213, 8u32)?;
            l214 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l215 = s_i32_0;
            l216 = 0i32;
            'blk_45: {
                'blk_46: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l216)) != 0 {
                        break 'blk_45;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l214, host)?;
                    l214 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_47: {
                        if ops::i64_ge_u(l214, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l214, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_48: {
                        if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l214, 1i64, host)?;
                            l214 = s_i64_0;
                            l216 = 1i32;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l214, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l217 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l217, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l215, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l217, 8u32)?;
                            l214 = s_i64_0;
                        }
                    }
                    continue 'blk_46;
                    break 'blk_46;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l218 = s_i32_3;
            ops::i32_store(vm, 0, l218, 0u32, ops::i32_add(l218, 16i32))?;
            ops::i32_store(vm, 0, l218, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l218, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l218, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l219 = s_i32_4;
            ops::i32_store(vm, 0, l219, 0u32, ops::i32_add(l219, 16i32))?;
            ops::i32_store(vm, 0, l219, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l219, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l219, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l213, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l220 = s_i32_6;
            ops::i32_store(vm, 0, l220, 0u32, ops::i32_add(l220, 16i32))?;
            ops::i32_store(vm, 0, l220, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l220, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l220, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l215, host)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l221 = s_i32_8;
            ops::i32_store(vm, 0, l221, 0u32, ops::i32_add(l221, 16i32))?;
            ops::i32_store(vm, 0, l221, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l221, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l221, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l222 = s_i32_9;
            ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
            ops::i32_store(vm, 0, l222, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l222, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l223 = s_i32_10;
            ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
            ops::i32_store(vm, 0, l223, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l223, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 16i32, 0i32, s_i32_2, l218, l219, s_i32_5, l220, s_i32_7, l221, l222, l223, host)?;
            l224 = s_i32_0;
            l225 = l214;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l226 = s_i32_0;
            ops::i32_store(vm, 0, l226, 0u32, l224)?;
            ops::i64_store(vm, 0, l226, 8u32, l225)?;
            l227 = l226;
            return Ok(l227);
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_49: {
        if ops::i32_eq(l4, 2213i32) != 0 {
            l228 = l5;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 8i64, host)?;
            l229 = s_i32_0;
            l230 = 0i32;
            'blk_50: {
                'blk_51: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l230)) != 0 {
                        break 'blk_50;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l228, host)?;
                    l228 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_52: {
                        if ops::i64_ge_u(l228, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l228, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_53: {
                        if ops::i32_eq(s_i32_0, 2214i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l228, 1i64, host)?;
                            l228 = s_i64_0;
                            l230 = 1i32;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l228, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l231 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l231, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l229, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l231, 8u32)?;
                            l228 = s_i64_0;
                        }
                    }
                    continue 'blk_51;
                    break 'blk_51;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l229, host)?;
            l232 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l232, 4u32)?;
            'blk_54: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 27usize, host)?;
                    l233 = s_i32_0;
                    l234 = l228;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l235 = s_i32_0;
                    ops::i32_store(vm, 0, l235, 0u32, l233)?;
                    ops::i64_store(vm, 0, l235, 8u32, l234)?;
                    l236 = l235;
                    return Ok(l236);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 17i32, 0i32, l232, host)?;
                    l237 = s_i32_0;
                    l238 = l228;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l239 = s_i32_0;
                    ops::i32_store(vm, 0, l239, 0u32, l237)?;
                    ops::i64_store(vm, 0, l239, 8u32, l238)?;
                    l240 = l239;
                    return Ok(l240);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_55: {
        if ops::i32_eq(l4, 2448i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l241 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l241, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l242 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l242, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l243 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l241, 0u32)?;
            l244 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l242, 0u32)?;
            l245 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l243, 0u32)?;
            l246 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l247 = s_i32_2;
            ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
            ops::i32_store(vm, 0, l247, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l247, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l247, 16u32, l244)?;
            ops::i32_store(vm, 0, l247, 20u32, l245)?;
            ops::i32_store(vm, 0, l247, 24u32, l246)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 18i32, 0i32, l247, host)?;
            l248 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l243, 8u32)?;
            l249 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l250 = s_i32_0;
            ops::i32_store(vm, 0, l250, 0u32, l248)?;
            ops::i64_store(vm, 0, l250, 8u32, l249)?;
            l251 = l250;
            return Ok(l251);
        } else {
        }
    }
    'blk_56: {
        if ops::i32_eq(l4, 2449i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l252 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l252, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l253 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l252, 0u32)?;
            l254 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l253, 0u32)?;
            l255 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l256 = s_i32_2;
            ops::i32_store(vm, 0, l256, 0u32, ops::i32_add(l256, 16i32))?;
            ops::i32_store(vm, 0, l256, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l256, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l256, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l256, 16u32, l254)?;
            ops::i32_store(vm, 0, l256, 20u32, l255)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 19i32, 0i32, l256, host)?;
            l257 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l253, 8u32)?;
            l258 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l259 = s_i32_0;
            ops::i32_store(vm, 0, l259, 0u32, l257)?;
            ops::i64_store(vm, 0, l259, 8u32, l258)?;
            l260 = l259;
            return Ok(l260);
        } else {
        }
    }
    'blk_57: {
        if ops::i32_eq(l4, 2450i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l261 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l261, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l262 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l262, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l263 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l263, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l264 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l262, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l265 = s_i32_4;
            ops::i32_store(vm, 0, l265, 0u32, ops::i32_add(l265, 16i32))?;
            ops::i32_store(vm, 0, l265, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l265, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l265, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l261, 0u32)?;
            l266 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l267 = s_i32_6;
            ops::i32_store(vm, 0, l267, 0u32, ops::i32_add(l267, 16i32))?;
            ops::i32_store(vm, 0, l267, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l267, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l267, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l267, 16u32, l266)?;
            s_i32_7 = ops::i32_load(vm, 0, l263, 0u32)?;
            l268 = s_i32_7;
            s_i32_7 = ops::i32_load(vm, 0, l264, 0u32)?;
            l269 = s_i32_7;
            vm.deduct_1(host)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l270 = s_i32_7;
            ops::i32_store(vm, 0, l270, 0u32, ops::i32_add(l270, 16i32))?;
            ops::i32_store(vm, 0, l270, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l270, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l270, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l270, 16u32, l268)?;
            ops::i32_store(vm, 0, l270, 20u32, l269)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l271 = s_i32_8;
            ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
            ops::i32_store(vm, 0, l271, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l271, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l272 = s_i32_9;
            ops::i32_store(vm, 0, l272, 0u32, ops::i32_add(l272, 16i32))?;
            ops::i32_store(vm, 0, l272, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l272, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l272, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l273 = s_i32_10;
            ops::i32_store(vm, 0, l273, 0u32, ops::i32_add(l273, 16i32))?;
            ops::i32_store(vm, 0, l273, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l273, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l273, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 20i32, 0i32, s_i32_2, s_i32_3, l265, s_i32_5, l267, l270, l271, l272, l273, host)?;
            l274 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l264, 8u32)?;
            l275 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l276 = s_i32_0;
            ops::i32_store(vm, 0, l276, 0u32, l274)?;
            ops::i64_store(vm, 0, l276, 8u32, l275)?;
            l277 = l276;
            return Ok(l277);
        } else {
        }
    }
    'blk_58: {
        if ops::i32_eq(l4, 2451i32) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l278 = s_i32_2;
            ops::i32_store(vm, 0, l278, 0u32, ops::i32_add(l278, 16i32))?;
            ops::i32_store(vm, 0, l278, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l278, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l278, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 21i32, 0i32, l278, host)?;
            l279 = s_i32_0;
            l280 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l281 = s_i32_0;
            ops::i32_store(vm, 0, l281, 0u32, l279)?;
            ops::i64_store(vm, 0, l281, 8u32, l280)?;
            l282 = l281;
            return Ok(l282);
        } else {
        }
    }
    'blk_59: {
        if ops::i32_eq(l4, 2452i32) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l283 = s_i32_2;
            ops::i32_store(vm, 0, l283, 0u32, ops::i32_add(l283, 16i32))?;
            ops::i32_store(vm, 0, l283, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l283, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l283, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 22i32, 0i32, l283, host)?;
            l284 = s_i32_0;
            l285 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l286 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l286, 0u32, l284)?;
            ops::i64_store(vm, 0, l286, 8u32, l285)?;
            l287 = l286;
            return Ok(l287);
        } else {
        }
    }
    'blk_60: {
        if ops::i32_eq(l4, 2453i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l5, host)?;
            l288 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_61: {
                if ops::i64_lt_u(l288, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l288, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_62: {
                if s_i32_0 != 0 {
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l289 = s_i32_2;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l289, 0u32, ops::i32_add(l289, 16i32))?;
                    ops::i32_store(vm, 0, l289, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l289, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l289, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 23i32, 0i32, l289, host)?;
                    l290 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l288, 1i64, host)?;
                    l291 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l292 = s_i32_0;
                    ops::i32_store(vm, 0, l292, 0u32, l290)?;
                    ops::i64_store(vm, 0, l292, 8u32, l291)?;
                    l293 = l292;
                    return Ok(l293);
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l288, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l294 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_2 = ops::i32_load(vm, 0, l294, 0u32)?;
                    l295 = s_i32_2;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l296 = s_i32_2;
                    ops::i32_store(vm, 0, l296, 0u32, ops::i32_add(l296, 16i32))?;
                    ops::i32_store(vm, 0, l296, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l296, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l296, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l296, 16u32, l295)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 23i32, 0i32, l296, host)?;
                    l297 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l294, 8u32)?;
                    l298 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l299 = s_i32_0;
                    ops::i32_store(vm, 0, l299, 0u32, l297)?;
                    ops::i64_store(vm, 0, l299, 8u32, l298)?;
                    l300 = l299;
                    return Ok(l300);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_63: {
        if ops::i32_eq(l4, 2455i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 27usize, host)?;
            l301 = s_i32_0;
            l302 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l303 = s_i32_0;
            ops::i32_store(vm, 0, l303, 0u32, l301)?;
            ops::i64_store(vm, 0, l303, 8u32, l302)?;
            l304 = l303;
            return Ok(l304);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, l4, host)?;
    'blk_64: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l305 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l305, 0u32)?;
            l306 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l307 = s_i32_2;
            ops::i32_store(vm, 0, l307, 0u32, ops::i32_add(l307, 16i32))?;
            ops::i32_store(vm, 0, l307, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l307, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l307, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l307, 16u32, l306)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 25i32, l4, l307, host)?;
            l308 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l305, 8u32)?;
            l309 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l310 = s_i32_0;
            ops::i32_store(vm, 0, l310, 0u32, l308)?;
            ops::i64_store(vm, 0, l310, 8u32, l309)?;
            l311 = l310;
            return Ok(l311);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 29usize, l4, host)?;
    'blk_65: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l312 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l312, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l313 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l312, 0u32)?;
            l314 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l313, 0u32)?;
            l315 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l316 = s_i32_2;
            ops::i32_store(vm, 0, l316, 0u32, ops::i32_add(l316, 16i32))?;
            ops::i32_store(vm, 0, l316, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l316, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l316, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l316, 16u32, l314)?;
            ops::i32_store(vm, 0, l316, 20u32, l315)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 26i32, l4, l316, host)?;
            l317 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l313, 8u32)?;
            l318 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l319 = s_i32_0;
            ops::i32_store(vm, 0, l319, 0u32, l317)?;
            ops::i64_store(vm, 0, l319, 8u32, l318)?;
            l320 = l319;
            return Ok(l320);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l4, host)?;
    'blk_66: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l321 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l321, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l322 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l322, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l323 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l321, 0u32)?;
            l324 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l322, 0u32)?;
            l325 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l323, 0u32)?;
            l326 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l327 = s_i32_2;
            ops::i32_store(vm, 0, l327, 0u32, ops::i32_add(l327, 16i32))?;
            ops::i32_store(vm, 0, l327, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l327, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l327, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l327, 16u32, l324)?;
            ops::i32_store(vm, 0, l327, 20u32, l325)?;
            ops::i32_store(vm, 0, l327, 24u32, l326)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 27i32, l4, l327, host)?;
            l328 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l323, 8u32)?;
            l329 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l330 = s_i32_0;
            ops::i32_store(vm, 0, l330, 0u32, l328)?;
            ops::i64_store(vm, 0, l330, 8u32, l329)?;
            l331 = l330;
            return Ok(l331);
        } else {
        }
    }
    'blk_67: {
        if ops::i32_eq(l4, 2562i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l332 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l332, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
            l333 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l334 = s_i32_3;
            ops::i32_store(vm, 0, l334, 0u32, ops::i32_add(l334, 16i32))?;
            ops::i32_store(vm, 0, l334, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l334, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l334, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l335 = s_i32_4;
            ops::i32_store(vm, 0, l335, 0u32, ops::i32_add(l335, 16i32))?;
            ops::i32_store(vm, 0, l335, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l335, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l335, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l333, 0u32)?;
            l336 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l337 = s_i32_6;
            ops::i32_store(vm, 0, l337, 0u32, ops::i32_add(l337, 16i32))?;
            ops::i32_store(vm, 0, l337, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l337, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l337, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l337, 16u32, l336)?;
            s_i32_7 = ops::i32_load(vm, 0, l332, 0u32)?;
            l338 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l339 = s_i32_7;
            ops::i32_store(vm, 0, l339, 0u32, ops::i32_add(l339, 16i32))?;
            ops::i32_store(vm, 0, l339, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l339, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l339, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l339, 16u32, l338)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l340 = s_i32_8;
            ops::i32_store(vm, 0, l340, 0u32, ops::i32_add(l340, 16i32))?;
            ops::i32_store(vm, 0, l340, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l340, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l340, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l341 = s_i32_9;
            ops::i32_store(vm, 0, l341, 0u32, ops::i32_add(l341, 16i32))?;
            ops::i32_store(vm, 0, l341, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l341, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l341, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l342 = s_i32_10;
            ops::i32_store(vm, 0, l342, 0u32, ops::i32_add(l342, 16i32))?;
            ops::i32_store(vm, 0, l342, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l342, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l342, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 28i32, 0i32, s_i32_2, l334, l335, s_i32_5, l337, l339, l340, l341, l342, host)?;
            l343 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l333, 8u32)?;
            l344 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l345 = s_i32_0;
            ops::i32_store(vm, 0, l345, 0u32, l343)?;
            ops::i64_store(vm, 0, l345, 8u32, l344)?;
            l346 = l345;
            return Ok(l346);
        } else {
        }
    }
    'blk_68: {
        if ops::i32_eq(l4, 2227i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l5, host)?;
            l347 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l347, 8u32)?;
            l348 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l349 = s_i32_0;
            l350 = 0i32;
            'blk_69: {
                'blk_70: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l350)) != 0 {
                        break 'blk_69;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l348, host)?;
                    l348 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_71: {
                        if ops::i64_ge_u(l348, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l348, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_72: {
                        if ops::i32_eq(s_i32_0, 2228i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l348, 1i64, host)?;
                            l348 = s_i64_0;
                            l350 = 1i32;
                        } else {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, l348, 2229i32, host)?;
                            l348 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l348, host)?;
                            l351 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l351, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l352 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l351, 0u32)?;
                            l353 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l352, 0u32)?;
                            l354 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l355 = s_i32_1;
                            ops::i32_store(vm, 0, l355, 0u32, l353)?;
                            ops::i32_store(vm, 0, l355, 4u32, l354)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l349, l355, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l352, 8u32)?;
                            l348 = s_i64_0;
                        }
                    }
                    continue 'blk_70;
                    break 'blk_70;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l349, 4u32)?;
            'blk_73: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l356 = s_i32_3;
            ops::i32_store(vm, 0, l356, 0u32, ops::i32_add(l356, 16i32))?;
            ops::i32_store(vm, 0, l356, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l356, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l356, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l357 = s_i32_4;
            ops::i32_store(vm, 0, l357, 0u32, ops::i32_add(l357, 16i32))?;
            ops::i32_store(vm, 0, l357, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l357, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l357, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l347, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l358 = s_i32_6;
            ops::i32_store(vm, 0, l358, 0u32, ops::i32_add(l358, 16i32))?;
            ops::i32_store(vm, 0, l358, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l358, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l358, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l359 = s_i32_7;
            ops::i32_store(vm, 0, l359, 0u32, ops::i32_add(l359, 16i32))?;
            ops::i32_store(vm, 0, l359, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l359, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l359, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l349, host)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l360 = s_i32_9;
            ops::i32_store(vm, 0, l360, 0u32, ops::i32_add(l360, 16i32))?;
            ops::i32_store(vm, 0, l360, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l360, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l360, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l361 = s_i32_10;
            ops::i32_store(vm, 0, l361, 0u32, ops::i32_add(l361, 16i32))?;
            ops::i32_store(vm, 0, l361, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l361, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l361, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 29i32, 0i32, s_i32_2, l356, l357, s_i32_5, l358, l359, s_i32_8, l360, l361, host)?;
            l362 = s_i32_0;
            l363 = l348;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l364 = s_i32_0;
            ops::i32_store(vm, 0, l364, 0u32, l362)?;
            ops::i64_store(vm, 0, l364, 8u32, l363)?;
            l365 = l364;
            return Ok(l365);
        } else {
        }
    }
    'blk_74: {
        if ops::i32_eq(l4, 2549i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l366 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l366, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l367 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l367, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l368 = s_i32_4;
            ops::i32_store(vm, 0, l368, 0u32, ops::i32_add(l368, 16i32))?;
            ops::i32_store(vm, 0, l368, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l368, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l368, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l369 = s_i32_6;
            ops::i32_store(vm, 0, l369, 0u32, ops::i32_add(l369, 16i32))?;
            ops::i32_store(vm, 0, l369, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l369, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l369, 12u32, 1i32)?;
            s_i32_7 = ops::i32_load(vm, 0, l366, 0u32)?;
            l370 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l371 = s_i32_7;
            ops::i32_store(vm, 0, l371, 0u32, ops::i32_add(l371, 16i32))?;
            ops::i32_store(vm, 0, l371, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l371, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l371, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l371, 16u32, l370)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l372 = s_i32_8;
            ops::i32_store(vm, 0, l372, 0u32, ops::i32_add(l372, 16i32))?;
            ops::i32_store(vm, 0, l372, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l372, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l372, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l373 = s_i32_9;
            ops::i32_store(vm, 0, l373, 0u32, ops::i32_add(l373, 16i32))?;
            ops::i32_store(vm, 0, l373, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l373, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l373, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l374 = s_i32_10;
            ops::i32_store(vm, 0, l374, 0u32, ops::i32_add(l374, 16i32))?;
            ops::i32_store(vm, 0, l374, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l374, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l374, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 30i32, 0i32, s_i32_2, s_i32_3, l368, s_i32_5, l369, l371, l372, l373, l374, host)?;
            l375 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l367, 8u32)?;
            l376 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l377 = s_i32_0;
            ops::i32_store(vm, 0, l377, 0u32, l375)?;
            ops::i64_store(vm, 0, l377, 8u32, l376)?;
            l378 = l377;
            return Ok(l378);
        } else {
        }
    }
    'blk_75: {
        if ops::i32_eq(l4, 2550i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l379 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l379, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l380 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l380, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l381 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l380, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l382 = s_i32_4;
            ops::i32_store(vm, 0, l382, 0u32, ops::i32_add(l382, 16i32))?;
            ops::i32_store(vm, 0, l382, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l382, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l382, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l383 = s_i32_6;
            ops::i32_store(vm, 0, l383, 0u32, ops::i32_add(l383, 16i32))?;
            ops::i32_store(vm, 0, l383, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l383, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l383, 12u32, 1i32)?;
            s_i32_7 = ops::i32_load(vm, 0, l379, 0u32)?;
            l384 = s_i32_7;
            s_i32_7 = ops::i32_load(vm, 0, l381, 0u32)?;
            l385 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l386 = s_i32_7;
            ops::i32_store(vm, 0, l386, 0u32, ops::i32_add(l386, 16i32))?;
            ops::i32_store(vm, 0, l386, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l386, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l386, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l386, 16u32, l384)?;
            ops::i32_store(vm, 0, l386, 20u32, l385)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l387 = s_i32_8;
            ops::i32_store(vm, 0, l387, 0u32, ops::i32_add(l387, 16i32))?;
            ops::i32_store(vm, 0, l387, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l387, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l387, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l388 = s_i32_9;
            ops::i32_store(vm, 0, l388, 0u32, ops::i32_add(l388, 16i32))?;
            ops::i32_store(vm, 0, l388, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l388, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l388, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l389 = s_i32_10;
            ops::i32_store(vm, 0, l389, 0u32, ops::i32_add(l389, 16i32))?;
            ops::i32_store(vm, 0, l389, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l389, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l389, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 31i32, 0i32, s_i32_2, s_i32_3, l382, s_i32_5, l383, l386, l387, l388, l389, host)?;
            l390 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l381, 8u32)?;
            l391 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l392 = s_i32_0;
            ops::i32_store(vm, 0, l392, 0u32, l390)?;
            ops::i64_store(vm, 0, l392, 8u32, l391)?;
            l393 = l392;
            return Ok(l393);
        } else {
        }
    }
    'blk_76: {
        if ops::i32_eq(l4, 2233i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l5, host)?;
            l394 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l394, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l395 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l395, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l396 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l398 = s_i32_0;
            ops::i32_store(vm, 0, l398, 0u32, ops::i32_add(l398, 16i32))?;
            ops::i32_store(vm, 0, l398, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l398, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l398, 12u32, 1i32)?;
            l397 = l398;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_77: {
                if ops::i64_lt_u(l396, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l396, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_78: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l396, 1i64, host)?;
                    l396 = s_i64_0;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l396, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l399 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l399, 0u32)?;
                    l400 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l401 = s_i32_0;
                    ops::i32_store(vm, 0, l401, 0u32, ops::i32_add(l401, 16i32))?;
                    ops::i32_store(vm, 0, l401, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l401, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l401, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l401, 16u32, l400)?;
                    l397 = l401;
                    s_i64_0 = ops::i64_load(vm, 0, l399, 8u32)?;
                    l396 = s_i64_0;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l395, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l402 = s_i32_4;
            ops::i32_store(vm, 0, l402, 0u32, ops::i32_add(l402, 16i32))?;
            ops::i32_store(vm, 0, l402, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l402, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l402, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_5 = ops::i32_load(vm, 0, l394, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l403 = s_i32_6;
            ops::i32_store(vm, 0, l403, 0u32, ops::i32_add(l403, 16i32))?;
            ops::i32_store(vm, 0, l403, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l403, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l403, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l404 = s_i32_8;
            ops::i32_store(vm, 0, l404, 0u32, ops::i32_add(l404, 16i32))?;
            ops::i32_store(vm, 0, l404, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l404, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l404, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l405 = s_i32_9;
            ops::i32_store(vm, 0, l405, 0u32, ops::i32_add(l405, 16i32))?;
            ops::i32_store(vm, 0, l405, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l405, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l405, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l406 = s_i32_10;
            ops::i32_store(vm, 0, l406, 0u32, ops::i32_add(l406, 16i32))?;
            ops::i32_store(vm, 0, l406, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l406, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l406, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 32i32, 0i32, s_i32_2, s_i32_3, l402, s_i32_5, l403, l397, l404, l405, l406, host)?;
            l407 = s_i32_0;
            l408 = l396;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l409 = s_i32_0;
            ops::i32_store(vm, 0, l409, 0u32, l407)?;
            ops::i64_store(vm, 0, l409, 8u32, l408)?;
            l410 = l409;
            return Ok(l410);
        } else {
        }
    }
    'blk_79: {
        if ops::i32_eq(l4, 2234i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l411 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l412 = s_i32_3;
            ops::i32_store(vm, 0, l412, 0u32, ops::i32_add(l412, 16i32))?;
            ops::i32_store(vm, 0, l412, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l412, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l412, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l413 = s_i32_4;
            ops::i32_store(vm, 0, l413, 0u32, ops::i32_add(l413, 16i32))?;
            ops::i32_store(vm, 0, l413, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l413, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l413, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l411, 0u32)?;
            l414 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l415 = s_i32_6;
            ops::i32_store(vm, 0, l415, 0u32, ops::i32_add(l415, 16i32))?;
            ops::i32_store(vm, 0, l415, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l415, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l415, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l415, 16u32, l414)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l416 = s_i32_7;
            ops::i32_store(vm, 0, l416, 0u32, ops::i32_add(l416, 16i32))?;
            ops::i32_store(vm, 0, l416, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l416, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l416, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l417 = s_i32_8;
            ops::i32_store(vm, 0, l417, 0u32, ops::i32_add(l417, 16i32))?;
            ops::i32_store(vm, 0, l417, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l417, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l417, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l418 = s_i32_9;
            ops::i32_store(vm, 0, l418, 0u32, ops::i32_add(l418, 16i32))?;
            ops::i32_store(vm, 0, l418, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l418, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l418, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l419 = s_i32_10;
            ops::i32_store(vm, 0, l419, 0u32, ops::i32_add(l419, 16i32))?;
            ops::i32_store(vm, 0, l419, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l419, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l419, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 33i32, 0i32, s_i32_2, l412, l413, s_i32_5, l415, l416, l417, l418, l419, host)?;
            l420 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l411, 8u32)?;
            l421 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l422 = s_i32_0;
            ops::i32_store(vm, 0, l422, 0u32, l420)?;
            ops::i64_store(vm, 0, l422, 8u32, l421)?;
            l423 = l422;
            return Ok(l423);
        } else {
        }
    }
    'blk_80: {
        if ops::i32_eq(l4, 2235i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_81: {
                if ops::i32_eq(l4, 2236i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_82: {
                        if ops::i32_eq(l4, 2237i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l4, 2551i32);
                        }
                    }
                }
            }
        }
    }
    'blk_83: {
        if s_i32_0 != 0 {
            l424 = l5;
            'blk_84: {
                if ops::i32_eq(l4, 2551i32) != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l424, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l429 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l429, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
                    l430 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l429, 0u32)?;
                    l427 = s_i32_0;
                    l428 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l430, 0u32)?;
                    l425 = s_i32_0;
                    l426 = 1i32;
                    s_i64_0 = ops::i64_load(vm, 0, l430, 8u32)?;
                    l424 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l424, host)?;
                    l431 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l431, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l432 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l431, 0u32)?;
                    l425 = s_i32_0;
                    l426 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l432, 0u32)?;
                    l427 = s_i32_0;
                    l428 = 1i32;
                    s_i64_0 = ops::i64_load(vm, 0, l432, 8u32)?;
                    l424 = s_i64_0;
                }
            }
            'blk_85: {
                if ops::i32_eq(l4, 2235i32) != 0 {
                    s_i32_0 = 34i32;
                } else {
                    'blk_86: {
                        if ops::i32_eq(l4, 2236i32) != 0 {
                            s_i32_0 = 35i32;
                        } else {
                            'blk_87: {
                                if ops::i32_eq(l4, 2237i32) != 0 {
                                    s_i32_0 = 36i32;
                                } else {
                                    s_i32_0 = 37i32;
                                }
                            }
                        }
                    }
                }
            }
            l433 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l434 = s_i32_3;
            ops::i32_store(vm, 0, l434, 0u32, ops::i32_add(l434, 16i32))?;
            ops::i32_store(vm, 0, l434, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l434, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l434, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l435 = s_i32_4;
            ops::i32_store(vm, 0, l435, 0u32, ops::i32_add(l435, 16i32))?;
            ops::i32_store(vm, 0, l435, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l435, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l435, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_0 = l433;
            s_i32_1 = 0i32;
            s_i32_3 = l434;
            s_i32_4 = l435;
            'blk_88: {
                if ops::i32_eqz(l426) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l436 = l425;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l437 = s_i32_6;
            ops::i32_store(vm, 0, l437, 0u32, ops::i32_add(l437, 16i32))?;
            ops::i32_store(vm, 0, l437, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l437, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l437, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l437, 16u32, l436)?;
            s_i32_6 = l437;
            'blk_89: {
                if ops::i32_eqz(l428) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l438 = l427;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l439 = s_i32_7;
            ops::i32_store(vm, 0, l439, 0u32, ops::i32_add(l439, 16i32))?;
            ops::i32_store(vm, 0, l439, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l439, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l439, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l439, 16u32, l438)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l440 = s_i32_8;
            ops::i32_store(vm, 0, l440, 0u32, ops::i32_add(l440, 16i32))?;
            ops::i32_store(vm, 0, l440, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l440, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l440, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l441 = s_i32_9;
            ops::i32_store(vm, 0, l441, 0u32, ops::i32_add(l441, 16i32))?;
            ops::i32_store(vm, 0, l441, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l441, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l441, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l442 = s_i32_10;
            ops::i32_store(vm, 0, l442, 0u32, ops::i32_add(l442, 16i32))?;
            ops::i32_store(vm, 0, l442, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l442, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l442, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, l439, l440, l441, l442, host)?;
            l443 = s_i32_0;
            l444 = l424;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l445 = s_i32_0;
            ops::i32_store(vm, 0, l445, 0u32, l443)?;
            ops::i64_store(vm, 0, l445, 8u32, l444)?;
            l446 = l445;
            return Ok(l446);
        } else {
        }
    }
    'blk_90: {
        if ops::i32_eq(l4, 2552i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l4, 2459i32);
        }
    }
    'blk_91: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l447 = s_i32_0;
            'blk_92: {
                if ops::i32_eq(l4, 2552i32) != 0 {
                    s_i32_0 = 38i32;
                } else {
                    s_i32_0 = 40i32;
                }
            }
            l448 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l447, 0u32)?;
            l449 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l450 = s_i32_2;
            ops::i32_store(vm, 0, l450, 0u32, ops::i32_add(l450, 16i32))?;
            ops::i32_store(vm, 0, l450, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l450, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l450, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l450, 16u32, l449)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l448, 0i32, l450, host)?;
            l451 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l447, 8u32)?;
            l452 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l453 = s_i32_0;
            ops::i32_store(vm, 0, l453, 0u32, l451)?;
            ops::i64_store(vm, 0, l453, 8u32, l452)?;
            l454 = l453;
            return Ok(l454);
        } else {
        }
    }
    'blk_93: {
        if ops::i32_eq(l4, 2456i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l455 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l455, 8u32)?;
            l456 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l457 = s_i32_0;
            l458 = 0i32;
            'blk_94: {
                'blk_95: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l458)) != 0 {
                        break 'blk_94;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l456, host)?;
                    l456 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_96: {
                        if ops::i64_ge_u(l456, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l456, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_97: {
                        if ops::i32_ne(s_i32_0, 2458i32) != 0 {
                            l458 = 1i32;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l456, 1i64, host)?;
                            l456 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l456, host)?;
                            l459 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l459, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l456 = s_i64_0;
                            l460 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, 0i32, host)?;
                            l461 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l463 = s_i32_0;
                            ops::i32_store(vm, 0, l463, 0u32, ops::i32_add(l463, 16i32))?;
                            ops::i32_store(vm, 0, l463, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l463, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l463, 12u32, 1i32)?;
                            l462 = l463;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_98: {
                                if ops::i64_lt_u(l456, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l456, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_99: {
                                if s_i32_0 != 0 {
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l456, 1i64, host)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, s_i64_1, 316i32, host)?;
                                    l456 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l456, host)?;
                                    l464 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l464, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                                    l465 = s_i32_0;
                                    l460 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l464, 0u32)?;
                                    l461 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l465, 0u32)?;
                                    l462 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l465, 8u32)?;
                                    l456 = s_i64_0;
                                }
                            }
                            vm.enter_call()?;
                            let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l456, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l466 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l459, 0u32)?;
                            l467 = s_i32_1;
                            l468 = l460;
                            l469 = l461;
                            l470 = l462;
                            s_i32_1 = ops::i32_load(vm, 0, l466, 0u32)?;
                            l471 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                            l472 = s_i32_1;
                            ops::i32_store(vm, 0, l472, 0u32, l467)?;
                            ops::i32_store8(vm, 0, l472, 4u32, l468)?;
                            ops::i32_store(vm, 0, l472, 8u32, l469)?;
                            ops::i32_store(vm, 0, l472, 12u32, l470)?;
                            ops::i32_store(vm, 0, l472, 16u32, l471)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l457, l472, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l466, 8u32)?;
                            l456 = s_i64_0;
                        }
                    }
                    continue 'blk_95;
                    break 'blk_95;
                }
            }
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l456, host)?;
            l456 = s_i64_0;
            l473 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l455, 0u32)?;
            l475 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l476 = s_i32_0;
            ops::i32_store(vm, 0, l476, 0u32, ops::i32_add(l476, 16i32))?;
            ops::i32_store(vm, 0, l476, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l476, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l476, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l476, 16u32, l475)?;
            l474 = l476;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_100: {
                if ops::i64_lt_u(l456, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l456, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_101: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l456, 1i64, host)?;
                    l456 = s_i64_0;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_3af064485a6d(vm, dispatch, g_map, c_map, l0, l456, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l477 = s_i32_0;
                    l473 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l455, 0u32)?;
                    l478 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l477, 0u32)?;
                    l479 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                    l480 = s_i32_0;
                    ops::i32_store(vm, 0, l480, 0u32, ops::i32_add(l480, 16i32))?;
                    ops::i32_store(vm, 0, l480, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l480, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l480, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l480, 16u32, l478)?;
                    ops::i32_store(vm, 0, l480, 20u32, l479)?;
                    l474 = l480;
                    s_i64_0 = ops::i64_load(vm, 0, l477, 8u32)?;
                    l456 = s_i64_0;
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, l456, 2457i32, host)?;
            l456 = s_i64_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l481 = s_i32_3;
            ops::i32_store(vm, 0, l481, 0u32, ops::i32_add(l481, 16i32))?;
            ops::i32_store(vm, 0, l481, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l481, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l481, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l482 = s_i32_4;
            ops::i32_store(vm, 0, l482, 0u32, ops::i32_add(l482, 16i32))?;
            ops::i32_store(vm, 0, l482, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l482, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l482, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l483 = s_i32_6;
            ops::i32_store(vm, 0, l483, 0u32, ops::i32_add(l483, 16i32))?;
            ops::i32_store(vm, 0, l483, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l483, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l483, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l484 = s_i32_8;
            ops::i32_store(vm, 0, l484, 0u32, ops::i32_add(l484, 16i32))?;
            ops::i32_store(vm, 0, l484, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l484, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l484, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l457, host)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l485 = s_i32_10;
            ops::i32_store(vm, 0, l485, 0u32, ops::i32_add(l485, 16i32))?;
            ops::i32_store(vm, 0, l485, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l485, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l485, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 39i32, l473, s_i32_2, l481, l482, s_i32_5, l483, l474, l484, s_i32_9, l485, host)?;
            l486 = s_i32_0;
            l487 = l456;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l488 = s_i32_0;
            ops::i32_store(vm, 0, l488, 0u32, l486)?;
            ops::i64_store(vm, 0, l488, 8u32, l487)?;
            l489 = l488;
            return Ok(l489);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_892a13580cac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l1, 2203i32, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l3, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l4 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l4, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l5 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l5, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l6 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l6, 8u32)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l7 = s_i32_0;
    l8 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l8)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 2205i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
                    l9 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l9, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
                    l10 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l9, 0u32)?;
                    l11 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 0u32)?;
                    l12 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 8i32, host)?;
                    l13 = s_i32_1;
                    ops::i32_store(vm, 0, l13, 0u32, l11)?;
                    ops::i32_store(vm, 0, l13, 4u32, l12)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l7, l13, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
                    l2 = s_i64_0;
                } else {
                    l8 = 1i32;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l14 = s_i32_0;
    l15 = 0i32;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l15)) != 0 {
                break 'blk_5;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_7: {
                if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 2206i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                    l2 = s_i64_0;
                    l16 = 0i32;
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i32_eqz(l16)) != 0 {
                                break 'blk_9;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
                            l2 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_11: {
                                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l17 = s_i32_0;
                            'blk_12: {
                                if ops::i32_eq(l17, 2207i32) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                    l2 = s_i64_0;
                                    l16 = 1i32;
                                } else {
                                    'blk_13: {
                                        if ops::i32_ne(l17, 2208i32) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                    l2 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
                                    l18 = s_i32_0;
                                    l19 = 0i32;
                                    'blk_14: {
                                        'blk_15: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i32_eqz(l19)) != 0 {
                                                break 'blk_14;
                                            }
                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
                                            l2 = s_i64_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                            'blk_16: {
                                                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                            'blk_17: {
                                                if ops::i32_eq(s_i32_0, 2209i32) != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                                    l2 = s_i64_0;
                                                    l19 = 1i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l2, host)?;
                                                    l20 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l18, s_i32_1, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
                                                    l2 = s_i64_0;
                                                }
                                            }
                                            continue 'blk_15;
                                            break 'blk_15;
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
                                    l2 = s_i64_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                    'blk_18: {
                                        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                    l21 = s_i32_0;
                                    'blk_19: {
                                        if ops::i32_eq(l21, 316i32) != 0 {
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l18, host)?;
                                            l22 = s_i32_1;
                                            l23 = 0i32;
                                            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 15usize, host)?;
                                            l24 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
                                            l25 = s_i32_1;
                                            ops::i32_store(vm, 0, l25, 0u32, l22)?;
                                            ops::i32_store8(vm, 0, l25, 4u32, l23)?;
                                            ops::i32_store(vm, 0, l25, 8u32, l24)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l14, l25, host)?;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                            l2 = s_i64_0;
                                        } else {
                                            'blk_20: {
                                                if ops::i32_eq(l21, 2454i32) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l2, host)?;
                                                    l26 = s_i32_0;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l18, host)?;
                                                    l27 = s_i32_1;
                                                    l28 = 2i32;
                                                    s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                                                    l29 = s_i32_1;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
                                                    l30 = s_i32_1;
                                                    ops::i32_store(vm, 0, l30, 0u32, l27)?;
                                                    ops::i32_store8(vm, 0, l30, 4u32, l28)?;
                                                    ops::i32_store(vm, 0, l30, 8u32, l29)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l14, l30, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l26, 8u32)?;
                                                    l2 = s_i64_0;
                                                }
                                            }
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l2, 2210i32, host)?;
                                    l2 = s_i64_0;
                                }
                            }
                            continue 'blk_10;
                            break 'blk_10;
                        }
                    }
                } else {
                    l15 = 1i32;
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l2, host)?;
    l31 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l31, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, s_i64_1, 2204i32, host)?;
    l2 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l34 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l35 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l7, host)?;
    l36 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l14, host)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l38 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 28i32, host)?;
    l39 = s_i32_0;
    ops::i32_store8(vm, 0, l39, 0u32, l32)?;
    ops::i32_store(vm, 0, l39, 4u32, l33)?;
    ops::i32_store(vm, 0, l39, 8u32, l34)?;
    ops::i32_store(vm, 0, l39, 12u32, l35)?;
    ops::i32_store(vm, 0, l39, 16u32, l36)?;
    ops::i32_store(vm, 0, l39, 20u32, l37)?;
    ops::i32_store(vm, 0, l39, 24u32, l38)?;
    l40 = l39;
    l41 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, l40)?;
    ops::i64_store(vm, 0, l42, 8u32, l41)?;
    l43 = l42;
    return Ok(l43);
    }

    #[inline(never)]
    pub fn f_ec74ceeb9093_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    'self_tail: loop {
        vm.deduct_1(host)?;
        let mut l2: i64 = 0i64;
        let mut l3: i32 = 0i32;
        let mut l4: i64 = 0i64;
        let mut l5: i64 = 0i64;
        let mut l6: i32 = 0i32;
        let mut l7: i64 = 0i64;
        let mut l8: i32 = 0i32;
        let mut l9: i64 = 0i64;
        let mut l10: i32 = 0i32;
        let mut l11: i64 = 0i64;
        let mut l12: i64 = 0i64;
        let mut l13: i64 = 0i64;
        let mut l14: i32 = 0i32;
        let mut l15: i64 = 0i64;
        let mut l16: i64 = 0i64;
        let mut l17: i64 = 0i64;
        let mut l18: i64 = 0i64;
        let mut l19: i32 = 0i32;
        let mut l20: i64 = 0i64;
        let mut l21: i64 = 0i64;
        let mut l22: i64 = 0i64;
        let mut l23: i64 = 0i64;
        let mut l24: i32 = 0i32;
        let mut l25: i64 = 0i64;
        let mut l26: i64 = 0i64;
        let mut l27: i32 = 0i32;
        let mut l28: i32 = 0i32;
        let mut l29: i64 = 0i64;
        let mut l30: i32 = 0i32;
        let mut l31: i32 = 0i32;
        let mut l32: i64 = 0i64;
        let mut l33: i32 = 0i32;
        let mut l34: i32 = 0i32;
        let mut l35: i64 = 0i64;
        let mut l36: i64 = 0i64;
        let mut l37: i32 = 0i32;
        let mut l38: i32 = 0i32;
        let mut l39: i32 = 0i32;
        let mut l40: i64 = 0i64;
        let mut l41: i32 = 0i32;
        let mut l42: i32 = 0i32;
        let mut l43: i32 = 0i32;
        let mut l44: i64 = 0i64;
        let mut l45: i64 = 0i64;
        let mut l46: i64 = 0i64;
        let mut l47: i64 = 0i64;
        let mut l48: i64 = 0i64;
        let mut l49: i64 = 0i64;
        let mut l50: i32 = 0i32;
        let mut l51: i32 = 0i32;
        let mut l52: i64 = 0i64;
        let mut l53: i64 = 0i64;
        let mut l54: i64 = 0i64;
        let mut l55: i32 = 0i32;
        let mut l56: i64 = 0i64;
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
        l2 = s_i64_0;
        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
        'blk_1: {
            if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
        l3 = s_i32_0;
        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
        l4 = s_i64_0;
        'blk_2: {
            if ops::i32_eq(l3, 517i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_3: {
                    if ops::i32_eq(l3, 518i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_4: {
                            if ops::i32_eq(l3, 2451i32) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_5: {
                                    if ops::i32_eq(l3, 2452i32) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        'blk_6: {
                                            if ops::i32_eq(l3, 2454i32) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_0 = ops::i32_eq(l3, 2455i32);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        'blk_7: {
            if s_i32_0 != 0 {
                l5 = l4;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l5));
            } else {
            }
        }
        'blk_8: {
            if ops::i32_eq(l3, 6i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
                l6 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
                'blk_9: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i64_0 = ops::i64_load(vm, 0, l6, 16u32)?;
                l7 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l7));
            } else {
            }
        }
        'blk_10: {
            if ops::i32_eq(l3, 203i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l2, host)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                'blk_11: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                l9 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l9));
            } else {
            }
        }
        'blk_12: {
            if ops::i32_eq(l3, 2578i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l10 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
                l11 = s_i64_0;
                'blk_13: {
                    'blk_14: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_13;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l11, host)?;
                        l11 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_15: {
                            if ops::i64_ge_u(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_16: {
                            if ops::i32_eq(s_i32_0, 2579i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l11, 1i64, host)?;
                                l12 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l12));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l11, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l11 = s_i64_0;
                            }
                        }
                        continue 'blk_14;
                        break 'blk_14;
                    }
                }
                l13 = l11;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l13));
            } else {
            }
        }
        'blk_17: {
            if ops::i32_eq(l3, 2215i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
                l14 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l14, 0u32)?;
                l15 = s_i64_0;
                s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
                l16 = s_i64_0;
                l17 = 0i64;
                'blk_18: {
                    'blk_19: loop {
                        vm.deduct_1(host)?;
                        'blk_20: {
                            if ops::i64_lt_u(l17, l15) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l16, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_18;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l16, host)?;
                        l16 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l17, 1i64, host)?;
                        l17 = s_i64_0;
                        continue 'blk_19;
                        break 'blk_19;
                    }
                }
                l18 = 0i64;
                'blk_21: {
                    'blk_22: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(ops::i64_lt_u(l18, l15)) != 0 {
                            break 'blk_21;
                        }
                        'blk_23: {
                            if ops::i64_gt_u(l18, 0i64) != 0 {
                                s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 11usize, l0, l16, 312i32, host)?;
                                l16 = s_i64_0;
                            } else {
                            }
                        }
                        vm.enter_call()?;
                        let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l16, host);
                        vm.exit_call();
                        s_i64_0 = __call_res?;
                        l16 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l18, 1i64, host)?;
                        l18 = s_i64_0;
                        continue 'blk_22;
                        break 'blk_22;
                    }
                }
                let __t0 = l0;
                let __t1 = l16;
                let __t2 = 2216i32;
                return dispatch.tail_step_p_i32_i64_i32_ret_i64(c_map, 11usize, __t0, __t1, __t2);
            } else {
            }
        }
        'blk_24: {
            if ops::i32_eq(l3, 2219i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                l19 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
                l20 = s_i64_0;
                'blk_25: {
                    'blk_26: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_25;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l20, host)?;
                        l20 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_27: {
                            if ops::i64_ge_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l20, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_28: {
                            if ops::i32_eq(s_i32_0, 2220i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l20, 1i64, host)?;
                                l21 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l21));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l20, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l20 = s_i64_0;
                            }
                        }
                        continue 'blk_26;
                        break 'blk_26;
                    }
                }
                l22 = l20;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l22));
            } else {
            }
        }
        'blk_29: {
            if ops::i32_eq(l3, 2547i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l23 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l23, host)?;
                l24 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l24, 8u32)?;
                l25 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l25));
            } else {
            }
        }
        'blk_30: {
            if ops::i32_eq(l3, 2548i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l26 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l26, host)?;
                l27 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
                let __t3 = l0;
                let __t4 = s_i64_1;
                l0 = __t3;
                l1 = __t4;
                continue 'self_tail;
            } else {
            }
        }
        'blk_31: {
            if ops::i32_eq(l3, 2580i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l28 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l28, 8u32)?;
                let __t5 = l0;
                let __t6 = s_i64_1;
                l0 = __t5;
                l1 = __t6;
                continue 'self_tail;
            } else {
            }
        }
        'blk_32: {
            if ops::i32_eq(l3, 2202i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l29 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_33: {
                    if ops::i64_lt_u(l29, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l29, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_34: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l29, 1i64, host)?;
                        l29 = s_i64_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l29, host)?;
                        l30 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l30, 8u32)?;
                        l29 = s_i64_0;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l29, host)?;
                l31 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
                l32 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l32));
            } else {
            }
        }
        'blk_35: {
            if ops::i32_eq(l3, 2198i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l33 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l34 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l34, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                l35 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_36: {
                    if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l35, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_37: {
                    if s_i32_0 != 0 {
                        vm.deduct_1(host)?;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l35, 1i64, host)?;
                        l36 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l36));
                    } else {
                        vm.deduct_1(host)?;
                        let __t7 = l0;
                        let __t8 = l35;
                        l0 = __t7;
                        l1 = __t8;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        'blk_38: {
            if ops::i32_eq(l3, 2199i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l4, host)?;
                l37 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                l38 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l38, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l39 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l39, 8u32)?;
                let __t9 = l0;
                let __t10 = s_i64_1;
                l0 = __t9;
                l1 = __t10;
                continue 'self_tail;
            } else {
            }
        }
        'blk_39: {
            if ops::i32_eq(l3, 2201i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                vm.deduct_1(host)?;
                l40 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_40: {
                    if ops::i64_lt_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l40, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_41: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l40, 1i64, host)?;
                        l40 = s_i64_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l40, host)?;
                        l41 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
                        l40 = s_i64_0;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l40, host)?;
                l42 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
                let __t11 = l0;
                let __t12 = s_i64_1;
                l0 = __t11;
                l1 = __t12;
                continue 'self_tail;
            } else {
            }
        }
        vm.deduct_1(host)?;
        'blk_42: {
            if ops::i32_eq(l3, 2203i32) != 0 {
                let __t13 = l0;
                let __t14 = l2;
                return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 15usize, __t13, __t14);
            } else {
            }
        }
        'blk_43: {
            if ops::i32_eq(l3, 2211i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                l43 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                l44 = s_i64_0;
                'blk_44: {
                    'blk_45: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_44;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l44, host)?;
                        l44 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_46: {
                            if ops::i64_ge_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l44, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_47: {
                            if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l44, 1i64, host)?;
                                l45 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l45));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l44, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l44 = s_i64_0;
                            }
                        }
                        continue 'blk_45;
                        break 'blk_45;
                    }
                }
                l46 = l44;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l46));
            } else {
            }
        }
        'blk_48: {
            if ops::i32_eq(l3, 2213i32) != 0 {
                l47 = l4;
                'blk_49: {
                    'blk_50: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_49;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l47, host)?;
                        l47 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_51: {
                            if ops::i64_ge_u(l47, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l47, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_52: {
                            if ops::i32_eq(s_i32_0, 2214i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l47, 1i64, host)?;
                                l48 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l48));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l47, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l47 = s_i64_0;
                            }
                        }
                        continue 'blk_50;
                        break 'blk_50;
                    }
                }
                l49 = l47;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l49));
            } else {
            }
        }
        'blk_53: {
            if ops::i32_eq(l3, 2448i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t15 = l0;
                let __t16 = s_i64_1;
                l0 = __t15;
                l1 = __t16;
                continue 'self_tail;
            } else {
            }
        }
        'blk_54: {
            if ops::i32_eq(l3, 2449i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t17 = l0;
                let __t18 = s_i64_1;
                l0 = __t17;
                l1 = __t18;
                continue 'self_tail;
            } else {
            }
        }
        'blk_55: {
            if ops::i32_eq(l3, 2450i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l50 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l50, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l51 = s_i32_0;
                s_i64_2 = ops::i64_load(vm, 0, l51, 8u32)?;
                vm.enter_call()?;
                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t19 = l0;
                let __t20 = s_i64_1;
                l0 = __t19;
                l1 = __t20;
                continue 'self_tail;
            } else {
            }
        }
        'blk_56: {
            if ops::i32_eq(l3, 2453i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l52 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_57: {
                    if ops::i64_lt_u(l52, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l52, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_58: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l52, 1i64, host)?;
                        l53 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l53));
                    } else {
                        let __t21 = l0;
                        let __t22 = l52;
                        l0 = __t21;
                        l1 = __t22;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        'blk_59: {
            if ops::i32_eq(l3, 2541i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = ops::i32_eq(l3, 2542i32);
            }
        }
        'blk_60: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l54 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l54, host)?;
                l55 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l55, 8u32)?;
                l56 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l56));
            } else {
            }
        }
        'blk_61: {
            if ops::i32_eq(l3, 2517i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_62: {
                    if ops::i32_eq(l3, 2524i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_63: {
                            if ops::i32_ge_u(l3, 2529i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l3, 2532i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_64: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_65: {
                                    if ops::i32_eq(l3, 2543i32) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = ops::i32_eq(l3, 2585i32);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        'blk_66: {
            if s_i32_0 != 0 {
                let __t23 = l0;
                let __t24 = l4;
                l0 = __t23;
                l1 = __t24;
                continue 'self_tail;
            } else {
            }
        }
        'blk_67: {
            if ops::i32_ge_u(l3, 2512i32) != 0 {
                s_i32_0 = ops::i32_le_u(l3, 2516i32);
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_68: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_69: {
                    if ops::i32_ge_u(l3, 2518i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l3, 2523i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_70: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_71: {
                            if ops::i32_ge_u(l3, 2525i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l3, 2528i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_72: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_73: {
                                    if ops::i32_ge_u(l3, 2533i32) != 0 {
                                        s_i32_0 = ops::i32_le_u(l3, 2540i32);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_74: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        'blk_75: {
                                            if ops::i32_eq(l3, 2544i32) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                'blk_76: {
                                                    if ops::i32_eq(l3, 2546i32) != 0 {
                                                        s_i32_0 = 1i32;
                                                    } else {
                                                        'blk_77: {
                                                            if ops::i32_ge_u(l3, 2581i32) != 0 {
                                                                s_i32_0 = ops::i32_le_u(l3, 2583i32);
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        'blk_78: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t25 = l0;
                let __t26 = s_i64_1;
                l0 = __t25;
                l1 = __t26;
                continue 'self_tail;
            } else {
            }
        }
        'blk_79: {
            if ops::i32_eq(l3, 2545i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = ops::i32_eq(l3, 2584i32);
            }
        }
        'blk_80: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_ec74ceeb9093(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t27 = l0;
                let __t28 = s_i64_1;
                l0 = __t27;
                l1 = __t28;
                continue 'self_tail;
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_ec74ceeb9093(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_ec74ceeb9093_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e0e0478da93c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l1, 2203i32, host)?;
    l2 = s_i64_0;
    l3 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l4 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l4, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 2i64, host)?;
                    l2 = s_i64_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l4, 2203i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                            l3 = s_i64_0;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l4, 2204i32) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                    l3 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                    l2 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l5 = l2;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_0c9da71476d6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l3 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    l4 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    l6 = l7;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 2194i32) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            l8 = s_i32_0;
            l3 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
            l6 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
            l2 = s_i64_0;
        } else {
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 8usize, l0, l2, 316i32, host)?;
            l2 = s_i64_0;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 4i64, host)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l10)) != 0 {
                break 'blk_3;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_5: {
                if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 2195i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    l12 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l12, host)?;
                    l13 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
                    l2 = s_i64_0;
                    l14 = 0i32;
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i32_eqz(l14)) != 0 {
                                break 'blk_7;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l2, host)?;
                            l2 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_9: {
                                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            'blk_10: {
                                if ops::i32_eq(s_i32_0, 2196i32) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                    l2 = s_i64_0;
                                    l14 = 1i32;
                                } else {
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 8usize, l0, l2, 2197i32, host)?;
                                    l2 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l2, host)?;
                                    l15 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l15, 8u32)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                                    l2 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l17 = s_i32_0;
                                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                                    l16 = l17;
                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                    'blk_11: {
                                        if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                            s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                            l2 = s_i64_0;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l2, host)?;
                                            l18 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                                            l16 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
                                            l2 = s_i64_0;
                                        }
                                    }
                                    l19 = l12;
                                    l20 = l13;
                                    s_i32_1 = ops::i32_load(vm, 0, l15, 0u32)?;
                                    l21 = s_i32_1;
                                    l22 = l16;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l23 = s_i32_1;
                                    ops::i32_store(vm, 0, l23, 0u32, l19)?;
                                    ops::i32_store(vm, 0, l23, 4u32, l20)?;
                                    ops::i32_store(vm, 0, l23, 8u32, l21)?;
                                    ops::i32_store(vm, 0, l23, 12u32, l22)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, l23, host)?;
                                }
                            }
                            continue 'blk_8;
                            break 'blk_8;
                        }
                    }
                } else {
                    l10 = 1i32;
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l24 = l3;
    l25 = l4;
    l26 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l9, host)?;
    l27 = s_i32_0;
    l28 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l29 = s_i32_0;
    ops::i32_store8(vm, 0, l29, 0u32, l24)?;
    ops::i32_store(vm, 0, l29, 4u32, l25)?;
    ops::i32_store(vm, 0, l29, 8u32, l26)?;
    ops::i32_store(vm, 0, l29, 12u32, l27)?;
    ops::i64_store(vm, 0, l29, 16u32, l28)?;
    l30 = l29;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_a33e0fe109a3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l1, 2192i32, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 16u32)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l7 = s_i32_0;
    l8 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l8)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
            l4 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l9 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l9, 2193i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                    l8 = 1i32;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l9, 2217i32) != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                            l10 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l10, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                            l11 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l11, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                            l12 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
                            l4 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                            l13 = s_i32_0;
                            l14 = 0i32;
                            'blk_6: {
                                'blk_7: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i32_eqz(l14)) != 0 {
                                        break 'blk_6;
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                                    l4 = s_i64_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                    'blk_8: {
                                        if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                    'blk_9: {
                                        if ops::i32_eq(s_i32_0, 2218i32) != 0 {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                            l4 = s_i64_0;
                                            l14 = 1i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l4, host)?;
                                            l15 = s_i32_0;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                                            l16 = s_i32_1;
                                            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                                            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                                            l17 = l16;
                                            s_i32_1 = ops::i32_load(vm, 0, l15, 0u32)?;
                                            l18 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 8i32, host)?;
                                            l19 = s_i32_1;
                                            ops::i32_store(vm, 0, l19, 0u32, l17)?;
                                            ops::i32_store(vm, 0, l19, 4u32, l18)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l13, l19, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
                                            l4 = s_i64_0;
                                        }
                                    }
                                    continue 'blk_7;
                                    break 'blk_7;
                                }
                            }
                            s_i32_1 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                            l20 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l11, 0u32)?;
                            l21 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l12, 0u32)?;
                            l22 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l13, host)?;
                            l23 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                            l24 = s_i32_1;
                            ops::i32_store8(vm, 0, l24, 0u32, l20)?;
                            ops::i32_store(vm, 0, l24, 4u32, l21)?;
                            ops::i32_store(vm, 0, l24, 8u32, l22)?;
                            ops::i32_store(vm, 0, l24, 12u32, l23)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l5, l24, host)?;
                        } else {
                            'blk_10: {
                                if ops::i32_eq(l9, 2199i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l9, 2200i32);
                                }
                            }
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l25 = ops::i32_eq(l9, 2200i32);
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                                    l26 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l26, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                    l27 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                                    l28 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l28, 8u32)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 15usize, l0, s_i64_1, host)?;
                                    l4 = s_i64_0;
                                    l29 = l25;
                                    s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                                    l30 = s_i32_1;
                                    s_i32_1 = ops::i32_load(vm, 0, l27, 0u32)?;
                                    l31 = s_i32_1;
                                    s_i32_1 = ops::i32_load(vm, 0, l28, 0u32)?;
                                    l32 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 16usize, host)?;
                                    l33 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 20i32, host)?;
                                    l34 = s_i32_1;
                                    ops::i32_store8(vm, 0, l34, 0u32, l29)?;
                                    ops::i32_store(vm, 0, l34, 4u32, l30)?;
                                    ops::i32_store(vm, 0, l34, 8u32, l31)?;
                                    ops::i32_store(vm, 0, l34, 12u32, l32)?;
                                    ops::i32_store(vm, 0, l34, 16u32, l33)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l6, l34, host)?;
                                } else {
                                    'blk_12: {
                                        if ops::i32_eq(l9, 2203i32) != 0 {
                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                                            l35 = s_i32_0;
                                            s_i64_1 = ops::i64_load(vm, 0, l35, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                                            l36 = s_i32_0;
                                            s_i64_1 = ops::i64_load(vm, 0, l36, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                            l37 = s_i32_0;
                                            s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                                            l38 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l38, 8u32)?;
                                            l39 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                            l40 = s_i32_0;
                                            l41 = 0i32;
                                            'blk_13: {
                                                'blk_14: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_eqz(ops::i32_eqz(l41)) != 0 {
                                                        break 'blk_13;
                                                    }
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l39, host)?;
                                                    l39 = s_i64_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                                    'blk_15: {
                                                        if ops::i64_lt_u(l39, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l39, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                            s_i32_0 = ops::i32_eq(s_i32_0, 2205i32);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l39, 1i64, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                                            l42 = s_i32_0;
                                                            s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                                                            l43 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
                                                            l44 = s_i32_1;
                                                            s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                                                            l45 = s_i32_1;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 8i32, host)?;
                                                            l46 = s_i32_1;
                                                            ops::i32_store(vm, 0, l46, 0u32, l44)?;
                                                            ops::i32_store(vm, 0, l46, 4u32, l45)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l40, l46, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                                                            l39 = s_i64_0;
                                                        } else {
                                                            l41 = 1i32;
                                                        }
                                                    }
                                                    continue 'blk_14;
                                                    break 'blk_14;
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l0, l39, host)?;
                                            l47 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l47, 8u32)?;
                                            l4 = s_i64_0;
                                            s_i32_1 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
                                            l48 = s_i32_1;
                                            s_i32_1 = ops::i32_load(vm, 0, l36, 0u32)?;
                                            l49 = s_i32_1;
                                            s_i32_1 = ops::i32_load(vm, 0, l37, 0u32)?;
                                            l50 = s_i32_1;
                                            s_i32_1 = ops::i32_load(vm, 0, l38, 0u32)?;
                                            l51 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l40, host)?;
                                            l52 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                                            l53 = s_i32_1;
                                            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                                            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                                            l54 = l53;
                                            s_i32_1 = ops::i32_load(vm, 0, l47, 0u32)?;
                                            l55 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 28i32, host)?;
                                            l56 = s_i32_1;
                                            ops::i32_store8(vm, 0, l56, 0u32, l48)?;
                                            ops::i32_store(vm, 0, l56, 4u32, l49)?;
                                            ops::i32_store(vm, 0, l56, 8u32, l50)?;
                                            ops::i32_store(vm, 0, l56, 12u32, l51)?;
                                            ops::i32_store(vm, 0, l56, 16u32, l52)?;
                                            ops::i32_store(vm, 0, l56, 20u32, l54)?;
                                            ops::i32_store(vm, 0, l56, 24u32, l55)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l7, l56, host)?;
                                        } else {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l57 = 0i32;
    l58 = l1;
    l59 = l4;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l60 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l62 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    l63 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l5, host)?;
    l64 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
    l66 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    l68 = l67;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l69 = s_i32_0;
    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
    l70 = l69;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l6, host)?;
    l71 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l7, host)?;
    l72 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 64i32, host)?;
    l73 = s_i32_0;
    ops::i32_store8(vm, 0, l73, 0u32, l57)?;
    ops::i64_store(vm, 0, l73, 8u32, l58)?;
    ops::i64_store(vm, 0, l73, 16u32, l59)?;
    ops::i32_store8(vm, 0, l73, 24u32, l60)?;
    ops::i32_store(vm, 0, l73, 28u32, l61)?;
    ops::i32_store(vm, 0, l73, 32u32, l62)?;
    ops::i32_store(vm, 0, l73, 36u32, l63)?;
    ops::i32_store(vm, 0, l73, 40u32, l64)?;
    ops::i32_store(vm, 0, l73, 44u32, l66)?;
    ops::i32_store(vm, 0, l73, 48u32, l68)?;
    ops::i32_store(vm, 0, l73, 52u32, l70)?;
    ops::i32_store(vm, 0, l73, 56u32, l71)?;
    ops::i32_store(vm, 0, l73, 60u32, l72)?;
    l74 = l73;
    l75 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, l74)?;
    ops::i64_store(vm, 0, l76, 8u32, l75)?;
    l77 = l76;
    return Ok(l77);
    }

    #[inline(never)]
    pub fn f_0b1bc25a5822(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l1, 2221i32, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 16u32)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l10)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
            l4 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l11 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l11, 2222i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                    l10 = 1i32;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l11, 2223i32) != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                            l12 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l12, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                            l13 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l13, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                            l14 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l14, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                            l15 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l15, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                            l16 = s_i32_0;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                            l17 = s_i32_1;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                            l18 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l14, 0u32)?;
                            l19 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l16, 0u32)?;
                            l20 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l15, 0u32)?;
                            l21 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                            l22 = s_i32_1;
                            ops::i32_store8(vm, 0, l22, 0u32, l17)?;
                            ops::i32_store8(vm, 0, l22, 1u32, l18)?;
                            ops::i32_store(vm, 0, l22, 4u32, l19)?;
                            ops::i32_store(vm, 0, l22, 8u32, l20)?;
                            ops::i32_store(vm, 0, l22, 12u32, l21)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l6, l22, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l16, 8u32)?;
                            l4 = s_i64_0;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l11, 2224i32) != 0 {
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                                    l23 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l23, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                                    l24 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l24, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                    l25 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l25, 8u32)?;
                                    l4 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                    l26 = s_i32_0;
                                    l27 = 0i32;
                                    'blk_7: {
                                        'blk_8: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i32_eqz(l27)) != 0 {
                                                break 'blk_7;
                                            }
                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                                            l4 = s_i64_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                            'blk_9: {
                                                if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                            'blk_10: {
                                                if ops::i32_eq(s_i32_0, 2225i32) != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                                    l4 = s_i64_0;
                                                    l27 = 1i32;
                                                } else {
                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l4, 2226i32, host)?;
                                                    l4 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l4, host)?;
                                                    l28 = s_i32_0;
                                                    s_i64_1 = ops::i64_load(vm, 0, l28, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                                    l29 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l29, 0u32)?;
                                                    l30 = s_i32_1;
                                                    s_i32_1 = ops::i32_load(vm, 0, l28, 0u32)?;
                                                    l31 = s_i32_1;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 8i32, host)?;
                                                    l32 = s_i32_1;
                                                    ops::i32_store(vm, 0, l32, 0u32, l30)?;
                                                    ops::i32_store(vm, 0, l32, 4u32, l31)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l26, l32, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
                                                    l4 = s_i64_0;
                                                }
                                            }
                                            continue 'blk_8;
                                            break 'blk_8;
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                                    'blk_11: {
                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i32_1 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                                    l33 = s_i32_1;
                                    s_i32_1 = ops::i32_load(vm, 0, l24, 0u32)?;
                                    l34 = s_i32_1;
                                    s_i32_1 = ops::i32_load(vm, 0, l25, 0u32)?;
                                    l35 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l26, host)?;
                                    l36 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                                    l37 = s_i32_1;
                                    ops::i32_store8(vm, 0, l37, 0u32, l33)?;
                                    ops::i32_store(vm, 0, l37, 4u32, l34)?;
                                    ops::i32_store(vm, 0, l37, 8u32, l35)?;
                                    ops::i32_store(vm, 0, l37, 12u32, l36)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l5, l37, host)?;
                                } else {
                                    'blk_12: {
                                        if ops::i32_eq(l11, 2230i32) != 0 {
                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                                            l38 = s_i32_0;
                                            s_i64_1 = ops::i64_load(vm, 0, l38, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                                            l39 = s_i32_0;
                                            s_i64_1 = ops::i64_load(vm, 0, l39, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                            l40 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l40, 8u32)?;
                                            l4 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                            l41 = s_i32_0;
                                            l42 = 0i32;
                                            'blk_13: {
                                                'blk_14: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_eqz(ops::i32_eqz(l42)) != 0 {
                                                        break 'blk_13;
                                                    }
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                                                    l4 = s_i64_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                                    'blk_15: {
                                                        if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            return Err(WasmTrap::Unreachable);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                    'blk_16: {
                                                        if ops::i32_eq(s_i32_0, 2231i32) != 0 {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                                            l4 = s_i64_0;
                                                            l42 = 1i32;
                                                        } else {
                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l4, 2232i32, host)?;
                                                            l4 = s_i64_0;
                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                                                            l4 = s_i64_0;
                                                            l43 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 0i32, host)?;
                                                            l44 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                                            'blk_17: {
                                                                if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_18: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                                                    l4 = s_i64_0;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l4, host)?;
                                                                    l45 = s_i32_0;
                                                                    l43 = 1i32;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                                                                    l44 = s_i32_0;
                                                                    s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
                                                                    l4 = s_i64_0;
                                                                }
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l4, host)?;
                                                            l46 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l46, 0u32)?;
                                                            l47 = s_i32_1;
                                                            l48 = l43;
                                                            l49 = l44;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                                            l50 = s_i32_1;
                                                            ops::i32_store(vm, 0, l50, 0u32, l47)?;
                                                            ops::i32_store8(vm, 0, l50, 4u32, l48)?;
                                                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l41, l50, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l46, 8u32)?;
                                                            l4 = s_i64_0;
                                                        }
                                                    }
                                                    continue 'blk_14;
                                                    break 'blk_14;
                                                }
                                            }
                                            s_i32_1 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                                            l51 = s_i32_1;
                                            s_i32_1 = ops::i32_load(vm, 0, l39, 0u32)?;
                                            l52 = s_i32_1;
                                            s_i32_1 = ops::i32_load(vm, 0, l40, 0u32)?;
                                            l53 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l41, host)?;
                                            l54 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                                            l55 = s_i32_1;
                                            ops::i32_store8(vm, 0, l55, 0u32, l51)?;
                                            ops::i32_store(vm, 0, l55, 4u32, l52)?;
                                            ops::i32_store(vm, 0, l55, 8u32, l53)?;
                                            ops::i32_store(vm, 0, l55, 12u32, l54)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l7, l55, host)?;
                                        } else {
                                            'blk_19: {
                                                if ops::i32_eq(l11, 2199i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_eq(l11, 2200i32);
                                                }
                                            }
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    l56 = ops::i32_eq(l11, 2200i32);
                                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                                                    l57 = s_i32_0;
                                                    s_i64_1 = ops::i64_load(vm, 0, l57, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                                                    l58 = s_i32_0;
                                                    s_i64_1 = ops::i64_load(vm, 0, l58, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                                    l59 = s_i32_0;
                                                    s_i64_1 = ops::i64_load(vm, 0, l59, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l0, s_i64_1, host)?;
                                                    l60 = s_i32_0;
                                                    l61 = l56;
                                                    s_i32_1 = ops::i32_load(vm, 0, l57, 0u32)?;
                                                    l62 = s_i32_1;
                                                    s_i32_1 = ops::i32_load(vm, 0, l58, 0u32)?;
                                                    l63 = s_i32_1;
                                                    s_i32_1 = ops::i32_load(vm, 0, l59, 0u32)?;
                                                    l64 = s_i32_1;
                                                    s_i32_1 = ops::i32_load(vm, 0, l60, 0u32)?;
                                                    l65 = s_i32_1;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 20i32, host)?;
                                                    l66 = s_i32_1;
                                                    ops::i32_store8(vm, 0, l66, 0u32, l61)?;
                                                    ops::i32_store(vm, 0, l66, 4u32, l62)?;
                                                    ops::i32_store(vm, 0, l66, 8u32, l63)?;
                                                    ops::i32_store(vm, 0, l66, 12u32, l64)?;
                                                    ops::i32_store(vm, 0, l66, 16u32, l65)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l8, l66, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l60, 8u32)?;
                                                    l4 = s_i64_0;
                                                } else {
                                                    'blk_21: {
                                                        if ops::i32_eq(l11, 2203i32) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l0, l4, host)?;
                                                            l67 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l67, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l9, s_i32_1, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l67, 8u32)?;
                                                            l4 = s_i64_0;
                                                        } else {
                                                            return Err(WasmTrap::Unreachable);
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l68 = 1i32;
    l69 = l1;
    l70 = l4;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l71 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l72 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l73 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    l74 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
    l76 = l75;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l5, host)?;
    l77 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l6, host)?;
    l78 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l7, host)?;
    l79 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l8, host)?;
    l80 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l9, host)?;
    l81 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 64i32, host)?;
    l82 = s_i32_0;
    ops::i32_store8(vm, 0, l82, 0u32, l68)?;
    ops::i64_store(vm, 0, l82, 8u32, l69)?;
    ops::i64_store(vm, 0, l82, 16u32, l70)?;
    ops::i32_store8(vm, 0, l82, 24u32, l71)?;
    ops::i32_store(vm, 0, l82, 28u32, l72)?;
    ops::i32_store(vm, 0, l82, 32u32, l73)?;
    ops::i32_store(vm, 0, l82, 36u32, l74)?;
    ops::i32_store(vm, 0, l82, 40u32, l76)?;
    ops::i32_store(vm, 0, l82, 44u32, l77)?;
    ops::i32_store(vm, 0, l82, 48u32, l78)?;
    ops::i32_store(vm, 0, l82, 52u32, l79)?;
    ops::i32_store(vm, 0, l82, 56u32, l80)?;
    ops::i32_store(vm, 0, l82, 60u32, l81)?;
    l83 = l82;
    l84 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l85 = s_i32_0;
    ops::i32_store(vm, 0, l85, 0u32, l83)?;
    ops::i64_store(vm, 0, l85, 8u32, l84)?;
    l86 = l85;
    return Ok(l86);
    }

    #[inline(never)]
    pub fn f_be58059b2040(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 4i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                l7 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l8 = 1i32;
                        return Ok(l8);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = 0i32;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_442f595c3b57(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        } else {
        }
    }
    l5 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l4, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    return Ok(());
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l7 = l3;
    l8 = l4;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
    l9 = s_i32_1;
    ops::i32_store8(vm, 0, l9, 0u32, l7)?;
    ops::i32_store(vm, 0, l9, 4u32, l8)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l9, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_6f431ae52eb8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l5, host)?;
    l6 = s_i32_0;
    dispatch.call_p_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l1, l2, l3, l4, l6, host)?;
    let __t0 = l0;
    let __t1 = l6;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_6f431ae52eb8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_6f431ae52eb8_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_07b48fdaec56(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        } else {
        }
    }
    l4 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l3, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    return Ok(());
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l6 = l2;
    l7 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, l6)?;
    ops::i32_store(vm, 0, l8, 4u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l8, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_73a7189cf072(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, l2);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                    l7 = s_i32_0;
                    return Ok(l7);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 25i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l8, 16u32, 8101247163372363615i64)?;
    ops::i32_store8(vm, 0, l8, 24u32, 95i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_1), host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, s_i32_1, host)?;
    l9 = s_i32_0;
    l10 = l1;
    l11 = l2;
    l12 = l9;
    l13 = l3;
    l14 = l4;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l15 = s_i32_1;
    ops::i32_store8(vm, 0, l15, 0u32, l10)?;
    ops::i32_store(vm, 0, l15, 4u32, l11)?;
    ops::i32_store(vm, 0, l15, 8u32, l12)?;
    ops::i32_store(vm, 0, l15, 12u32, l13)?;
    ops::i32_store(vm, 0, l15, 16u32, l14)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l15, host)?;
    l16 = l9;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_84f13683107c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, l2);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l8 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                        l9 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l10 = s_i32_0;
                        ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                        ops::i32_store(vm, 0, l10, 4u32, l9)?;
                        l11 = l10;
                        return Ok(l11);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l15 = s_i32_0;
    ops::i32_store8(vm, 0, l15, 0u32, l12)?;
    ops::i32_store(vm, 0, l15, 4u32, l14)?;
    l16 = l15;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_c0b1d2e9eb84(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = ops::i64_extend_i32_u(l2);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 0i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l7)?;
            ops::i32_store(vm, 0, l9, 12u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, l3, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l12)?;
            ops::i32_store8(vm, 0, l16, 4u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i32_store(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 2i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, l3, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l19)?;
            ops::i32_store8(vm, 0, l23, 4u32, l20)?;
            ops::i32_store(vm, 0, l23, 8u32, l21)?;
            ops::i32_store(vm, 0, l23, 12u32, l22)?;
            l24 = l23;
            return Ok(l24);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 3i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, l3, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 12u32)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l26)?;
            ops::i32_store8(vm, 0, l30, 4u32, l27)?;
            ops::i32_store(vm, 0, l30, 8u32, l28)?;
            ops::i32_store(vm, 0, l30, 12u32, l29)?;
            l31 = l30;
            return Ok(l31);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_81a1fc06e07d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l6, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
    l11 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(l9, s_i32_1) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, l11, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, ops::i64_extend_i32_u(l9), host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_3 = ops::i32_load(vm, 0, l10, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l4, l3, l12, s_i32_3, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l6, l7, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
            let __t0 = l0;
            let __t1 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_void(c_map, 2usize, __t0, __t1);
        } else {
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l6, l7, l12, l11, host)?;
            let __t2 = l0;
            let __t3 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_void(c_map, 2usize, __t2, __t3);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_81a1fc06e07d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_81a1fc06e07d_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_aa8df30830fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 0i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1425i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1426i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 2i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1424i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 3i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 203i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 4i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 208i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 5i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 207i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 6i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 210i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 7i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 209i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 8i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2673i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, l5, l3, l4, 1i32, 8589980642i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 9i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2673i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, l5, l3, l4, 2i32, 8589980643i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 10i32, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2673i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, l5, l3, l4, 3i32, 8589982082i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 11i32, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2673i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, l5, l3, l4, 4i32, 8589982083i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 12i32, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2673i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, l5, l3, l4, 0i32, 8589980641i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 13i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 14i32, host)?;
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2576i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2673i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, l5, l3, l4, 0i32, 8589980641i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 15i32, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 203i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 16i32, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 17i32, host)?;
        }
    }
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 16i32, host)?;
            s_i32_0 = l0;
            'blk_19: {
                if s_i32_1 != 0 {
                    s_i32_1 = 2576i32;
                } else {
                    s_i32_1 = 2577i32;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            s_i32_8 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_8, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_aa8df30830fe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 18i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2672i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 310i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 262i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 275i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 263i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l10 = s_i32_0;
            l11 = 0i64;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l11, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_21;
                    }
                    'blk_23: {
                        if ops::i64_gt_u(l11, 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 312i32, host)?;
                        } else {
                        }
                    }
                    s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l10, l11, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_aa8df30830fe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l11, 1i64, host)?;
                    l11 = s_i64_0;
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 311i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 19i32, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2672i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 310i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 262i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 275i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 263i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1424i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 312i32, host)?;
            vm.deduct_1(host)?;
            s_i32_8 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_8, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_aa8df30830fe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 311i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 20i32, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, host)?;
            l12 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2672i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 310i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 262i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 275i32, host)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 263i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1424i32, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 0i32, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_aa8df30830fe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l12, host);
                    vm.exit_call();
                    __call_res?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 203i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 311i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l9, 21i32, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l9, 24i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2673i32, host)?;
            vm.deduct_1(host)?;
            s_i32_6 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l9, 21i32, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l6, l7, s_i32_6, s_i32_7, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_ec29e509ed1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 3i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 203i32, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 4i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 208i32, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 5i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 207i32, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 6i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 210i32, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 7i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 209i32, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 8i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 9i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 12i32, host)?;
                }
            }
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 8i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 9i32, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 2i32;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 8i32, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589980642i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 9i32, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980643i64;
                        } else {
                            s_i64_0 = 8589980641i64;
                        }
                    }
                }
            }
            l11 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, l5, l3, l4, l10, l11, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 209i32, 0i64, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 209i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 10i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, l5, l3, l4, 3i32, 8589982082i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2578i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 207i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2579i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 11i32, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, l5, l3, l4, 4i32, 8589982083i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, l5, l3, l4, 3i32, 8589982082i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2578i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 207i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2579i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2220i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, l5, l3, l4, 3i32, 8589982082i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2578i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 207i32, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 207i32, 1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2579i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2220i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 13i32, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 14i32, host)?;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2578i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2673i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, l5, l3, l4, 0i32, 8589980641i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2579i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 15i32, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 203i32, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 16i32, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2578i32, host)?;
            vm.deduct_1(host)?;
            s_i32_8 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_8, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2579i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 18i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l12 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l13 = 0i64;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_21;
                    }
                    'blk_23: {
                        if ops::i64_gt_u(l13, 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                        } else {
                        }
                    }
                    s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l12, l13, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_ec29e509ed1f(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l13, 1i64, host)?;
                    l13 = s_i64_0;
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 19i32, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
            s_i32_8 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_8, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_ec29e509ed1f(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 20i32, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, 0i64, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 203i32, 0i64, host)?;
                } else {
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_ec29e509ed1f(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l14, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 203i32, 0i64, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 21i32, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 16u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            'blk_28: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2219i32, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l6, l7, 0i32, s_i32_7, host)?;
            l17 = l16;
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l19 = s_i32_0;
            l20 = 0i32;
            'blk_29: {
                'blk_30: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l20, l19) != 0 {
                        break 'blk_29;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
                    l21 = s_i32_0;
                    'blk_31: {
                        vm.enter_call()?;
                        let __call_res = Self::f_ec29e509ed1f(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l21, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l20 = ops::i32_add(l20, 1i32);
                    continue 'blk_30;
                    break 'blk_30;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 22i32, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l22 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2219i32, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l6, l7, 1i32, s_i32_7, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l22, 16u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l25 = s_i32_0;
            l26 = 0i32;
            'blk_33: {
                'blk_34: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l26, l25) != 0 {
                        break 'blk_33;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l24, ops::i32_mul(l26, 4i32)), 0u32)?;
                    l27 = s_i32_0;
                    'blk_35: {
                        s_i32_8 = ops::i32_load(vm, 0, l27, 4u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_ec29e509ed1f(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l26 = ops::i32_add(l26, 1i32);
                    continue 'blk_34;
                    break 'blk_34;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 23i32, host)?;
    'blk_36: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l28 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2219i32, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l6, l7, 2i32, s_i32_7, host)?;
            s_i32_8 = ops::i32_load(vm, 0, l28, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ec29e509ed1f(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 24i32, host)?;
    'blk_37: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l29 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2219i32, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l6, l7, 3i32, s_i32_7, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, 207i32, 0i64, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l29, 20u32)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
            l32 = s_i32_0;
            l33 = 0i32;
            'blk_38: {
                'blk_39: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l33, l32) != 0 {
                        break 'blk_38;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
                    l34 = s_i32_0;
                    'blk_40: {
                        vm.enter_call()?;
                        let __call_res = Self::f_ec29e509ed1f(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l34, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l33 = ops::i32_add(l33, 1i32);
                    continue 'blk_39;
                    break 'blk_39;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_0333c7af5136(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l5 = s_i32_0;
            l6 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            l7 = s_i32_0;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l7, l6, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                    l9 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l5, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l10 = 21i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l6, host)?;
                            l11 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l12 = s_i32_0;
                            ops::i32_store8(vm, 0, l12, 0u32, l10)?;
                            ops::i32_store(vm, 0, l12, 4u32, l11)?;
                            l13 = l12;
                            return Ok(l13);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 1i64, host)?;
                    l6 = s_i64_0;
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            'blk_6: {
                if ops::i32_eqz(l2) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l6 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            l14 = s_i32_0;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l14, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l14, l6, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l5, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l17 = 22i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l6, host)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l19 = s_i32_0;
                            ops::i32_store8(vm, 0, l19, 0u32, l17)?;
                            ops::i32_store(vm, 0, l19, 4u32, l18)?;
                            l20 = l19;
                            return Ok(l20);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 1i64, host)?;
                    l6 = s_i64_0;
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            l6 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
            l21 = s_i32_0;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l21, l6, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l5, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l24 = 23i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l6, host)?;
                            l25 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l26 = s_i32_0;
                            ops::i32_store8(vm, 0, l26, 0u32, l24)?;
                            ops::i32_store(vm, 0, l26, 4u32, l25)?;
                            l27 = l26;
                            return Ok(l27);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 1i64, host)?;
                    l6 = s_i64_0;
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            l6 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
            l28 = s_i32_0;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l28, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_15;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l28, l6, host)?;
                    l29 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l5, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l31 = 24i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l6, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            l34 = l33;
                            return Ok(l34);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 1i64, host)?;
                    l6 = s_i64_0;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l35 = s_i32_0;
            l36 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            l37 = s_i32_0;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l37, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_19;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l37, l36, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                    'blk_21: {
                        if ops::i32_eq(s_i32_0, l4) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l35, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            l39 = 21i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l36, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store8(vm, 0, l41, 0u32, l39)?;
                            ops::i32_store(vm, 0, l41, 4u32, l40)?;
                            l42 = l41;
                            return Ok(l42);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l36, 1i64, host)?;
                    l36 = s_i64_0;
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            'blk_23: {
                if l2 != 0 {
                    l36 = 0i64;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                    l43 = s_i32_0;
                    'blk_24: {
                        'blk_25: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_24;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l43, l36, host)?;
                            l44 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                            'blk_26: {
                                if ops::i32_eq(s_i32_0, l4) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l44, 12u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l35, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l45 = 22i32;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l36, host)?;
                                    l46 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                    l47 = s_i32_0;
                                    ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                                    ops::i32_store(vm, 0, l47, 4u32, l46)?;
                                    l48 = l47;
                                    return Ok(l48);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l36, 1i64, host)?;
                            l36 = s_i64_0;
                            continue 'blk_25;
                            break 'blk_25;
                        }
                    }
                    l36 = 0i64;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                    l49 = s_i32_0;
                    'blk_28: {
                        'blk_29: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l49, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_28;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l49, l36, host)?;
                            l50 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                            'blk_30: {
                                if ops::i32_eq(s_i32_0, l4) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l50, 12u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l35, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    l51 = 23i32;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l36, host)?;
                                    l52 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                    l53 = s_i32_0;
                                    ops::i32_store8(vm, 0, l53, 0u32, l51)?;
                                    ops::i32_store(vm, 0, l53, 4u32, l52)?;
                                    l54 = l53;
                                    return Ok(l54);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l36, 1i64, host)?;
                            l36 = s_i64_0;
                            continue 'blk_29;
                            break 'blk_29;
                        }
                    }
                    l36 = 0i64;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
                    l55 = s_i32_0;
                    'blk_32: {
                        'blk_33: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l55, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_32;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l55, l36, host)?;
                            l56 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                            'blk_34: {
                                if ops::i32_eq(s_i32_0, l4) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l56, 12u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l35, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_35: {
                                if s_i32_0 != 0 {
                                    l57 = 24i32;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l36, host)?;
                                    l58 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                    l59 = s_i32_0;
                                    ops::i32_store8(vm, 0, l59, 0u32, l57)?;
                                    ops::i32_store(vm, 0, l59, 4u32, l58)?;
                                    l60 = l59;
                                    return Ok(l60);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l36, 1i64, host)?;
                            l36 = s_i64_0;
                            continue 'blk_33;
                            break 'blk_33;
                        }
                    }
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l61 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
            l62 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
            l63 = s_i32_0;
            l64 = 0i32;
            'blk_36: {
                'blk_37: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l64, l63) != 0 {
                        break 'blk_36;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l62, ops::i32_mul(l64, 4i32)), 0u32)?;
                    l65 = s_i32_0;
                    'blk_38: {
                        s_i32_0 = ops::i32_load(vm, 0, l65, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l35, host)?;
                        'blk_39: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 3i32, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_40: {
                            if s_i32_0 != 0 {
                                'blk_41: {
                                    if ops::i32_eqz(l2) != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 0i32, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_42: {
                                    if s_i32_0 != 0 {
                                        return Err(WasmTrap::Unreachable);
                                    } else {
                                    }
                                }
                                s_i32_1 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, 21i32, s_i32_1, host)?;
                                l66 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
                                l67 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l68 = s_i32_0;
                                ops::i32_store8(vm, 0, l68, 0u32, l66)?;
                                ops::i32_store(vm, 0, l68, 4u32, l67)?;
                                l69 = l68;
                                return Ok(l69);
                            } else {
                            }
                        }
                    }
                    l64 = ops::i32_add(l64, 1i32);
                    continue 'blk_37;
                    break 'blk_37;
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_acbcc6448c86_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 15i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            let __t0 = l4;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, 16i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 20i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l6 = s_i32_0;
            l7 = l5;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l9 = s_i32_0;
            l10 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
                    l11 = s_i32_0;
                    'blk_6: {
                        'blk_7: {
                            if l2 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 17i32, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_8: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        vm.enter_call()?;
                        let __call_res = Self::f_acbcc6448c86(vm, dispatch, g_map, c_map, l0, l1, l2, l11, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l6, s_i32_1, host)?;
                    }
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            l12 = l4;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l12)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, 21i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, 22i32, host)?;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            'blk_11: {
                if ops::i32_eqz(l2) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, 22i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_3 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, l1, l2, s_i32_3, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l18)?;
            ops::i32_store(vm, 0, l22, 4u32, l19)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l23));
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_acbcc6448c86(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_acbcc6448c86_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4ebea1e04c9c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    'self_tail: loop {
        vm.deduct_1(host)?;
        let mut l3: i32 = 0i32;
        let mut l4: i32 = 0i32;
        let mut l5: i32 = 0i32;
        let mut l6: i32 = 0i32;
        let mut l7: i32 = 0i32;
        let mut l8: i32 = 0i32;
        let mut l9: i32 = 0i32;
        let mut l10: i32 = 0i32;
        let mut l11: i32 = 0i32;
        let mut l12: i32 = 0i32;
        let mut l13: i32 = 0i32;
        let mut l14: i32 = 0i32;
        let mut l15: i32 = 0i32;
        let mut l16: i32 = 0i32;
        let mut l17: i32 = 0i32;
        let mut l18: i64 = 0i64;
        let mut l19: i32 = 0i32;
        let mut l20: i32 = 0i32;
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
        l3 = s_i32_0;
        s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
        l4 = s_i32_0;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 13i32, host)?;
        'blk_1: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 14i32, host)?;
            }
        }
        'blk_2: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 13i32, host)?;
                'blk_3: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 14i32, host)?;
                    }
                }
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_4: {
            if s_i32_0 != 0 {
                l5 = 1i32;
                return Ok(l5);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 3i32, host)?;
        'blk_5: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 15i32, host)?;
            }
        }
        'blk_6: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 3i32, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 15i32, host)?;
                    }
                }
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_8: {
            if s_i32_0 != 0 {
                l6 = 1i32;
                return Ok(l6);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 19i32, host)?;
        'blk_9: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 18i32, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_10: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                l7 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                'blk_11: {
                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 2i32, host)?;
                        s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l7, 0i64, host)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_4ebea1e04c9c(vm, dispatch, g_map, c_map, l0, s_i32_1, s_i32_2, host);
                        vm.exit_call();
                        s_i32_0 = __call_res?;
                        'blk_12: {
                            if s_i32_0 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                                s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_1, 0i64, host)?;
                                s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l7, 1i64, host)?;
                                vm.enter_call()?;
                                let __call_res = Self::f_4ebea1e04c9c(vm, dispatch, g_map, c_map, l0, s_i32_1, s_i32_2, host);
                                vm.exit_call();
                                s_i32_0 = __call_res?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                l8 = s_i32_0;
                return Ok(l8);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 18i32, host)?;
        'blk_13: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 19i32, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_14: {
            if s_i32_0 != 0 {
                let __t0 = l0;
                let __t1 = l2;
                let __t2 = l1;
                l0 = __t0;
                l1 = __t1;
                l2 = __t2;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 20i32, host)?;
        'blk_15: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 18i32, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_16: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, 0i64, host)?;
                l9 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                l10 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                        'blk_18: {
                            if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 2i32, host)?;
                                s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l10, 0i64, host)?;
                                vm.enter_call()?;
                                let __call_res = Self::f_4ebea1e04c9c(vm, dispatch, g_map, c_map, l0, s_i32_1, s_i32_2, host);
                                vm.exit_call();
                                s_i32_0 = __call_res?;
                                'blk_19: {
                                    if s_i32_0 != 0 {
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 3i32, host)?;
                                        s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l10, 1i64, host)?;
                                        vm.enter_call()?;
                                        let __call_res = Self::f_4ebea1e04c9c(vm, dispatch, g_map, c_map, l0, s_i32_1, s_i32_2, host);
                                        vm.exit_call();
                                        s_i32_0 = __call_res?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        l11 = s_i32_0;
                        return Ok(l11);
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                        'blk_20: {
                            if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 2i32, host)?;
                                s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l10, 0i64, host)?;
                                vm.enter_call()?;
                                let __call_res = Self::f_4ebea1e04c9c(vm, dispatch, g_map, c_map, l0, s_i32_1, s_i32_2, host);
                                vm.exit_call();
                                s_i32_0 = __call_res?;
                                'blk_21: {
                                    if s_i32_0 != 0 {
                                        s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l10, 1i64, host)?;
                                        vm.enter_call()?;
                                        let __call_res = Self::f_4ebea1e04c9c(vm, dispatch, g_map, c_map, l0, l9, s_i32_2, host);
                                        vm.exit_call();
                                        s_i32_0 = __call_res?;
                                        'blk_22: {
                                            if s_i32_0 != 0 {
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 3i32, host)?;
                                                s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l10, 2i64, host)?;
                                                vm.enter_call()?;
                                                let __call_res = Self::f_4ebea1e04c9c(vm, dispatch, g_map, c_map, l0, s_i32_1, s_i32_2, host);
                                                vm.exit_call();
                                                s_i32_0 = __call_res?;
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        l12 = s_i32_0;
                        return Ok(l12);
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 18i32, host)?;
        'blk_23: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 20i32, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_24: {
            if s_i32_0 != 0 {
                let __t3 = l0;
                let __t4 = l2;
                let __t5 = l1;
                l0 = __t3;
                l1 = __t4;
                l2 = __t5;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 16i32, host)?;
        'blk_25: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 13i32, host)?;
                'blk_26: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 14i32, host)?;
                    }
                }
                'blk_27: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                        s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_1, 0i64, host)?;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        let __t6 = l0;
                        let __t7 = s_i32_1;
                        let __t8 = s_i32_2;
                        l0 = __t6;
                        l1 = __t7;
                        l2 = __t8;
                        continue 'self_tail;
                    } else {
                    }
                }
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 16i32, host)?;
        'blk_28: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 13i32, host)?;
                'blk_29: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 14i32, host)?;
                    }
                }
                'blk_30: {
                    if s_i32_0 != 0 {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        s_i32_2 = ops::i32_load(vm, 0, l2, 8u32)?;
                        s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_2, 0i64, host)?;
                        let __t9 = l0;
                        let __t10 = s_i32_1;
                        let __t11 = s_i32_2;
                        l0 = __t9;
                        l1 = __t10;
                        l2 = __t11;
                        continue 'self_tail;
                    } else {
                    }
                }
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l4, host)?;
        'blk_31: {
            if s_i32_0 != 0 {
                l13 = 0i32;
                return Ok(l13);
            } else {
            }
        }
        s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
        s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
        'blk_32: {
            if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                l14 = 0i32;
                return Ok(l14);
            } else {
            }
        }
        s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
        l15 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
        l16 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
        s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
        'blk_33: {
            if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                l17 = 0i32;
                return Ok(l17);
            } else {
            }
        }
        l18 = 0i64;
        'blk_34: {
            'blk_35: loop {
                vm.deduct_1(host)?;
                s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                if ops::i32_eqz(ops::i64_lt_u(l18, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                    break 'blk_34;
                }
                s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l15, l18, host)?;
                s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l16, l18, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_4ebea1e04c9c(vm, dispatch, g_map, c_map, l0, s_i32_1, s_i32_2, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                'blk_36: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l19 = 0i32;
                        return Ok(l19);
                    } else {
                    }
                }
                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l18, 1i64, host)?;
                l18 = s_i64_0;
                continue 'blk_35;
                break 'blk_35;
            }
        }
        l20 = 1i32;
        return Ok(l20);
    }
    }

    #[inline(never)]
    pub fn f_de541e425a12(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    l4 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l4, host)?;
            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, s_i32_2, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l5 = 0i32;
                    return Ok(l5);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l6 = 1i32;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_eacfda1d67ff(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 18i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 19i32, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 20i32, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
                    l7 = s_i32_0;
                    'blk_6: {
                        vm.enter_call()?;
                        let __call_res = Self::f_eacfda1d67ff(vm, dispatch, g_map, c_map, l7, l1, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 21i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, 24i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, 21i32, host)?;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(ops::i32_and(s_i32_0, 255i32)), 32i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            l8 = ops::i64_or(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l1, l8, host)?;
        } else {
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_0d4d98c86388(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_1;
            }
            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 8i32)), 0u32)?;
            l6 = s_i64_0;
            'blk_3: {
                'blk_4: {
                    if ops::i64_eq(l6, l1) != 0 {
                        l7 = 1i32;
                        return Ok(l7);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = 0i32;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_32f4754fd584(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l3 = l1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l4, 16u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l4, host)?;
    l5 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l1, 32i32, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
    l6 = s_i32_0;
    l7 = ops::i64_and(l1, 4294967295i64);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l6, 0i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, l7, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 16u32)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
            l12 = s_i32_0;
            l13 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
                    l14 = s_i32_0;
                    'blk_5: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l14, l8, host)?;
                    }
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, l7, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l15, 16u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                    l17 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l18 = s_i32_0;
                    l19 = 0i32;
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l19, l18) != 0 {
                                break 'blk_7;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
                            l20 = s_i32_0;
                            'blk_9: {
                                s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, s_i32_0, l8, host)?;
                            }
                            l19 = ops::i32_add(l19, 1i32);
                            continue 'blk_8;
                            break 'blk_8;
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l6, 2i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, l7, host)?;
                            l21 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l21, 16u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, s_i32_0, l8, host)?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, l7, host)?;
                            l22 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l22, 20u32)?;
                            l23 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            l24 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                            l25 = s_i32_0;
                            l26 = 0i32;
                            'blk_11: {
                                'blk_12: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l26, l25) != 0 {
                                        break 'blk_11;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l24, ops::i32_mul(l26, 4i32)), 0u32)?;
                                    l27 = s_i32_0;
                                    'blk_13: {
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l27, l8, host)?;
                                    }
                                    l26 = ops::i32_add(l26, 1i32);
                                    continue 'blk_12;
                                    break 'blk_12;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l8, host)?;
    l28 = s_i32_0;
    l29 = l28;
    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    l31 = s_i32_0;
    l32 = 0i32;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l32, l31) != 0 {
                break 'blk_14;
            }
            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 8i32)), 0u32)?;
            l33 = s_i64_0;
            'blk_16: {
                vm.enter_call()?;
                let __call_res = Self::f_32f4754fd584(vm, dispatch, g_map, c_map, l0, l33, l5, host);
                vm.exit_call();
                __call_res?;
            }
            l32 = ops::i32_add(l32, 1i32);
            continue 'blk_15;
            break 'blk_15;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_60037c6cca48(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l1, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, 1i64, 32i32, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l2 = s_i32_2;
            ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
            ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 3usize, l0, ops::i64_or(s_i64_1, l1), l2, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l1, 1i64, host)?;
            l1 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l1 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l1, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_3;
            }
            s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, 2i64, 32i32, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l3 = s_i32_2;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 3usize, l0, ops::i64_or(s_i64_1, l1), l3, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l1, 1i64, host)?;
            l1 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l1 = 0i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 24u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l1, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_5;
            }
            s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, 3i64, 32i32, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_2;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 3usize, l0, ops::i64_or(s_i64_1, l1), l4, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l1, 1i64, host)?;
            l1 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    return Ok(());
    }

}
