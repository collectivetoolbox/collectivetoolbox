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

//! Generated native Rust WebAssembly substitute chunk `85900_15192_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_18e9d741497c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l4 = l0;
            l5 = l3;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l6 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l6)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    s_i32_0 = l8;
                } else {
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    s_i32_0 = l12;
                }
            }
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l14, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                            l16 = s_i32_0;
                            s_i32_0 = l16;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 8u32)?;
                            l17 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
                        }
                    }
                    l18 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_1, l18, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
                    'blk_6: {
                        if ops::i64_lt_u(ops::i64_add(l3, 1i64), l2) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
                        } else {
                        }
                    }
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l1, host)?;
    l19 = s_i32_0;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_4295ccdf0e1e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    l3 = l1;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 16u32, l5)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l8)?;
    l10 = l9;
    l11 = l2;
    l12 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l13, 16u32, l10)?;
    ops::i32_store(vm, 0, l13, 20u32, l11)?;
    ops::i32_store(vm, 0, l13, 24u32, l12)?;
    let __t0 = l13;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_4295ccdf0e1e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4295ccdf0e1e_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7a8ae6a1bd7e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l4)?;
    l6 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l9)?;
    l11 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 16u32, l3)?;
    ops::i32_store(vm, 0, l12, 20u32, l6)?;
    ops::i32_store(vm, 0, l12, 24u32, l7)?;
    ops::i32_store(vm, 0, l12, 28u32, l8)?;
    ops::i32_store(vm, 0, l12, 32u32, l11)?;
    let __t0 = l12;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_7a8ae6a1bd7e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7a8ae6a1bd7e_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c2fbb5790693_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l1;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l7, 16u32, l6)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, s_i32_1, host)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 16u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 16u32, l11)?;
    l13 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l0, host)?;
    l14 = s_i32_0;
    l15 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
    l17 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l19, 16u32, l18)?;
    l20 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l21, 16u32, l13)?;
    ops::i32_store(vm, 0, l21, 20u32, l14)?;
    ops::i32_store(vm, 0, l21, 24u32, l15)?;
    ops::i32_store(vm, 0, l21, 28u32, l16)?;
    ops::i32_store(vm, 0, l21, 32u32, l17)?;
    ops::i32_store(vm, 0, l21, 36u32, l20)?;
    let __t0 = l21;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_c2fbb5790693(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c2fbb5790693_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6fda83f63c08(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 16u32, l2)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_5f2450c25288_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 16u32, l3)?;
    l5 = l4;
    l6 = l1;
    l7 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l5)?;
    ops::i32_store(vm, 0, l8, 20u32, l6)?;
    ops::i32_store(vm, 0, l8, 24u32, l7)?;
    let __t0 = l8;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_5f2450c25288(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5f2450c25288_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_235c06ff4344(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    'blk_1: {
        if l0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        }
    }
    l2 = s_i32_0;
    l3 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 16u32, l3)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, s_i32_1, host)?;
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_be40ce453e2b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i64_gt_u(l3, 0i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
                } else {
                }
            }
            l4 = l0;
            l5 = l3;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l6 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l6)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    s_i32_0 = l8;
                } else {
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    s_i32_0 = l12;
                }
            }
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                    l14 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, l14, host)?;
                } else {
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_ed5342f27f97(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l3 = s_i32_0;
    l4 = l2;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l5 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_1;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_1;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l8, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l9 = 0i32;
            l10 = 64i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 16u32, l10)?;
            l12 = l11;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_1;
            ops::i32_store8(vm, 0, l13, 0u32, l9)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l13, host)?;
            l14 = s_i32_0;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                } else {
                    s_i32_0 = l19;
                }
            }
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l20, host)?;
            l21 = s_i32_0;
            l22 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                } else {
                    s_i32_0 = l22;
                }
            }
            l23 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, ops::i32_add(s_i32_1, l23), host)?;
            l24 = 0i32;
            l25 = 64i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l26, 16u32, l25)?;
            l27 = l26;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l28 = s_i32_1;
            ops::i32_store8(vm, 0, l28, 0u32, l24)?;
            ops::i32_store(vm, 0, l28, 4u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, l28, host)?;
            l29 = s_i32_0;
            l30 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l30)?;
            ops::i32_store(vm, 0, l33, 4u32, l32)?;
            l34 = l33;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                } else {
                    s_i32_0 = l34;
                }
            }
            l4 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l3, host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l36 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l36, s_i32_1, host)?;
    l37 = 2228224i64;
    l38 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l39 = s_i32_1;
    ops::i64_store(vm, 0, l39, 0u32, l37)?;
    ops::i64_store(vm, 0, l39, 8u32, l38)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l39, s_i32_2, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l36, s_i32_1, host)?;
    'blk_6: {
        if l1 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l36, s_i32_1, host)?;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    l40 = ops::i64_extend_i32_u(s_i32_0);
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l40, 0i64)) != 0 {
                break 'blk_7;
            }
            l40 = ops::i64_sub(l40, 1i64);
            l41 = l35;
            l42 = l40;
            s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
            'blk_9: {
                if ops::i64_lt_u(l42, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l43 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l41, l42, host)?;
                    l44 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store8(vm, 0, l45, 0u32, l43)?;
                    ops::i32_store(vm, 0, l45, 4u32, l44)?;
                    s_i32_0 = l45;
                } else {
                    l46 = 0i32;
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store8(vm, 0, l48, 0u32, l46)?;
                    ops::i32_store(vm, 0, l48, 4u32, l47)?;
                    s_i32_0 = l48;
                }
            }
            l49 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                    l50 = s_i32_0;
                    l51 = 1114112i64;
                    l52 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l53 = s_i32_1;
                    ops::i64_store(vm, 0, l53, 0u32, l51)?;
                    ops::i64_store(vm, 0, l53, 8u32, l52)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l50, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l53, s_i32_2, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l36, s_i32_1, host)?;
                } else {
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l36, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l36, host)?;
    l54 = s_i32_0;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_07272d64a3c1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
        }
    }
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l2 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l3 = s_i32_1;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            l4 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l5 = s_i32_1;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l5, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l8 = s_i32_0;
            let __t0 = l1;
            let __t1 = l6;
            let __t2 = l8;
            return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2);
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 8u32)?;
            l9 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l0, 8u32)?;
            let __t3 = l1;
            let __t4 = l6;
            let __t5 = s_i32_2;
            return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 6usize, __t3, __t4, __t5);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_07272d64a3c1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_07272d64a3c1_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e5ab7cb55d21(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if l0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        }
    }
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 16u32, l1)?;
    l3 = l2;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_46e4710ed2a3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l1 = s_i32_0;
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
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, s_i32_1, host)?;
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    let __t0 = s_i32_0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 7usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_46e4710ed2a3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_46e4710ed2a3_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f90c02f88fbc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = l0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l2 = s_i32_1;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 16u32, l1)?;
    let __t0 = s_i32_0;
    let __t1 = l2;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_f90c02f88fbc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f90c02f88fbc_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4b0d12a5fa26_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = l3;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            s_i32_0 = l5;
        }
    }
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l7)?;
    l9 = l8;
    l10 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 16u32, l9)?;
    ops::i32_store(vm, 0, l12, 20u32, l10)?;
    ops::i32_store(vm, 0, l12, 24u32, l11)?;
    let __t0 = l12;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_4b0d12a5fa26(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4b0d12a5fa26_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4e87848374c2_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l2;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 16u32, l5)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l8)?;
    l10 = l9;
    l11 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l12 = s_i32_0;
    l13 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l14, 16u32, l10)?;
    ops::i32_store(vm, 0, l14, 20u32, l11)?;
    ops::i32_store(vm, 0, l14, 24u32, l12)?;
    ops::i32_store(vm, 0, l14, 28u32, l13)?;
    let __t0 = l14;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_4e87848374c2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4e87848374c2_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b6443e681f35_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if l0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        }
    }
    l4 = s_i32_0;
    l5 = l4;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l5)?;
    ops::i32_store(vm, 0, l7, 20u32, l6)?;
    l8 = l7;
    l9 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
    l10 = s_i32_0;
    l11 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 16u32, l8)?;
    ops::i32_store(vm, 0, l12, 20u32, l9)?;
    ops::i32_store(vm, 0, l12, 24u32, l10)?;
    ops::i32_store(vm, 0, l12, 28u32, l11)?;
    let __t0 = l12;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_b6443e681f35(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b6443e681f35_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_75b2cd0a420d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 16u32, l5)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l8)?;
    l10 = l9;
    l11 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l12 = s_i32_0;
    l13 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l14, 16u32, l10)?;
    ops::i32_store(vm, 0, l14, 20u32, l11)?;
    ops::i32_store(vm, 0, l14, 24u32, l12)?;
    ops::i32_store(vm, 0, l14, 28u32, l13)?;
    let __t0 = l14;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_75b2cd0a420d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_75b2cd0a420d_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_890072997712_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 16u32, l2)?;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l7)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l4)?;
    ops::i32_store(vm, 0, l10, 20u32, l5)?;
    ops::i32_store(vm, 0, l10, 24u32, l6)?;
    ops::i32_store(vm, 0, l10, 28u32, l9)?;
    let __t0 = l10;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_890072997712(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_890072997712_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a345c992062c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if l0 != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l2 = s_i32_0;
            ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
            ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
            s_i32_0 = l2;
        }
    }
    l3 = s_i32_0;
    l4 = l3;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l5)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l9)?;
    l11 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 16u32, l4)?;
    ops::i32_store(vm, 0, l12, 20u32, l7)?;
    ops::i32_store(vm, 0, l12, 24u32, l8)?;
    ops::i32_store(vm, 0, l12, 28u32, l11)?;
    let __t0 = l12;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_a345c992062c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a345c992062c_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_081aa52a001a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 16u32, l3)?;
    l5 = l4;
    l6 = l0;
    l7 = l1;
    l8 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l5)?;
    ops::i32_store(vm, 0, l9, 20u32, l6)?;
    ops::i32_store(vm, 0, l9, 24u32, l7)?;
    ops::i32_store(vm, 0, l9, 28u32, l8)?;
    let __t0 = l9;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_081aa52a001a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_081aa52a001a_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1caee34e48e6_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 16u32, l2)?;
    l4 = l3;
    l5 = l0;
    l6 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l4)?;
    ops::i32_store(vm, 0, l7, 20u32, l5)?;
    ops::i32_store(vm, 0, l7, 24u32, l6)?;
    let __t0 = l7;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_1caee34e48e6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1caee34e48e6_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3a5ab98f3b97_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l4)?;
    l6 = l5;
    l7 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l8 = s_i32_0;
    l9 = l2;
    l10 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l11, 16u32, l6)?;
    ops::i32_store(vm, 0, l11, 20u32, l7)?;
    ops::i32_store(vm, 0, l11, 24u32, l8)?;
    ops::i32_store(vm, 0, l11, 28u32, l9)?;
    ops::i32_store(vm, 0, l11, 32u32, l10)?;
    let __t0 = l11;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_3a5ab98f3b97(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_3a5ab98f3b97_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9a34f3b9e524(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            s_i32_0 = l2;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 16u32, l3)?;
            s_i32_0 = l4;
        }
    }
    l5 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l5, host)?;
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_20bd3db791c8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 16u32, l1)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l0, host)?;
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_ee91b0efed38_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 16u32, l2)?;
    l4 = l3;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l7)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l4)?;
    ops::i32_store(vm, 0, l10, 20u32, l5)?;
    ops::i32_store(vm, 0, l10, 24u32, l6)?;
    ops::i32_store(vm, 0, l10, 28u32, l9)?;
    let __t0 = l10;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_ee91b0efed38(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ee91b0efed38_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9c52a0138a5e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 16u32, l2)?;
    l4 = l3;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l4)?;
    ops::i32_store(vm, 0, l7, 20u32, l5)?;
    ops::i32_store(vm, 0, l7, 24u32, l6)?;
    let __t0 = l7;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_9c52a0138a5e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9c52a0138a5e_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_399163f47a1f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = l3;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            s_i32_0 = l5;
        }
    }
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l7)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l10 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 16u32, l11)?;
    l13 = l12;
    l14 = l6;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 16u32, l15)?;
    l17 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l18, 16u32, l9)?;
    ops::i32_store(vm, 0, l18, 20u32, l10)?;
    ops::i32_store(vm, 0, l18, 24u32, l13)?;
    ops::i32_store(vm, 0, l18, 28u32, l14)?;
    ops::i32_store(vm, 0, l18, 32u32, l17)?;
    let __t0 = l18;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_399163f47a1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_399163f47a1f_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9bb85fe19b2e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            s_i32_0 = l7;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 16u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l11 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 16u32, l12)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 16u32, l10)?;
            ops::i32_store(vm, 0, l15, 20u32, l11)?;
            ops::i32_store(vm, 0, l15, 24u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l15, host)?;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l17 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l19, 16u32, l18)?;
    l20 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l21 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 16u32, l22)?;
    l24 = l23;
    l25 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
    l27 = s_i32_0;
    l28 = l16;
    l29 = l6;
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    l30 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 16u32, l30)?;
    l32 = l31;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
    l33 = s_i32_0;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l33, 16u32, l17)?;
    ops::i32_store(vm, 0, l33, 20u32, l20)?;
    ops::i32_store(vm, 0, l33, 24u32, l21)?;
    ops::i32_store(vm, 0, l33, 28u32, l24)?;
    ops::i32_store(vm, 0, l33, 32u32, l25)?;
    ops::i32_store(vm, 0, l33, 36u32, l26)?;
    ops::i32_store(vm, 0, l33, 40u32, l27)?;
    ops::i32_store(vm, 0, l33, 44u32, l28)?;
    ops::i32_store(vm, 0, l33, 48u32, l29)?;
    ops::i32_store(vm, 0, l33, 52u32, l32)?;
    let __t0 = l33;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_9bb85fe19b2e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9bb85fe19b2e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f6d97a469879_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l5 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l6)?;
    l8 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l10 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 16u32, l11)?;
    l13 = l12;
    l14 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 16u32, l5)?;
    ops::i32_store(vm, 0, l16, 20u32, l8)?;
    ops::i32_store(vm, 0, l16, 24u32, l9)?;
    ops::i32_store(vm, 0, l16, 28u32, l10)?;
    ops::i32_store(vm, 0, l16, 32u32, l13)?;
    ops::i32_store(vm, 0, l16, 36u32, l14)?;
    ops::i32_store(vm, 0, l16, 40u32, l15)?;
    let __t0 = l16;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_f6d97a469879(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f6d97a469879_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cdb2d2b57be4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l4)?;
    l6 = l5;
    l7 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l3)?;
    ops::i32_store(vm, 0, l9, 20u32, l6)?;
    ops::i32_store(vm, 0, l9, 24u32, l7)?;
    ops::i32_store(vm, 0, l9, 28u32, l8)?;
    let __t0 = l9;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_cdb2d2b57be4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cdb2d2b57be4_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_70ab48a8fb27_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l5)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l9)?;
    l11 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l13 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 16u32, l14)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l17, 16u32, l4)?;
    ops::i32_store(vm, 0, l17, 20u32, l7)?;
    ops::i32_store(vm, 0, l17, 24u32, l8)?;
    ops::i32_store(vm, 0, l17, 28u32, l11)?;
    ops::i32_store(vm, 0, l17, 32u32, l12)?;
    ops::i32_store(vm, 0, l17, 36u32, l13)?;
    ops::i32_store(vm, 0, l17, 40u32, l16)?;
    let __t0 = l17;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_70ab48a8fb27(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_70ab48a8fb27_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e8889ecfacd9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 16u32, l5)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l9)?;
    l11 = l10;
    l12 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l14, 16u32, l8)?;
    ops::i32_store(vm, 0, l14, 20u32, l11)?;
    ops::i32_store(vm, 0, l14, 24u32, l12)?;
    ops::i32_store(vm, 0, l14, 28u32, l13)?;
    let __t0 = l14;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_e8889ecfacd9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_e8889ecfacd9_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b28602849d81(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    l3 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, l1)?;
    ops::i32_store(vm, 0, l4, 4u32, l3)?;
    l5 = l4;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_5f7c9f8b53b3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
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
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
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
    let mut l101: i32 = 0i32;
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
    let mut l112: i32 = 0i32;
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
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            l8 = 0i32;
            l9 = 0i32;
            l10 = 0i32;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l9)?;
            ops::i32_store8(vm, 0, l14, 1u32, l10)?;
            ops::i32_store8(vm, 0, l14, 2u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l16)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            l37 = 0i32;
            l38 = 0i32;
            l39 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l39)?;
            ops::i32_store(vm, 0, l42, 4u32, l41)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, l37)?;
            ops::i32_store8(vm, 0, l44, 4u32, l38)?;
            ops::i32_store(vm, 0, l44, 8u32, l43)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            l56 = 0i64;
            l57 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i64_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            l61 = l60;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 84i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, l8)?;
            ops::i32_store(vm, 0, l64, 4u32, l15)?;
            ops::i32_store(vm, 0, l64, 8u32, l18)?;
            ops::i32_store(vm, 0, l64, 12u32, l20)?;
            ops::i32_store(vm, 0, l64, 16u32, l22)?;
            ops::i32_store(vm, 0, l64, 20u32, l24)?;
            ops::i32_store(vm, 0, l64, 24u32, l26)?;
            ops::i32_store(vm, 0, l64, 28u32, l28)?;
            ops::i32_store(vm, 0, l64, 32u32, l30)?;
            ops::i32_store(vm, 0, l64, 36u32, l32)?;
            ops::i32_store(vm, 0, l64, 40u32, l34)?;
            ops::i32_store(vm, 0, l64, 44u32, l36)?;
            ops::i32_store(vm, 0, l64, 48u32, l45)?;
            ops::i32_store(vm, 0, l64, 52u32, l47)?;
            ops::i32_store(vm, 0, l64, 56u32, l49)?;
            ops::i32_store(vm, 0, l64, 60u32, l51)?;
            ops::i32_store(vm, 0, l64, 64u32, l53)?;
            ops::i32_store(vm, 0, l64, 68u32, l55)?;
            ops::i32_store(vm, 0, l64, 72u32, l59)?;
            ops::i32_store(vm, 0, l64, 76u32, l61)?;
            ops::i32_store(vm, 0, l64, 80u32, l63)?;
            l65 = l64;
            l66 = 0i64;
            l67 = 0i64;
            l68 = 0i32;
            l69 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l70 = s_i32_0;
            ops::i64_store(vm, 0, l70, 0u32, l66)?;
            ops::i64_store(vm, 0, l70, 8u32, l67)?;
            ops::i32_store(vm, 0, l70, 16u32, l68)?;
            ops::i32_store(vm, 0, l70, 20u32, l69)?;
            l71 = l70;
            l72 = 0i32;
            l73 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, l65)?;
            ops::i32_store(vm, 0, l74, 4u32, l71)?;
            ops::i32_store8(vm, 0, l74, 8u32, l72)?;
            ops::i32_store8(vm, 0, l74, 9u32, l73)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l7)?;
            ops::i32_store(vm, 0, l76, 4u32, l75)?;
            s_i32_0 = l76;
        }
    }
    l77 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
            l78 = s_i32_0;
            s_i32_0 = l78;
        } else {
            l79 = 0i32;
            l80 = 0i32;
            l81 = 0i32;
            l82 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            l84 = l83;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l85 = s_i32_0;
            ops::i32_store8(vm, 0, l85, 0u32, l80)?;
            ops::i32_store8(vm, 0, l85, 1u32, l81)?;
            ops::i32_store8(vm, 0, l85, 2u32, l82)?;
            ops::i32_store(vm, 0, l85, 4u32, l84)?;
            l86 = l85;
            l87 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, l87)?;
            l89 = l88;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            l91 = l90;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            l95 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            l97 = l96;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            l99 = l98;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            l101 = l100;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            l103 = l102;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l105 = l104;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            l107 = l106;
            l108 = 0i32;
            l109 = 0i32;
            l110 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            l112 = l111;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l113 = s_i32_0;
            ops::i32_store8(vm, 0, l113, 0u32, l110)?;
            ops::i32_store(vm, 0, l113, 4u32, l112)?;
            l114 = l113;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l115 = s_i32_0;
            ops::i32_store(vm, 0, l115, 0u32, l108)?;
            ops::i32_store8(vm, 0, l115, 4u32, l109)?;
            ops::i32_store(vm, 0, l115, 8u32, l114)?;
            l116 = l115;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l117 = s_i32_0;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            l118 = l117;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            l120 = l119;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            l122 = l121;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l123 = s_i32_0;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            l124 = l123;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l125 = s_i32_0;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            l126 = l125;
            l127 = 0i64;
            l128 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l129 = s_i32_0;
            ops::i64_store(vm, 0, l129, 0u32, l127)?;
            ops::i64_store(vm, 0, l129, 8u32, l128)?;
            l130 = l129;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l131 = s_i32_0;
            ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
            ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
            l132 = l131;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l133 = s_i32_0;
            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
            l134 = l133;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 84i32, host)?;
            l135 = s_i32_0;
            ops::i32_store(vm, 0, l135, 0u32, l79)?;
            ops::i32_store(vm, 0, l135, 4u32, l86)?;
            ops::i32_store(vm, 0, l135, 8u32, l89)?;
            ops::i32_store(vm, 0, l135, 12u32, l91)?;
            ops::i32_store(vm, 0, l135, 16u32, l93)?;
            ops::i32_store(vm, 0, l135, 20u32, l95)?;
            ops::i32_store(vm, 0, l135, 24u32, l97)?;
            ops::i32_store(vm, 0, l135, 28u32, l99)?;
            ops::i32_store(vm, 0, l135, 32u32, l101)?;
            ops::i32_store(vm, 0, l135, 36u32, l103)?;
            ops::i32_store(vm, 0, l135, 40u32, l105)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l135, 44u32, l107)?;
            ops::i32_store(vm, 0, l135, 48u32, l116)?;
            ops::i32_store(vm, 0, l135, 52u32, l118)?;
            ops::i32_store(vm, 0, l135, 56u32, l120)?;
            ops::i32_store(vm, 0, l135, 60u32, l122)?;
            ops::i32_store(vm, 0, l135, 64u32, l124)?;
            ops::i32_store(vm, 0, l135, 68u32, l126)?;
            ops::i32_store(vm, 0, l135, 72u32, l130)?;
            ops::i32_store(vm, 0, l135, 76u32, l132)?;
            ops::i32_store(vm, 0, l135, 80u32, l134)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            let __t0 = l135;
            let __t1 = s_i32_1;
            let __t2 = 1i32;
            let __t3 = 1i32;
            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2, __t3);
        }
    }
    l136 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l136));
    }

    #[inline(never)]
    pub fn f_5f7c9f8b53b3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5f7c9f8b53b3_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1123e4c932f5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_fc02119ab7b2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    l5 = l4;
    l6 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, s_i32_1, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, l3)?;
    ops::i32_store(vm, 0, l10, 4u32, l8)?;
    ops::i32_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_d6fae3244a69(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 2i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
                            l5 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                        } else {
                            l3 = 0i32;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l6 = l2;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_4aa404e6da28(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
                    l5 = s_i32_0;
                    l2 = ops::i64_add(l2, 1i64);
                } else {
                    l3 = 0i32;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l6 = l2;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_963d0710ce49(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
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
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l1 = s_i32_1;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l1, 16u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l2 = s_i32_1;
            ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
            ops::i32_store(vm, 0, l2, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l2, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l2, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l2, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l2, 18u32, 111i32)?;
            ops::i32_store8(vm, 0, l2, 19u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l7, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l7, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l7, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l7, 19u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l12 = s_i32_1;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l12, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l12, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l12, 18u32, 118i32)?;
    ops::i32_store8(vm, 0, l12, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l12, 20u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l12, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l13 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l13)?;
            ops::i32_store(vm, 0, l15, 4u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l17 = s_i32_1;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l17, 16u32, 117i32)?;
    ops::i32_store8(vm, 0, l17, 17u32, 56i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l17, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l18 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l18)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l22 = s_i32_1;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l22, 16u32, 117i32)?;
    ops::i32_store8(vm, 0, l22, 17u32, 51i32)?;
    ops::i32_store8(vm, 0, l22, 18u32, 50i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l22, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l23 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l24 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l23)?;
            ops::i32_store(vm, 0, l25, 4u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l27 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l27, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l27, 17u32, 51i32)?;
    ops::i32_store8(vm, 0, l27, 18u32, 50i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l27, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l28 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l30 = s_i32_0;
            ops::i32_store8(vm, 0, l30, 0u32, l28)?;
            ops::i32_store(vm, 0, l30, 4u32, l29)?;
            l31 = l30;
            return Ok(l31);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l32 = s_i32_1;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l32, 16u32, 117i32)?;
    ops::i32_store8(vm, 0, l32, 17u32, 54i32)?;
    ops::i32_store8(vm, 0, l32, 18u32, 52i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l33 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l33)?;
            ops::i32_store(vm, 0, l35, 4u32, l34)?;
            l36 = l35;
            return Ok(l36);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l37 = s_i32_1;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l37, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l37, 17u32, 54i32)?;
    ops::i32_store8(vm, 0, l37, 18u32, 52i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l37, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l38 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l38)?;
            ops::i32_store(vm, 0, l40, 4u32, l39)?;
            l41 = l40;
            return Ok(l41);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l42 = s_i32_1;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l42, 16u32, 117i32)?;
    ops::i32_store8(vm, 0, l42, 17u32, 49i32)?;
    ops::i32_store8(vm, 0, l42, 18u32, 50i32)?;
    ops::i32_store8(vm, 0, l42, 19u32, 56i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l42, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l43 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l43)?;
            ops::i32_store(vm, 0, l45, 4u32, l44)?;
            l46 = l45;
            return Ok(l46);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l47 = s_i32_1;
    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
    ops::i32_store(vm, 0, l47, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l47, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l47, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l47, 17u32, 49i32)?;
    ops::i32_store8(vm, 0, l47, 18u32, 50i32)?;
    ops::i32_store8(vm, 0, l47, 19u32, 56i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l47, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l48 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l50 = s_i32_0;
            ops::i32_store8(vm, 0, l50, 0u32, l48)?;
            ops::i32_store(vm, 0, l50, 4u32, l49)?;
            l51 = l50;
            return Ok(l51);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l52 = s_i32_1;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l52, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l52, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l52, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l52, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l52, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l53 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l55 = s_i32_0;
            ops::i32_store8(vm, 0, l55, 0u32, l53)?;
            ops::i32_store(vm, 0, l55, 4u32, l54)?;
            l56 = l55;
            return Ok(l56);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l57 = s_i32_1;
    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
    ops::i32_store(vm, 0, l57, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l57, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l57, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l57, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l57, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l57, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l58 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
            l59 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l60 = s_i32_0;
            ops::i32_store8(vm, 0, l60, 0u32, l58)?;
            ops::i32_store(vm, 0, l60, 4u32, l59)?;
            l61 = l60;
            return Ok(l61);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l62 = s_i32_1;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l62, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l62, 17u32, 99i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l62, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            l63 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
            l64 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l65 = s_i32_0;
            ops::i32_store8(vm, 0, l65, 0u32, l63)?;
            ops::i32_store(vm, 0, l65, 4u32, l64)?;
            l66 = l65;
            return Ok(l66);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l67 = s_i32_1;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    ops::i32_store(vm, 0, l67, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l67, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l67, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l67, 18u32, 115i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l67, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l68 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 13usize)?;
            l69 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l70 = s_i32_0;
            ops::i32_store8(vm, 0, l70, 0u32, l68)?;
            ops::i32_store(vm, 0, l70, 4u32, l69)?;
            l71 = l70;
            return Ok(l71);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l72 = s_i32_1;
    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
    ops::i32_store(vm, 0, l72, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l72, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l72, 16u32, 115i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l72, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l73 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 14usize)?;
            l74 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l75 = s_i32_0;
            ops::i32_store8(vm, 0, l75, 0u32, l73)?;
            ops::i32_store(vm, 0, l75, 4u32, l74)?;
            l76 = l75;
            return Ok(l76);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l77 = s_i32_1;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l77, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l77, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l77, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l77, 19u32, 111i32)?;
    ops::i32_store8(vm, 0, l77, 20u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l77, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l78 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 15usize)?;
            l79 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l80 = s_i32_0;
            ops::i32_store8(vm, 0, l80, 0u32, l78)?;
            ops::i32_store(vm, 0, l80, 4u32, l79)?;
            vm.deduct_1(host)?;
            l81 = l80;
            return Ok(l81);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l82 = s_i32_1;
    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
    ops::i32_store(vm, 0, l82, 4u32, 4i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l82, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l82, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l82, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l82, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l82, 19u32, 119i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l82, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l83 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 16usize)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l85 = s_i32_0;
            ops::i32_store8(vm, 0, l85, 0u32, l83)?;
            ops::i32_store(vm, 0, l85, 4u32, l84)?;
            l86 = l85;
            return Ok(l86);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l87 = s_i32_1;
    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
    ops::i32_store(vm, 0, l87, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l87, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l87, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l87, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l87, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l87, 19u32, 115i32)?;
    ops::i32_store8(vm, 0, l87, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l87, 21u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l87, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l88 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 17usize)?;
            l89 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l90 = s_i32_0;
            ops::i32_store8(vm, 0, l90, 0u32, l88)?;
            ops::i32_store(vm, 0, l90, 4u32, l89)?;
            l91 = l90;
            return Ok(l91);
        } else {
        }
    }
    l92 = 0i32;
    l93 = 0i64;
    l94 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l95 = s_i32_0;
    ops::i64_store(vm, 0, l95, 0u32, l93)?;
    ops::i64_store(vm, 0, l95, 8u32, l94)?;
    l96 = l95;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l97 = s_i32_0;
    ops::i32_store8(vm, 0, l97, 0u32, l92)?;
    ops::i32_store(vm, 0, l97, 4u32, l96)?;
    l98 = l97;
    return Ok(l98);
    }

    #[inline(never)]
    pub fn f_eb6f6f5f5c22_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l5)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    l7 = 15i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l8 = s_i32_2;
                    ops::i32_store(vm, 0, l8, 0u32, l7)?;
                    let __t0 = l0;
                    let __t1 = l3;
                    let __t2 = l8;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 36i32) != 0 {
                            l5 = 1i32;
                            l3 = ops::i64_add(l3, 1i64);
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l3, l2, host)?;
                            l9 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
                                    l10 = s_i32_0;
                                    l11 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l12 = s_i32_0;
                                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                                    l13 = l12;
                                    l14 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l15 = s_i32_0;
                                    ops::i32_store(vm, 0, l15, 0u32, l13)?;
                                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                                    l16 = l15;
                                    l17 = l10;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l18 = s_i32_0;
                                    ops::i32_store(vm, 0, l18, 0u32, l11)?;
                                    ops::i32_store(vm, 0, l18, 4u32, l16)?;
                                    ops::i32_store(vm, 0, l18, 8u32, l17)?;
                                    l19 = l18;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l19));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                                    l20 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l4, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
                                    l3 = s_i64_0;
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
    l21 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l4, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    l22 = s_i32_0;
    l23 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    l25 = l24;
    l26 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, l26)?;
    l28 = l27;
    l29 = 0i64;
    l30 = 0i64;
    l31 = 0i32;
    l32 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l33 = s_i32_0;
    ops::i64_store(vm, 0, l33, 0u32, l29)?;
    ops::i64_store(vm, 0, l33, 8u32, l30)?;
    ops::i32_store(vm, 0, l33, 16u32, l31)?;
    ops::i32_store(vm, 0, l33, 20u32, l32)?;
    l34 = l33;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l28)?;
    ops::i32_store(vm, 0, l37, 4u32, l34)?;
    ops::i32_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, l21)?;
    ops::i32_store(vm, 0, l39, 4u32, l25)?;
    ops::i32_store(vm, 0, l39, 8u32, l38)?;
    l40 = l39;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l40));
    }

    #[inline(never)]
    pub fn f_eb6f6f5f5c22(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_eb6f6f5f5c22_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7813e4167c56_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l5, l4, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
            l7 = s_i32_0;
            l8 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            l14 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l8)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = l15;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l16 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l16, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l17 = s_i64_0;
            'blk_2: {
                if l3 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l17, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 29i32) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l17, 1i64), host)?;
                            l19 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l19, l4, host)?;
                            l20 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                                    l21 = s_i32_0;
                                    l22 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l23 = s_i32_0;
                                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                    l24 = l23;
                                    l25 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l26 = s_i32_0;
                                    ops::i32_store(vm, 0, l26, 0u32, l24)?;
                                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                                    l27 = l26;
                                    l28 = l21;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i32_store(vm, 0, l29, 0u32, l22)?;
                                    ops::i32_store(vm, 0, l29, 4u32, l27)?;
                                    ops::i32_store(vm, 0, l29, 8u32, l28)?;
                                    l30 = l29;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l30));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                                    l31 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l31, 8u32)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                                    l17 = s_i64_0;
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l17, host)?;
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, 47i32) != 0 {
                    l33 = 0i32;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, s_i32_1, host)?;
                    l34 = s_i32_0;
                    l35 = ops::i64_add(l17, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, l38)?;
                    l40 = l39;
                    l41 = 0i64;
                    l42 = 0i64;
                    l43 = 0i32;
                    l44 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l45 = s_i32_0;
                    ops::i64_store(vm, 0, l45, 0u32, l41)?;
                    ops::i64_store(vm, 0, l45, 8u32, l42)?;
                    ops::i32_store(vm, 0, l45, 16u32, l43)?;
                    ops::i32_store(vm, 0, l45, 20u32, l44)?;
                    l46 = l45;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    l48 = l47;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, l40)?;
                    ops::i32_store(vm, 0, l49, 4u32, l46)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l33)?;
                    ops::i32_store(vm, 0, l51, 4u32, l37)?;
                    ops::i32_store(vm, 0, l51, 8u32, l50)?;
                    s_i32_0 = l51;
                } else {
                    l52 = 13i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l53 = s_i32_2;
                    ops::i32_store(vm, 0, l53, 0u32, l52)?;
                    let __t0 = l0;
                    let __t1 = l17;
                    let __t2 = l53;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t0, __t1, __t2);
                }
            }
        }
    }
    l54 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l54));
    }

    #[inline(never)]
    pub fn f_7813e4167c56(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7813e4167c56_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e64c12158d47(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 37i32) != 0 {
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l1, 2i64), l4, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                    l9 = s_i32_0;
                    l10 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    l12 = l11;
                    l13 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    l16 = l9;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, l10)?;
                    ops::i32_store(vm, 0, l17, 4u32, l15)?;
                    ops::i32_store(vm, 0, l17, 8u32, l16)?;
                    s_i32_0 = l17;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                    l18 = s_i32_0;
                    l19 = 0i32;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, s_i32_1, host)?;
                    l20 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
                    l21 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l24)?;
                    l26 = l25;
                    l27 = 0i64;
                    l28 = 0i64;
                    l29 = 0i32;
                    l30 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l31 = s_i32_0;
                    ops::i64_store(vm, 0, l31, 0u32, l27)?;
                    ops::i64_store(vm, 0, l31, 8u32, l28)?;
                    ops::i32_store(vm, 0, l31, 16u32, l29)?;
                    ops::i32_store(vm, 0, l31, 20u32, l30)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, l26)?;
                    ops::i32_store(vm, 0, l35, 4u32, l32)?;
                    ops::i32_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l19)?;
                    ops::i32_store(vm, 0, l37, 4u32, l23)?;
                    ops::i32_store(vm, 0, l37, 8u32, l36)?;
                    s_i32_0 = l37;
                }
            }
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l39 = s_i32_0;
            ops::i32_store8(vm, 0, l39, 0u32, l7)?;
            ops::i32_store(vm, 0, l39, 4u32, l38)?;
            s_i32_0 = l39;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 38i32) != 0 {
                    l40 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, l5, l2, l3, l4, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l40)?;
                    ops::i32_store(vm, 0, l42, 4u32, l41)?;
                    s_i32_0 = l42;
                } else {
                    l43 = 0i32;
                    l44 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    l46 = l45;
                    l47 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l46)?;
                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    l50 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l50)?;
                    l52 = l51;
                    l53 = 0i64;
                    l54 = 0i64;
                    l55 = 0i32;
                    l56 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l57 = s_i32_0;
                    ops::i64_store(vm, 0, l57, 0u32, l53)?;
                    ops::i64_store(vm, 0, l57, 8u32, l54)?;
                    ops::i32_store(vm, 0, l57, 16u32, l55)?;
                    ops::i32_store(vm, 0, l57, 20u32, l56)?;
                    l58 = l57;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    l60 = l59;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, l52)?;
                    ops::i32_store(vm, 0, l61, 4u32, l58)?;
                    ops::i32_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, l44)?;
                    ops::i32_store(vm, 0, l63, 4u32, l49)?;
                    ops::i32_store(vm, 0, l63, 8u32, l62)?;
                    l64 = l63;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store8(vm, 0, l65, 0u32, l43)?;
                    ops::i32_store(vm, 0, l65, 4u32, l64)?;
                    s_i32_0 = l65;
                }
            }
        }
    }
    l66 = s_i32_0;
    return Ok(l66);
    }

    #[inline(never)]
    pub fn f_fc54ae34789e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 22i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l3, 1i64), host)?;
            l5 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l2, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                    l7 = s_i32_0;
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
                    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
                    l10 = l9;
                    l11 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = l12;
                    l14 = l7;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, l8)?;
                    ops::i32_store(vm, 0, l15, 4u32, l13)?;
                    ops::i32_store(vm, 0, l15, 8u32, l14)?;
                    s_i32_0 = l15;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                    l16 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l16, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    l17 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l17, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 23i32) != 0 {
                            s_i32_2 = ops::i32_load(vm, 0, l16, 0u32)?;
                            let __t0 = l0;
                            let __t1 = ops::i64_add(l17, 1i64);
                            let __t2 = s_i32_2;
                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2);
                        } else {
                            l19 = 15i32;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l20 = s_i32_2;
                            ops::i32_store(vm, 0, l20, 0u32, l19)?;
                            let __t3 = l0;
                            let __t4 = l17;
                            let __t5 = l20;
                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t3, __t4, __t5);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
                    l21 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
                    l22 = s_i32_1;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l22, 16u32, 108i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l21, l22, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 8usize, l0, l3, s_i32_2, 0i32, l2, host)?;
                            l23 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                                    l24 = s_i32_0;
                                    l25 = l24;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 22i32, host)?;
                    l26 = s_i32_1;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l26, 16u32, 111i32)?;
                    ops::i32_store8(vm, 0, l26, 17u32, 112i32)?;
                    ops::i32_store8(vm, 0, l26, 18u32, 116i32)?;
                    ops::i32_store8(vm, 0, l26, 19u32, 105i32)?;
                    ops::i32_store8(vm, 0, l26, 20u32, 111i32)?;
                    ops::i32_store8(vm, 0, l26, 21u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l21, l26, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 8usize, l0, l3, s_i32_2, 0i32, l2, host)?;
                            l27 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                    l28 = s_i32_0;
                                    l29 = l28;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 22i32, host)?;
                    l30 = s_i32_1;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l30, 16u32, 114i32)?;
                    ops::i32_store8(vm, 0, l30, 17u32, 101i32)?;
                    ops::i32_store8(vm, 0, l30, 18u32, 115i32)?;
                    ops::i32_store8(vm, 0, l30, 19u32, 117i32)?;
                    ops::i32_store8(vm, 0, l30, 20u32, 108i32)?;
                    ops::i32_store8(vm, 0, l30, 21u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l21, l30, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 8usize, l0, l3, s_i32_2, 1i32, l2, host)?;
                            l31 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                                    l32 = s_i32_0;
                                    l33 = l32;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l33));
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l34 = ops::i64_add(l3, 1i64);
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 19i32, host)?;
                    l35 = s_i32_1;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l35, 16u32, 116i32)?;
                    ops::i32_store8(vm, 0, l35, 17u32, 117i32)?;
                    ops::i32_store8(vm, 0, l35, 18u32, 112i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l21, l35, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l34, host)?;
                            l36 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                            'blk_12: {
                                if ops::i32_eq(s_i32_0, 34i32) != 0 {
                                    let __t6 = l0;
                                    let __t7 = l34;
                                    let __t8 = l2;
                                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 9usize, __t6, __t7, __t8);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                                    'blk_13: {
                                        if ops::i32_eq(s_i32_0, 35i32) != 0 {
                                            let __t9 = l0;
                                            let __t10 = l34;
                                            let __t11 = l2;
                                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 9usize, __t9, __t10, __t11);
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l21, host)?;
                    l37 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                            l38 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l38, host)?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l21, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l21, host)?;
                        }
                    }
                    l39 = s_i32_0;
                    let __t12 = l0;
                    let __t13 = l34;
                    let __t14 = l39;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 5usize, __t12, __t13, __t14);
                } else {
                    l40 = 13i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l41 = s_i32_2;
                    ops::i32_store(vm, 0, l41, 0u32, l40)?;
                    let __t15 = l0;
                    let __t16 = l3;
                    let __t17 = l41;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t15, __t16, __t17);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    l42 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l42));
    }

    #[inline(never)]
    pub fn f_fc54ae34789e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_fc54ae34789e_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f6da0ad679d8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l4 = s_i32_0;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
            l14 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l13, 8u32)?;
            l15 = s_i64_0;
            l16 = 1i32;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(l16) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l15, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 68i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l15, 1i64), l2, host)?;
                            l18 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                                    l19 = s_i32_0;
                                    l20 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l21 = s_i32_0;
                                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                    l22 = l21;
                                    l23 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l24 = s_i32_0;
                                    ops::i32_store(vm, 0, l24, 0u32, l22)?;
                                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                                    l25 = l24;
                                    l26 = l19;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l27 = s_i32_0;
                                    ops::i32_store(vm, 0, l27, 0u32, l20)?;
                                    ops::i32_store(vm, 0, l27, 4u32, l25)?;
                                    ops::i32_store(vm, 0, l27, 8u32, l26)?;
                                    l28 = l27;
                                    return Ok(l28);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                                    l29 = s_i32_0;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l29, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l14, s_i32_2, host)?;
                                    l14 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
                                    l15 = s_i64_0;
                                }
                            }
                        } else {
                            l16 = 0i32;
                        }
                    }
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            l30 = 0i32;
            l31 = l14;
            l32 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            l35 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l35)?;
            l37 = l36;
            l38 = 0i64;
            l39 = 0i64;
            l40 = 0i32;
            l41 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l42 = s_i32_0;
            ops::i64_store(vm, 0, l42, 0u32, l38)?;
            ops::i64_store(vm, 0, l42, 8u32, l39)?;
            ops::i32_store(vm, 0, l42, 16u32, l40)?;
            ops::i32_store(vm, 0, l42, 20u32, l41)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l37)?;
            ops::i32_store(vm, 0, l46, 4u32, l43)?;
            ops::i32_store(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l30)?;
            ops::i32_store(vm, 0, l48, 4u32, l34)?;
            ops::i32_store(vm, 0, l48, 8u32, l47)?;
            s_i32_0 = l48;
        }
    }
    l49 = s_i32_0;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_420b20a79d0d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l4 = s_i32_0;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
            l14 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l13, 8u32)?;
            l15 = s_i64_0;
            l16 = 1i32;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(l16) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l15, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 66i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l15, 1i64), l2, host)?;
                            l18 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                                    l19 = s_i32_0;
                                    l20 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l21 = s_i32_0;
                                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                    l22 = l21;
                                    l23 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l24 = s_i32_0;
                                    ops::i32_store(vm, 0, l24, 0u32, l22)?;
                                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                                    l25 = l24;
                                    l26 = l19;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l27 = s_i32_0;
                                    ops::i32_store(vm, 0, l27, 0u32, l20)?;
                                    ops::i32_store(vm, 0, l27, 4u32, l25)?;
                                    ops::i32_store(vm, 0, l27, 8u32, l26)?;
                                    l28 = l27;
                                    return Ok(l28);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                                    l29 = s_i32_0;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l29, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l14, s_i32_2, host)?;
                                    l14 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
                                    l15 = s_i64_0;
                                }
                            }
                        } else {
                            l16 = 0i32;
                        }
                    }
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            l30 = 0i32;
            l31 = l14;
            l32 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            l35 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l35)?;
            l37 = l36;
            l38 = 0i64;
            l39 = 0i64;
            l40 = 0i32;
            l41 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l42 = s_i32_0;
            ops::i64_store(vm, 0, l42, 0u32, l38)?;
            ops::i64_store(vm, 0, l42, 8u32, l39)?;
            ops::i32_store(vm, 0, l42, 16u32, l40)?;
            ops::i32_store(vm, 0, l42, 20u32, l41)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l37)?;
            ops::i32_store(vm, 0, l46, 4u32, l43)?;
            ops::i32_store(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l30)?;
            ops::i32_store(vm, 0, l48, 4u32, l34)?;
            ops::i32_store(vm, 0, l48, 8u32, l47)?;
            s_i32_0 = l48;
        }
    }
    l49 = s_i32_0;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_6a48b9b5c77b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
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
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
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
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l6 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
            l7 = s_i32_1;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l7, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l7, 17u32, 104i32)?;
            ops::i32_store8(vm, 0, l7, 18u32, 114i32)?;
            ops::i32_store8(vm, 0, l7, 19u32, 111i32)?;
            ops::i32_store8(vm, 0, l7, 20u32, 119i32)?;
            ops::i32_store8(vm, 0, l7, 21u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l7, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l4, 1i64), l3, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                            l9 = s_i32_0;
                            l10 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l11 = s_i32_0;
                            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                            l12 = l11;
                            l13 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l14 = s_i32_0;
                            ops::i32_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            l15 = l14;
                            l16 = l9;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l17 = s_i32_0;
                            ops::i32_store(vm, 0, l17, 0u32, l10)?;
                            ops::i32_store(vm, 0, l17, 4u32, l15)?;
                            ops::i32_store(vm, 0, l17, 8u32, l16)?;
                            s_i32_0 = l17;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                            l18 = s_i32_0;
                            l19 = 0i32;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l2, host)?;
                            l20 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
                            l21 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store(vm, 0, l22, 0u32, l20)?;
                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                            l23 = l22;
                            l24 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store(vm, 0, l25, 0u32, l24)?;
                            l26 = l25;
                            l27 = 0i64;
                            l28 = 0i64;
                            l29 = 0i32;
                            l30 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l31 = s_i32_0;
                            ops::i64_store(vm, 0, l31, 0u32, l27)?;
                            ops::i64_store(vm, 0, l31, 8u32, l28)?;
                            ops::i32_store(vm, 0, l31, 16u32, l29)?;
                            ops::i32_store(vm, 0, l31, 20u32, l30)?;
                            l32 = l31;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                            l34 = l33;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store(vm, 0, l35, 0u32, l26)?;
                            ops::i32_store(vm, 0, l35, 4u32, l32)?;
                            ops::i32_store(vm, 0, l35, 8u32, l34)?;
                            l36 = l35;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store(vm, 0, l37, 0u32, l19)?;
                            ops::i32_store(vm, 0, l37, 4u32, l23)?;
                            ops::i32_store(vm, 0, l37, 8u32, l36)?;
                            s_i32_0 = l37;
                        }
                    }
                } else {
                    l38 = 0i32;
                    l39 = l2;
                    l40 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    l43 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l43)?;
                    l45 = l44;
                    l46 = 0i64;
                    l47 = 0i64;
                    l48 = 0i32;
                    l49 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l50 = s_i32_0;
                    ops::i64_store(vm, 0, l50, 0u32, l46)?;
                    ops::i64_store(vm, 0, l50, 8u32, l47)?;
                    ops::i32_store(vm, 0, l50, 16u32, l48)?;
                    ops::i32_store(vm, 0, l50, 20u32, l49)?;
                    l51 = l50;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    l53 = l52;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, l45)?;
                    ops::i32_store(vm, 0, l54, 4u32, l51)?;
                    ops::i32_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l38)?;
                    ops::i32_store(vm, 0, l56, 4u32, l42)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    s_i32_0 = l56;
                }
            }
        } else {
            l57 = 0i32;
            l58 = l2;
            l59 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            l61 = l60;
            l62 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l62)?;
            l64 = l63;
            l65 = 0i64;
            l66 = 0i64;
            l67 = 0i32;
            l68 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l69 = s_i32_0;
            ops::i64_store(vm, 0, l69, 0u32, l65)?;
            ops::i64_store(vm, 0, l69, 8u32, l66)?;
            ops::i32_store(vm, 0, l69, 16u32, l67)?;
            ops::i32_store(vm, 0, l69, 20u32, l68)?;
            l70 = l69;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            l72 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, l64)?;
            ops::i32_store(vm, 0, l73, 4u32, l70)?;
            ops::i32_store(vm, 0, l73, 8u32, l72)?;
            l74 = l73;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, l57)?;
            ops::i32_store(vm, 0, l75, 4u32, l61)?;
            ops::i32_store(vm, 0, l75, 8u32, l74)?;
            s_i32_0 = l75;
        }
    }
    l76 = s_i32_0;
    return Ok(l76);
    }

    #[inline(never)]
    pub fn f_7e2f985ebc74(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l2;
    l4 = l1;
    l5 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l5) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 24i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l4, 1i64), host)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 25i32) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l3, host)?;
                            l3 = s_i32_0;
                            l4 = ops::i64_add(l4, 2i64);
                        } else {
                            l5 = 0i32;
                        }
                    }
                } else {
                    l5 = 0i32;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = 0i32;
    l9 = l3;
    l10 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    l13 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, l13)?;
    l15 = l14;
    l16 = 0i64;
    l17 = 0i64;
    l18 = 0i32;
    l19 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l16)?;
    ops::i64_store(vm, 0, l20, 8u32, l17)?;
    ops::i32_store(vm, 0, l20, 16u32, l18)?;
    ops::i32_store(vm, 0, l20, 20u32, l19)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, l15)?;
    ops::i32_store(vm, 0, l24, 4u32, l21)?;
    ops::i32_store(vm, 0, l24, 8u32, l23)?;
    l25 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, l8)?;
    ops::i32_store(vm, 0, l26, 4u32, l12)?;
    ops::i32_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_6cf50bee5c3b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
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
    l2 = l0;
    l3 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l7)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = l16;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                }
            }
        }
    }
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_15a406090aba(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l7)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l14, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
        }
    }
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_9075df4a69e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l8)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l15, l2, host)?;
        }
    }
    l16 = s_i32_0;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_2b28729f550a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l4 = s_i32_0;
    l5 = l1;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l5, l3) != 0 {
                    s_i32_0 = ops::i32_eqz(l6);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
            l7 = s_i32_0;
            l8 = l0;
            l9 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l10 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l10)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    s_i32_0 = l12;
                } else {
                    l13 = 0i32;
                    l14 = 0i64;
                    l15 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l13)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                }
            }
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                    l20 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l20, host)?;
                } else {
                }
            }
            'blk_6: {
                if ops::i64_gt_u(l5, l1) != 0 {
                    s_i32_0 = ops::i32_eq(l7, l2);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    l6 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(l7, s_i32_1) != 0 {
                            l21 = l0;
                            l22 = ops::i64_add(l5, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                            'blk_9: {
                                if ops::i64_lt_u(l22, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l23 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l21, l22, host)?;
                                    l24 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                    l25 = s_i32_0;
                                    ops::i32_store8(vm, 0, l25, 0u32, l23)?;
                                    ops::i32_store(vm, 0, l25, 4u32, l24)?;
                                    s_i32_0 = l25;
                                } else {
                                    l26 = 0i32;
                                    l27 = 0i64;
                                    l28 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                                    l30 = l29;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                    l31 = s_i32_0;
                                    ops::i32_store8(vm, 0, l31, 0u32, l26)?;
                                    ops::i32_store(vm, 0, l31, 4u32, l30)?;
                                    s_i32_0 = l31;
                                }
                            }
                            l32 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                                    l33 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l33, host)?;
                                } else {
                                }
                            }
                            l5 = ops::i64_add(l5, 2i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                            'blk_11: {
                                if ops::i32_eq(l7, s_i32_1) != 0 {
                                    l34 = ops::i64_add(l5, 1i64);
                                    l35 = l0;
                                    l36 = l34;
                                    s_i32_1 = ops::i32_load(vm, 0, l35, 4u32)?;
                                    'blk_12: {
                                        if ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l37 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l35, l36, host)?;
                                            l38 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                            l39 = s_i32_0;
                                            ops::i32_store8(vm, 0, l39, 0u32, l37)?;
                                            ops::i32_store(vm, 0, l39, 4u32, l38)?;
                                            s_i32_0 = l39;
                                        } else {
                                            l40 = 0i32;
                                            l41 = 0i64;
                                            l42 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l43 = s_i32_0;
                                            ops::i64_store(vm, 0, l43, 0u32, l41)?;
                                            ops::i64_store(vm, 0, l43, 8u32, l42)?;
                                            l44 = l43;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                            l45 = s_i32_0;
                                            ops::i32_store8(vm, 0, l45, 0u32, l40)?;
                                            ops::i32_store(vm, 0, l45, 4u32, l44)?;
                                            s_i32_0 = l45;
                                        }
                                    }
                                    l46 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l46, 0u32)?;
                                    'blk_13: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
                                            l47 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l47, host)?;
                                        } else {
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l34, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                                    'blk_14: {
                                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                            l48 = l0;
                                            l49 = ops::i64_add(l5, 2i64);
                                            s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
                                            'blk_15: {
                                                if ops::i64_lt_u(l49, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l50 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l48, l49, host)?;
                                                    l51 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                                    l52 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l52, 0u32, l50)?;
                                                    ops::i32_store(vm, 0, l52, 4u32, l51)?;
                                                    s_i32_0 = l52;
                                                } else {
                                                    l53 = 0i32;
                                                    l54 = 0i64;
                                                    l55 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                    l56 = s_i32_0;
                                                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                                                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                                                    l57 = l56;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                                    l58 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l58, 0u32, l53)?;
                                                    ops::i32_store(vm, 0, l58, 4u32, l57)?;
                                                    s_i32_0 = l58;
                                                }
                                            }
                                            l59 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                                                    l60 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l60, host)?;
                                                } else {
                                                }
                                            }
                                            l5 = ops::i64_add(l5, 3i64);
                                        } else {
                                            l5 = ops::i64_add(l5, 2i64);
                                        }
                                    }
                                } else {
                                    l5 = ops::i64_add(l5, 1i64);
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    l62 = l61;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l63 = s_i32_0;
    l64 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, l62)?;
    ops::i32_store(vm, 0, l65, 4u32, l63)?;
    ops::i64_store(vm, 0, l65, 8u32, l64)?;
    l66 = l65;
    return Ok(l66);
    }

    #[inline(never)]
    pub fn f_b4c888b901fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l2 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l0, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l3 = 32i64;
            l4 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_1;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l5, host)?;
        } else {
            l6 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l8 = s_i32_0;
            l9 = 0i32;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l8) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 4i32)), 0u32)?;
                    l10 = s_i32_0;
                    'blk_4: {
                        s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, s_i32_1, host)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, s_i32_1, host)?;
                                'blk_6: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, s_i32_1, host)?;
                                    }
                                }
                            }
                        }
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
                            } else {
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l10, host)?;
                    }
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_b91fef8599fd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    l7 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l4, l3) != 0 {
                    s_i32_0 = ops::i32_eqz(l6);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    l6 = 1i32;
                    l7 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l8, s_i32_1) != 0 {
                            l9 = l0;
                            l10 = ops::i64_add(l4, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
                            'blk_6: {
                                if ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l11 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
                                    l12 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l13 = s_i32_0;
                                    ops::i32_store8(vm, 0, l13, 0u32, l11)?;
                                    ops::i32_store(vm, 0, l13, 4u32, l12)?;
                                    s_i32_0 = l13;
                                } else {
                                    l14 = 0i32;
                                    l15 = 0i64;
                                    l16 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l17 = s_i32_0;
                                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                                    l18 = l17;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l19 = s_i32_0;
                                    ops::i32_store8(vm, 0, l19, 0u32, l14)?;
                                    ops::i32_store(vm, 0, l19, 4u32, l18)?;
                                    s_i32_0 = l19;
                                }
                            }
                            l20 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                                    l21 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l21, host)?;
                                } else {
                                }
                            }
                            l4 = ops::i64_add(l4, 2i64);
                        } else {
                            l22 = l0;
                            l23 = l4;
                            s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                            'blk_8: {
                                if ops::i64_lt_u(l23, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l24 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l22, l23, host)?;
                                    l25 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l26 = s_i32_0;
                                    ops::i32_store8(vm, 0, l26, 0u32, l24)?;
                                    ops::i32_store(vm, 0, l26, 4u32, l25)?;
                                    s_i32_0 = l26;
                                } else {
                                    l27 = 0i32;
                                    l28 = 0i64;
                                    l29 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l30 = s_i32_0;
                                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                                    l31 = l30;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l32 = s_i32_0;
                                    ops::i32_store8(vm, 0, l32, 0u32, l27)?;
                                    ops::i32_store(vm, 0, l32, 4u32, l31)?;
                                    s_i32_0 = l32;
                                }
                            }
                            l33 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                                    l34 = s_i32_0;
                                    l35 = 13i64;
                                    l36 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l37 = s_i32_1;
                                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l34, l37, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            l38 = 10i64;
                                            l39 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l40 = s_i32_1;
                                            ops::i64_store(vm, 0, l40, 0u32, l38)?;
                                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l34, l40, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    l6 = 1i32;
                                                } else {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l34, host)?;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            l4 = ops::i64_add(l4, 1i64);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_12: {
        if l7 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 17i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l41, 16u32, 49i32)?;
            s_i32_0 = l41;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            s_i32_0 = l42;
        }
    }
    l43 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, s_i32_1, host)?;
    l44 = s_i32_0;
    l45 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i32_store(vm, 0, l46, 0u32, l43)?;
    ops::i32_store(vm, 0, l46, 4u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    l47 = l46;
    return Ok(l47);
    }

    #[inline(never)]
    pub fn f_8a396eac8c5e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l5 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
        }
    }
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            'blk_4: {
                if ops::i64_lt_u(l4, l3) != 0 {
                    s_i32_0 = ops::i32_eqz(l7);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l6, host)?;
            l8 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
            l4 = s_i64_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_5: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l7 = 1i32;
                } else {
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_6: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, s_i32_1, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    l11 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    l12 = s_i32_0;
    l13 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, l11)?;
    ops::i32_store(vm, 0, l14, 4u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_db1bf61fd0cc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l4, host)?;
            l5 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l5, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l5, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l5, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l5, s_i32_1);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l4, l5, host)?;
                            l6 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l6, 8u32)?;
                            l4 = s_i64_0;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_7: {
                                if ops::i32_eq(l5, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l5, s_i32_1);
                                }
                            }
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l1, l4, s_i32_2, host)?;
                                    l7 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                                    l4 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_9: {
                                        if ops::i32_eq(l5, s_i32_1) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l1, l4, s_i32_2, host)?;
                                            l8 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                                            l4 = s_i64_0;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_10: {
                                                if ops::i32_eq(l5, s_i32_1) != 0 {
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l1, l4, s_i32_2, host)?;
                                                    l9 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
                                                    l4 = s_i64_0;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                    'blk_11: {
                                                        if ops::i32_eq(l5, s_i32_1) != 0 {
                                                            s_i32_2 = vm.get_mapped_i32(g_map, 12usize)?;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l1, l4, s_i32_2, host)?;
                                                            l10 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
                                                            l4 = s_i64_0;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            'blk_12: {
                                                                if ops::i32_eq(l5, s_i32_1) != 0 {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, s_i32_1, host)?;
                                                                    l11 = l1;
                                                                    l12 = ops::i64_add(l4, 1i64);
                                                                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                                                                    'blk_13: {
                                                                        if ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                            l13 = 1i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l11, l12, host)?;
                                                                            l14 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                                                            l15 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                                                                            ops::i32_store(vm, 0, l15, 4u32, l14)?;
                                                                            s_i32_0 = l15;
                                                                        } else {
                                                                            l16 = 0i32;
                                                                            l17 = 0i64;
                                                                            l18 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                                                            l19 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                                                                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                                                                            l20 = l19;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                                                            l21 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l21, 0u32, l16)?;
                                                                            ops::i32_store(vm, 0, l21, 4u32, l20)?;
                                                                            s_i32_0 = l21;
                                                                        }
                                                                    }
                                                                    l22 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                                                                    'blk_14: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                                                                            l23 = s_i32_0;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, l23, host)?;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l4 = ops::i64_add(l4, 2i64);
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    'blk_15: {
                                                                        if ops::i32_eq(l5, s_i32_1) != 0 {
                                                                            l24 = l1;
                                                                            l25 = l4;
                                                                            s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                                                                            'blk_16: {
                                                                                if ops::i64_lt_u(l25, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                    l26 = 1i32;
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l24, l25, host)?;
                                                                                    l27 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                                                                    l28 = s_i32_0;
                                                                                    ops::i32_store8(vm, 0, l28, 0u32, l26)?;
                                                                                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                                                                                    s_i32_0 = l28;
                                                                                } else {
                                                                                    l29 = 0i32;
                                                                                    l30 = 0i64;
                                                                                    l31 = 0i64;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                                                                    l32 = s_i32_0;
                                                                                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                                                                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                                                                    l33 = l32;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                                                                    l34 = s_i32_0;
                                                                                    ops::i32_store8(vm, 0, l34, 0u32, l29)?;
                                                                                    ops::i32_store(vm, 0, l34, 4u32, l33)?;
                                                                                    s_i32_0 = l34;
                                                                                }
                                                                            }
                                                                            l35 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
                                                                            'blk_17: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                                                                                    l36 = s_i32_0;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, l36, host)?;
                                                                                } else {
                                                                                }
                                                                            }
                                                                            l37 = ops::i64_add(l4, 1i64);
                                                                            l38 = l1;
                                                                            l39 = l37;
                                                                            s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
                                                                            'blk_18: {
                                                                                if ops::i64_lt_u(l39, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                    l40 = 1i32;
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l38, l39, host)?;
                                                                                    l41 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                                                                    l42 = s_i32_0;
                                                                                    ops::i32_store8(vm, 0, l42, 0u32, l40)?;
                                                                                    ops::i32_store(vm, 0, l42, 4u32, l41)?;
                                                                                    s_i32_0 = l42;
                                                                                } else {
                                                                                    l43 = 0i32;
                                                                                    l44 = 0i64;
                                                                                    l45 = 0i64;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                                                                    l46 = s_i32_0;
                                                                                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                                                                                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                                                                                    l47 = l46;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                                                                    l48 = s_i32_0;
                                                                                    ops::i32_store8(vm, 0, l48, 0u32, l43)?;
                                                                                    ops::i32_store(vm, 0, l48, 4u32, l47)?;
                                                                                    s_i32_0 = l48;
                                                                                }
                                                                            }
                                                                            l49 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                                                                            'blk_19: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                                                                    l50 = s_i32_0;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, l50, host)?;
                                                                                } else {
                                                                                }
                                                                            }
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l37, host)?;
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            'blk_20: {
                                                                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                                                                    l51 = l1;
                                                                                    l52 = ops::i64_add(l4, 2i64);
                                                                                    s_i32_1 = ops::i32_load(vm, 0, l51, 4u32)?;
                                                                                    'blk_21: {
                                                                                        if ops::i64_lt_u(l52, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                            l53 = 1i32;
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l51, l52, host)?;
                                                                                            l54 = s_i32_0;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                                                                            l55 = s_i32_0;
                                                                                            ops::i32_store8(vm, 0, l55, 0u32, l53)?;
                                                                                            ops::i32_store(vm, 0, l55, 4u32, l54)?;
                                                                                            s_i32_0 = l55;
                                                                                        } else {
                                                                                            l56 = 0i32;
                                                                                            l57 = 0i64;
                                                                                            l58 = 0i64;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                                                                            l59 = s_i32_0;
                                                                                            ops::i64_store(vm, 0, l59, 0u32, l57)?;
                                                                                            ops::i64_store(vm, 0, l59, 8u32, l58)?;
                                                                                            l60 = l59;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                                                                            l61 = s_i32_0;
                                                                                            ops::i32_store8(vm, 0, l61, 0u32, l56)?;
                                                                                            ops::i32_store(vm, 0, l61, 4u32, l60)?;
                                                                                            s_i32_0 = l61;
                                                                                        }
                                                                                    }
                                                                                    l62 = s_i32_0;
                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                                                                                    'blk_22: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                                                                                            l63 = s_i32_0;
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, l63, host)?;
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                    l4 = ops::i64_add(l4, 3i64);
                                                                                } else {
                                                                                    l4 = ops::i64_add(l4, 2i64);
                                                                                }
                                                                            }
                                                                        } else {
                                                                            l64 = l1;
                                                                            l65 = l4;
                                                                            s_i32_1 = ops::i32_load(vm, 0, l64, 4u32)?;
                                                                            'blk_23: {
                                                                                if ops::i64_lt_u(l65, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                    l66 = 1i32;
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l64, l65, host)?;
                                                                                    l67 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                                                                    l68 = s_i32_0;
                                                                                    ops::i32_store8(vm, 0, l68, 0u32, l66)?;
                                                                                    ops::i32_store(vm, 0, l68, 4u32, l67)?;
                                                                                    s_i32_0 = l68;
                                                                                } else {
                                                                                    l69 = 0i32;
                                                                                    l70 = 0i64;
                                                                                    l71 = 0i64;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                                                                    l72 = s_i32_0;
                                                                                    ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                                                                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                                                                    l73 = l72;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                                                                    l74 = s_i32_0;
                                                                                    ops::i32_store8(vm, 0, l74, 0u32, l69)?;
                                                                                    ops::i32_store(vm, 0, l74, 4u32, l73)?;
                                                                                    s_i32_0 = l74;
                                                                                }
                                                                            }
                                                                            l75 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                                                                            'blk_24: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                                                                                    l76 = s_i32_0;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, l76, host)?;
                                                                                } else {
                                                                                }
                                                                            }
                                                                            l4 = ops::i64_add(l4, 1i64);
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l3, host)?;
    l77 = s_i32_0;
    return Ok(l77);
    }

    #[inline(never)]
    pub fn f_05ce95c92431(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l3, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
        }
    }
    l4 = s_i32_0;
    l5 = ops::i64_add(l1, 1i64);
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
            l6 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l6, s_i32_1) != 0 {
                    l5 = ops::i64_add(l5, 2i64);
                } else {
                    'blk_6: {
                        if ops::i32_eq(l6, l4) != 0 {
                            l7 = ops::i64_add(l5, 1i64);
                            return Ok(l7);
                        } else {
                            l5 = ops::i64_add(l5, 1i64);
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l8 = l2;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_76f6bb8a5df7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = l1;
    l4 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l3, l2) != 0 {
                    s_i32_0 = l4;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l5 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l5, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l5, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_6: {
                                if ops::i32_eq(l5, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l5, s_i32_1);
                                }
                            }
                        }
                    }
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l3, host)?;
                    l3 = s_i64_0;
                } else {
                    l4 = 0i32;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l6 = l3;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_c418faf069a5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    l3 = l0;
    l4 = l1;
    l5 = l2;
    'blk_1: {
        if ops::i64_le_u(l4, l5) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i32_0 = ops::i64_le_u(l5, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    l18 = l17;
    l19 = l16;
    l20 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, l18)?;
    ops::i32_store(vm, 0, l21, 4u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    l22 = l21;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_e56fd70c2868(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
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
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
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
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l3)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l13 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 16i64, host)?;
    l14 = s_i32_0;
    l15 = ops::i64_add(l2, 1i64);
    l16 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            'blk_4: {
                if ops::i64_lt_u(l15, l13) != 0 {
                    s_i32_0 = ops::i32_eqz(l16);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l15, host)?;
            l17 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l17, s_i32_1) != 0 {
                    l15 = ops::i64_add(l15, 1i64);
                    l16 = 1i32;
                } else {
                    l18 = l15;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_6: {
                        if ops::i32_eq(l17, s_i32_1) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l15, 1i64), host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                    l18 = ops::i64_add(l15, 2i64);
                                    l15 = ops::i64_add(l15, 3i64);
                                } else {
                                    l18 = ops::i64_add(l15, 1i64);
                                    l15 = ops::i64_add(l15, 2i64);
                                }
                            }
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_8: {
                                if ops::i32_eq(l17, s_i32_1) != 0 {
                                    l18 = ops::i64_add(l15, 1i64);
                                    l15 = ops::i64_add(l15, 2i64);
                                } else {
                                    l15 = ops::i64_add(l15, 1i64);
                                }
                            }
                        }
                    }
                    l19 = l0;
                    l20 = l18;
                    s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                    'blk_9: {
                        if ops::i64_lt_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l21 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l19, l20, host)?;
                            l22 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l23 = s_i32_0;
                            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
                            ops::i32_store(vm, 0, l23, 4u32, l22)?;
                            s_i32_0 = l23;
                        } else {
                            l24 = 0i32;
                            l25 = 0i64;
                            l26 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l27 = s_i32_0;
                            ops::i64_store(vm, 0, l27, 0u32, l25)?;
                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                            l28 = l27;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l29 = s_i32_0;
                            ops::i32_store8(vm, 0, l29, 0u32, l24)?;
                            ops::i32_store(vm, 0, l29, 4u32, l28)?;
                            s_i32_0 = l29;
                        }
                    }
                    l30 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l31 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                            l33 = l32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l34 = s_i32_0;
                            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                            l35 = l34;
                            l36 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store(vm, 0, l37, 0u32, l33)?;
                            ops::i32_store(vm, 0, l37, 4u32, l35)?;
                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                            l38 = l37;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l39 = s_i32_0;
                            ops::i32_store8(vm, 0, l39, 0u32, l31)?;
                            ops::i32_store(vm, 0, l39, 4u32, l38)?;
                            l40 = l39;
                            return Ok(l40);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                            l41 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l14, l41, host)?;
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_11: {
        if ops::i32_eqz(l16) != 0 {
            l42 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            l47 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l44)?;
            ops::i32_store(vm, 0, l48, 4u32, l46)?;
            ops::i64_store(vm, 0, l48, 8u32, l47)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l50 = s_i32_0;
            ops::i32_store8(vm, 0, l50, 0u32, l42)?;
            ops::i32_store(vm, 0, l50, 4u32, l49)?;
            l51 = l50;
            return Ok(l51);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l14, host)?;
    l52 = s_i32_0;
    l53 = l0;
    l54 = l2;
    l55 = l15;
    'blk_12: {
        if ops::i64_le_u(l54, l55) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
            s_i32_0 = ops::i64_le_u(l55, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l56 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l53, l54, l55, host)?;
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l58 = s_i32_0;
            ops::i32_store8(vm, 0, l58, 0u32, l56)?;
            ops::i32_store(vm, 0, l58, 4u32, l57)?;
            s_i32_0 = l58;
        } else {
            l59 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            l61 = l60;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l62 = s_i32_0;
            ops::i32_store8(vm, 0, l62, 0u32, l59)?;
            ops::i32_store(vm, 0, l62, 4u32, l61)?;
            s_i32_0 = l62;
        }
    }
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
            l64 = s_i32_0;
            s_i32_0 = l64;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            s_i32_0 = l65;
        }
    }
    l66 = s_i32_0;
    l67 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l52, host)?;
    l68 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l66, host)?;
    l69 = s_i32_0;
    l70 = l15;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l71 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l71, 0u32, l68)?;
    ops::i32_store(vm, 0, l71, 4u32, l69)?;
    ops::i64_store(vm, 0, l71, 8u32, l70)?;
    l72 = l71;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l73 = s_i32_0;
    ops::i32_store8(vm, 0, l73, 0u32, l67)?;
    ops::i32_store(vm, 0, l73, 4u32, l72)?;
    l74 = l73;
    return Ok(l74);
    }

    #[inline(never)]
    pub fn f_5365f4d5346f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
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
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l3)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            let __t0 = l0;
            let __t1 = l2;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 5usize, __t0, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    l13 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eq(l13, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l2, 1i64), host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i64_0 = ops::i64_add(l2, 3i64);
                } else {
                    s_i64_0 = ops::i64_add(l2, 2i64);
                }
            }
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l13, s_i32_1) != 0 {
                    s_i64_0 = ops::i64_add(l2, 2i64);
                } else {
                    s_i64_0 = ops::i64_add(l2, 1i64);
                }
            }
        }
    }
    l14 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(l14, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l17)?;
            ops::i32_store(vm, 0, l21, 4u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l15)?;
            ops::i32_store(vm, 0, l23, 4u32, l22)?;
            l24 = l23;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
        } else {
        }
    }
    l25 = l0;
    l26 = l2;
    l27 = l14;
    'blk_7: {
        if ops::i64_le_u(l26, l27) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
            s_i32_0 = ops::i64_le_u(l27, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l28 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l25, l26, l27, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l30 = s_i32_0;
            ops::i32_store8(vm, 0, l30, 0u32, l28)?;
            ops::i32_store(vm, 0, l30, 4u32, l29)?;
            s_i32_0 = l30;
        } else {
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l31)?;
            ops::i32_store(vm, 0, l34, 4u32, l33)?;
            s_i32_0 = l34;
        }
    }
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
            l36 = s_i32_0;
            s_i32_0 = l36;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            s_i32_0 = l37;
        }
    }
    vm.deduct_1(host)?;
    l38 = s_i32_0;
    l39 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    l41 = l40;
    l42 = l38;
    l43 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, l41)?;
    ops::i32_store(vm, 0, l44, 4u32, l42)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    l45 = l44;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l46 = s_i32_0;
    ops::i32_store8(vm, 0, l46, 0u32, l39)?;
    ops::i32_store(vm, 0, l46, 4u32, l45)?;
    l47 = l46;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l47));
    }

    #[inline(never)]
    pub fn f_5365f4d5346f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5365f4d5346f_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f528eda0a14b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l3)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l13 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l16 = s_i32_0;
            l17 = ops::i64_add(l2, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l13)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            l21 = l20;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l21));
        } else {
        }
    }
    let __t0 = l0;
    let __t1 = l2;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 6usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_f528eda0a14b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f528eda0a14b_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bce2402defd8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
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
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_gt_u(ops::i64_add(l2, 4i64), l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l4)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l2, 1i64), host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l16)?;
            ops::i32_store(vm, 0, l20, 4u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l14)?;
            ops::i32_store(vm, 0, l22, 4u32, l21)?;
            l23 = l22;
            return Ok(l23);
        } else {
        }
    }
    l24 = ops::i64_add(l2, 2i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l24, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l24 = ops::i64_add(l24, 1i64);
        } else {
        }
    }
    l25 = 0i32;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            'blk_7: {
                if ops::i64_lt_u(l24, l3) != 0 {
                    s_i32_0 = ops::i32_eqz(l25);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l24, host)?;
            l26 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_eq(l26, s_i32_1) != 0 {
                    l24 = ops::i64_add(l24, 1i64);
                    l25 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_ge_u(l26, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_le_u(l26, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l24 = ops::i64_add(l24, 1i64);
                        } else {
                            l27 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l28 = s_i32_0;
                            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                            l29 = l28;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l30 = s_i32_0;
                            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                            l31 = l30;
                            l32 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store(vm, 0, l33, 0u32, l29)?;
                            ops::i32_store(vm, 0, l33, 4u32, l31)?;
                            ops::i64_store(vm, 0, l33, 8u32, l32)?;
                            l34 = l33;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store8(vm, 0, l35, 0u32, l27)?;
                            ops::i32_store(vm, 0, l35, 4u32, l34)?;
                            l36 = l35;
                            return Ok(l36);
                        }
                    }
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    'blk_11: {
        if ops::i32_eqz(l25) != 0 {
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            l42 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l39)?;
            ops::i32_store(vm, 0, l43, 4u32, l41)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l37)?;
            ops::i32_store(vm, 0, l45, 4u32, l44)?;
            l46 = l45;
            vm.deduct_1(host)?;
            return Ok(l46);
        } else {
        }
    }
    l47 = l0;
    l48 = l2;
    l49 = l24;
    'blk_12: {
        if ops::i64_le_u(l48, l49) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l47, 4u32)?;
            s_i32_0 = ops::i64_le_u(l49, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l50 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l47, l48, l49, host)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l52 = s_i32_0;
            ops::i32_store8(vm, 0, l52, 0u32, l50)?;
            ops::i32_store(vm, 0, l52, 4u32, l51)?;
            s_i32_0 = l52;
        } else {
            l53 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l53)?;
            ops::i32_store(vm, 0, l56, 4u32, l55)?;
            s_i32_0 = l56;
        }
    }
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
            l58 = s_i32_0;
            s_i32_0 = l58;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = l59;
        }
    }
    l60 = s_i32_0;
    l61 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    l63 = l62;
    l64 = l60;
    l65 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l66 = s_i32_0;
    ops::i32_store(vm, 0, l66, 0u32, l63)?;
    ops::i32_store(vm, 0, l66, 4u32, l64)?;
    ops::i64_store(vm, 0, l66, 8u32, l65)?;
    l67 = l66;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l68 = s_i32_0;
    ops::i32_store8(vm, 0, l68, 0u32, l61)?;
    ops::i32_store(vm, 0, l68, 4u32, l67)?;
    l69 = l68;
    return Ok(l69);
    }

    #[inline(never)]
    pub fn f_367276054583(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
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
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 0i32;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 4u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            l10 = 13i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l10)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, s_i32_1, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l3)?;
            ops::i32_store(vm, 0, l13, 4u32, l9)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l2, 1i64), host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l2, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l16, 8u32)?;
                    l2 = s_i64_0;
                } else {
                    l17 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    l19 = l18;
                    l20 = 0i32;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, l19)?;
                    ops::i32_store8(vm, 0, l22, 4u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = 13i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l24)?;
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l25, s_i32_1, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, l17)?;
                    ops::i32_store(vm, 0, l27, 4u32, l23)?;
                    ops::i32_store(vm, 0, l27, 8u32, l26)?;
                    l28 = l27;
                    return Ok(l28);
                }
            }
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l2, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l29 = 1i64;
            l2 = ops::i64_add(l2, 1i64);
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_7: {
                        if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = ops::i64_gt_u(l29, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
                    l30 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(l30, s_i32_1) != 0 {
                            l2 = ops::i64_add(l2, 2i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_9: {
                                if ops::i32_eq(l30, s_i32_1) != 0 {
                                    l29 = ops::i64_add(l29, 1i64);
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_10: {
                                        if ops::i32_eq(l30, s_i32_1) != 0 {
                                            l29 = ops::i64_sub(l29, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l2 = ops::i64_add(l2, 1i64);
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 4i64, host)?;
    l31 = s_i32_0;
    l32 = 0i32;
    l33 = 0i32;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l33)) != 0 {
                break 'blk_11;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_13: {
                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l34 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    l37 = 0i32;
                    l38 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, l36)?;
                    ops::i32_store8(vm, 0, l39, 4u32, l37)?;
                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                    l40 = l39;
                    l41 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l41)?;
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l42, s_i32_1, host)?;
                    l43 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l34)?;
                    ops::i32_store(vm, 0, l44, 4u32, l40)?;
                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    return Ok(l45);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l46 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_14: {
                if ops::i32_eq(l46, s_i32_1) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    l33 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_15: {
                        if ops::i32_eq(l46, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l31, s_i32_1, host)?;
                            l2 = ops::i64_add(l2, 1i64);
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l2, host)?;
                            l47 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                            'blk_16: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
                                    l48 = s_i32_0;
                                    l49 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l50 = s_i32_0;
                                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                                    l51 = l50;
                                    l52 = 0i32;
                                    l53 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l54 = s_i32_0;
                                    ops::i32_store(vm, 0, l54, 0u32, l51)?;
                                    ops::i32_store8(vm, 0, l54, 4u32, l52)?;
                                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                                    l55 = l54;
                                    l56 = l48;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l57 = s_i32_0;
                                    ops::i32_store(vm, 0, l57, 0u32, l49)?;
                                    ops::i32_store(vm, 0, l57, 4u32, l55)?;
                                    ops::i32_store(vm, 0, l57, 8u32, l56)?;
                                    l58 = l57;
                                    return Ok(l58);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                                    l59 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l32 = 1i32;
                                        } else {
                                        }
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l59, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l31, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l59, 8u32)?;
                                    l2 = s_i64_0;
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
    l60 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l61 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l62 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
    l63 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    l64 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
    ops::i32_store(vm, 0, l65, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l65, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l65, 16u32, l60)?;
    ops::i32_store(vm, 0, l65, 20u32, l61)?;
    ops::i32_store(vm, 0, l65, 24u32, l62)?;
    ops::i32_store(vm, 0, l65, 28u32, l63)?;
    ops::i32_store(vm, 0, l65, 32u32, l64)?;
    l66 = l65;
    l67 = 0i32;
    l68 = l66;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l31, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
    l69 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l71 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l71, 16u32, l68)?;
    ops::i32_store(vm, 0, l71, 20u32, l69)?;
    ops::i32_store(vm, 0, l71, 24u32, l70)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l71, host)?;
    l72 = s_i32_0;
    l73 = l32;
    l74 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, l72)?;
    ops::i32_store8(vm, 0, l75, 4u32, l73)?;
    ops::i64_store(vm, 0, l75, 8u32, l74)?;
    l76 = l75;
    l77 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, l77)?;
    l79 = l78;
    l80 = 0i64;
    l81 = 0i64;
    l82 = 0i32;
    l83 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l84 = s_i32_0;
    ops::i64_store(vm, 0, l84, 0u32, l80)?;
    ops::i64_store(vm, 0, l84, 8u32, l81)?;
    ops::i32_store(vm, 0, l84, 16u32, l82)?;
    ops::i32_store(vm, 0, l84, 20u32, l83)?;
    l85 = l84;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l86 = s_i32_0;
    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
    l87 = l86;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l88 = s_i32_0;
    ops::i32_store(vm, 0, l88, 0u32, l79)?;
    ops::i32_store(vm, 0, l88, 4u32, l85)?;
    ops::i32_store(vm, 0, l88, 8u32, l87)?;
    l89 = l88;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, l67)?;
    ops::i32_store(vm, 0, l90, 4u32, l76)?;
    ops::i32_store(vm, 0, l90, 8u32, l89)?;
    l91 = l90;
    return Ok(l91);
    }

    #[inline(never)]
    pub fn f_bbc06afbc23b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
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
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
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
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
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
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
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
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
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
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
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
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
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
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i64 = 0i64;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i64 = 0i64;
    let mut l227: i64 = 0i64;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i64 = 0i64;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i64 = 0i64;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
    let mut l262: i64 = 0i64;
    let mut l263: i64 = 0i64;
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
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i64 = 0i64;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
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
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 0i32;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 4u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            l10 = 13i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l10)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, s_i32_1, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l3)?;
            ops::i32_store(vm, 0, l13, 4u32, l9)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l15 = l0;
            l16 = l2;
            s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l16, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l17 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l15, l16, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l17)?;
                    ops::i32_store(vm, 0, l19, 4u32, l18)?;
                    s_i32_0 = l19;
                } else {
                    l20 = 0i32;
                    l21 = 0i64;
                    l22 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    l24 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store8(vm, 0, l25, 0u32, l20)?;
                    ops::i32_store(vm, 0, l25, 4u32, l24)?;
                    s_i32_0 = l25;
                }
            }
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                    l27 = s_i32_0;
                    l28 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l27, host)?;
                    l29 = s_i32_0;
                    l30 = 0i32;
                    l31 = ops::i64_add(l2, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l29)?;
                    ops::i32_store8(vm, 0, l32, 4u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    l33 = l32;
                    l34 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, l34)?;
                    l36 = l35;
                    l37 = 0i64;
                    l38 = 0i64;
                    l39 = 0i32;
                    l40 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l41 = s_i32_0;
                    ops::i64_store(vm, 0, l41, 0u32, l37)?;
                    ops::i64_store(vm, 0, l41, 8u32, l38)?;
                    ops::i32_store(vm, 0, l41, 16u32, l39)?;
                    ops::i32_store(vm, 0, l41, 20u32, l40)?;
                    l42 = l41;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    l44 = l43;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l36)?;
                    ops::i32_store(vm, 0, l45, 4u32, l42)?;
                    ops::i32_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l28)?;
                    ops::i32_store(vm, 0, l47, 4u32, l33)?;
                    ops::i32_store(vm, 0, l47, 8u32, l46)?;
                    l48 = l47;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l48));
                } else {
                    l49 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    l51 = l50;
                    l52 = 0i32;
                    l53 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, l51)?;
                    ops::i32_store8(vm, 0, l54, 4u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    l56 = 13i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, l56)?;
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l57, s_i32_1, host)?;
                    l58 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, l49)?;
                    ops::i32_store(vm, 0, l59, 4u32, l55)?;
                    ops::i32_store(vm, 0, l59, 8u32, l58)?;
                    l60 = l59;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l60));
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
    l61 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l61, s_i32_1) != 0 {
            l62 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l63 = s_i32_0;
            l64 = 1i32;
            l65 = ops::i64_add(l2, 1i64);
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, l63)?;
            ops::i32_store8(vm, 0, l66, 4u32, l64)?;
            ops::i64_store(vm, 0, l66, 8u32, l65)?;
            l67 = l66;
            l68 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l68)?;
            l70 = l69;
            l71 = 0i64;
            l72 = 0i64;
            l73 = 0i32;
            l74 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l75 = s_i32_0;
            ops::i64_store(vm, 0, l75, 0u32, l71)?;
            ops::i64_store(vm, 0, l75, 8u32, l72)?;
            ops::i32_store(vm, 0, l75, 16u32, l73)?;
            ops::i32_store(vm, 0, l75, 20u32, l74)?;
            l76 = l75;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, l70)?;
            ops::i32_store(vm, 0, l79, 4u32, l76)?;
            ops::i32_store(vm, 0, l79, 8u32, l78)?;
            l80 = l79;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, l62)?;
            ops::i32_store(vm, 0, l81, 4u32, l67)?;
            ops::i32_store(vm, 0, l81, 8u32, l80)?;
            l82 = l81;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l82));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l61, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l61, s_i32_1);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l83 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            l85 = l84;
            l86 = 0i32;
            l87 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, l85)?;
            ops::i32_store8(vm, 0, l88, 4u32, l86)?;
            ops::i64_store(vm, 0, l88, 8u32, l87)?;
            l89 = l88;
            l90 = 16i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, l90)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l91, s_i32_1, host)?;
            l92 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, l83)?;
            ops::i32_store(vm, 0, l93, 4u32, l89)?;
            ops::i32_store(vm, 0, l93, 8u32, l92)?;
            l94 = l93;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l94));
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_eq(l61, s_i32_1) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_bbc06afbc23b(vm, dispatch, g_map, c_map, l0, ops::i64_add(l2, 1i64), host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l95, 0u32)?;
            'blk_9: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
                    l96 = s_i32_0;
                    l97 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                    l99 = l98;
                    l100 = 0i32;
                    l101 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, l99)?;
                    ops::i32_store8(vm, 0, l102, 4u32, l100)?;
                    ops::i64_store(vm, 0, l102, 8u32, l101)?;
                    l103 = l102;
                    l104 = l96;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, l97)?;
                    ops::i32_store(vm, 0, l105, 4u32, l103)?;
                    ops::i32_store(vm, 0, l105, 8u32, l104)?;
                    l106 = l105;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l106));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
                    l107 = s_i32_0;
                    s_i32_0 = l107;
                }
            }
            l108 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l108, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l109 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l109, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    l110 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l111 = s_i32_0;
                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                    l112 = l111;
                    l113 = 0i32;
                    l114 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, l112)?;
                    ops::i32_store8(vm, 0, l115, 4u32, l113)?;
                    ops::i64_store(vm, 0, l115, 8u32, l114)?;
                    l116 = l115;
                    l117 = 13i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store(vm, 0, l118, 0u32, l117)?;
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l118, s_i32_1, host)?;
                    l119 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store(vm, 0, l120, 0u32, l110)?;
                    ops::i32_store(vm, 0, l120, 4u32, l116)?;
                    ops::i32_store(vm, 0, l120, 8u32, l119)?;
                    l121 = l120;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l121));
                } else {
                }
            }
            l122 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l108, 0u32)?;
            l123 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l108, 4u32)?;
            l124 = s_i32_0;
            l125 = ops::i64_add(l109, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l126 = s_i32_0;
            ops::i32_store(vm, 0, l126, 0u32, l123)?;
            ops::i32_store8(vm, 0, l126, 4u32, l124)?;
            ops::i64_store(vm, 0, l126, 8u32, l125)?;
            l127 = l126;
            l128 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l129 = s_i32_0;
            ops::i32_store(vm, 0, l129, 0u32, l128)?;
            l130 = l129;
            l131 = 0i64;
            l132 = 0i64;
            l133 = 0i32;
            l134 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l135 = s_i32_0;
            ops::i64_store(vm, 0, l135, 0u32, l131)?;
            ops::i64_store(vm, 0, l135, 8u32, l132)?;
            ops::i32_store(vm, 0, l135, 16u32, l133)?;
            ops::i32_store(vm, 0, l135, 20u32, l134)?;
            l136 = l135;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l137 = s_i32_0;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            l138 = l137;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l139 = s_i32_0;
            ops::i32_store(vm, 0, l139, 0u32, l130)?;
            ops::i32_store(vm, 0, l139, 4u32, l136)?;
            ops::i32_store(vm, 0, l139, 8u32, l138)?;
            l140 = l139;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l141 = s_i32_0;
            ops::i32_store(vm, 0, l141, 0u32, l122)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l141, 4u32, l127)?;
            ops::i32_store(vm, 0, l141, 8u32, l140)?;
            l142 = l141;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l142));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    'blk_11: {
        if ops::i32_eq(l61, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
            'blk_12: {
                if ops::i32_eq(l61, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                    'blk_13: {
                        if ops::i32_ge_u(l61, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_le_u(l61, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l143 = l0;
            l144 = l2;
            s_i32_1 = ops::i32_load(vm, 0, l143, 4u32)?;
            'blk_15: {
                if ops::i64_lt_u(l144, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l145 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l143, l144, host)?;
                    l146 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l147 = s_i32_0;
                    ops::i32_store8(vm, 0, l147, 0u32, l145)?;
                    ops::i32_store(vm, 0, l147, 4u32, l146)?;
                    s_i32_0 = l147;
                } else {
                    l148 = 0i32;
                    l149 = 0i64;
                    l150 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l151 = s_i32_0;
                    ops::i64_store(vm, 0, l151, 0u32, l149)?;
                    ops::i64_store(vm, 0, l151, 8u32, l150)?;
                    l152 = l151;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l153 = s_i32_0;
                    ops::i32_store8(vm, 0, l153, 0u32, l148)?;
                    ops::i32_store(vm, 0, l153, 4u32, l152)?;
                    s_i32_0 = l153;
                }
            }
            l154 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l154, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l154, 4u32)?;
                    l155 = s_i32_0;
                    l156 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l155, host)?;
                    l157 = s_i32_0;
                    l158 = 0i32;
                    l159 = ops::i64_add(l2, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l160 = s_i32_0;
                    ops::i32_store(vm, 0, l160, 0u32, l157)?;
                    ops::i32_store8(vm, 0, l160, 4u32, l158)?;
                    ops::i64_store(vm, 0, l160, 8u32, l159)?;
                    l161 = l160;
                    l162 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l163 = s_i32_0;
                    ops::i32_store(vm, 0, l163, 0u32, l162)?;
                    l164 = l163;
                    l165 = 0i64;
                    l166 = 0i64;
                    l167 = 0i32;
                    l168 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l169 = s_i32_0;
                    ops::i64_store(vm, 0, l169, 0u32, l165)?;
                    ops::i64_store(vm, 0, l169, 8u32, l166)?;
                    ops::i32_store(vm, 0, l169, 16u32, l167)?;
                    ops::i32_store(vm, 0, l169, 20u32, l168)?;
                    l170 = l169;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l171 = s_i32_0;
                    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                    ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                    l172 = l171;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l173 = s_i32_0;
                    ops::i32_store(vm, 0, l173, 0u32, l164)?;
                    ops::i32_store(vm, 0, l173, 4u32, l170)?;
                    ops::i32_store(vm, 0, l173, 8u32, l172)?;
                    l174 = l173;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l175 = s_i32_0;
                    ops::i32_store(vm, 0, l175, 0u32, l156)?;
                    ops::i32_store(vm, 0, l175, 4u32, l161)?;
                    ops::i32_store(vm, 0, l175, 8u32, l174)?;
                    l176 = l175;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l176));
                } else {
                    l177 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l178 = s_i32_0;
                    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                    ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                    l179 = l178;
                    l180 = 0i32;
                    l181 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l182 = s_i32_0;
                    ops::i32_store(vm, 0, l182, 0u32, l179)?;
                    ops::i32_store8(vm, 0, l182, 4u32, l180)?;
                    ops::i64_store(vm, 0, l182, 8u32, l181)?;
                    l183 = l182;
                    l184 = 13i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l185 = s_i32_0;
                    ops::i32_store(vm, 0, l185, 0u32, l184)?;
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l185, s_i32_1, host)?;
                    l186 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l187 = s_i32_0;
                    ops::i32_store(vm, 0, l187, 0u32, l177)?;
                    ops::i32_store(vm, 0, l187, 4u32, l183)?;
                    ops::i32_store(vm, 0, l187, 8u32, l186)?;
                    l188 = l187;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l188));
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    'blk_17: {
        if ops::i32_eq(l61, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
            'blk_18: {
                if ops::i32_eq(l61, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                    'blk_19: {
                        if ops::i32_eq(l61, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l61, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    'blk_20: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_bbc06afbc23b(vm, dispatch, g_map, c_map, l0, ops::i64_add(l2, 1i64), host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l189 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l189, 0u32)?;
            'blk_21: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l189, 8u32)?;
                    l190 = s_i32_0;
                    l191 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l192 = s_i32_0;
                    ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                    ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                    l193 = l192;
                    l194 = 0i32;
                    l195 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l196 = s_i32_0;
                    ops::i32_store(vm, 0, l196, 0u32, l193)?;
                    ops::i32_store8(vm, 0, l196, 4u32, l194)?;
                    ops::i64_store(vm, 0, l196, 8u32, l195)?;
                    l197 = l196;
                    vm.deduct_1(host)?;
                    l198 = l190;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l199 = s_i32_0;
                    ops::i32_store(vm, 0, l199, 0u32, l191)?;
                    ops::i32_store(vm, 0, l199, 4u32, l197)?;
                    ops::i32_store(vm, 0, l199, 8u32, l198)?;
                    l200 = l199;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l200));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l189, 4u32)?;
                    l201 = s_i32_0;
                    s_i32_0 = l201;
                }
            }
            l202 = s_i32_0;
            l203 = l0;
            l204 = l2;
            s_i32_1 = ops::i32_load(vm, 0, l203, 4u32)?;
            'blk_22: {
                if ops::i64_lt_u(l204, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l205 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l203, l204, host)?;
                    l206 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l207 = s_i32_0;
                    ops::i32_store8(vm, 0, l207, 0u32, l205)?;
                    ops::i32_store(vm, 0, l207, 4u32, l206)?;
                    s_i32_0 = l207;
                } else {
                    l208 = 0i32;
                    l209 = 0i64;
                    l210 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l211 = s_i32_0;
                    ops::i64_store(vm, 0, l211, 0u32, l209)?;
                    ops::i64_store(vm, 0, l211, 8u32, l210)?;
                    l212 = l211;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l213 = s_i32_0;
                    ops::i32_store8(vm, 0, l213, 0u32, l208)?;
                    ops::i32_store(vm, 0, l213, 4u32, l212)?;
                    s_i32_0 = l213;
                }
            }
            vm.deduct_1(host)?;
            l214 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l214, 0u32)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l214, 4u32)?;
                    l215 = s_i32_0;
                    s_i32_0 = l215;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
                }
            }
            l216 = s_i32_0;
            l217 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l216, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l202, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
            l218 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l202, 4u32)?;
            l219 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l202, 8u32)?;
            l220 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l221 = s_i32_0;
            ops::i32_store(vm, 0, l221, 0u32, l218)?;
            ops::i32_store8(vm, 0, l221, 4u32, l219)?;
            ops::i64_store(vm, 0, l221, 8u32, l220)?;
            l222 = l221;
            l223 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l224 = s_i32_0;
            ops::i32_store(vm, 0, l224, 0u32, l223)?;
            l225 = l224;
            l226 = 0i64;
            l227 = 0i64;
            l228 = 0i32;
            l229 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l230 = s_i32_0;
            ops::i64_store(vm, 0, l230, 0u32, l226)?;
            ops::i64_store(vm, 0, l230, 8u32, l227)?;
            ops::i32_store(vm, 0, l230, 16u32, l228)?;
            ops::i32_store(vm, 0, l230, 20u32, l229)?;
            l231 = l230;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l232 = s_i32_0;
            ops::i32_store(vm, 0, l232, 0u32, ops::i32_add(l232, 16i32))?;
            ops::i32_store(vm, 0, l232, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l232, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l232, 12u32, 1i32)?;
            l233 = l232;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l234 = s_i32_0;
            ops::i32_store(vm, 0, l234, 0u32, l225)?;
            ops::i32_store(vm, 0, l234, 4u32, l231)?;
            ops::i32_store(vm, 0, l234, 8u32, l233)?;
            l235 = l234;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l236 = s_i32_0;
            ops::i32_store(vm, 0, l236, 0u32, l217)?;
            ops::i32_store(vm, 0, l236, 4u32, l222)?;
            ops::i32_store(vm, 0, l236, 8u32, l235)?;
            l237 = l236;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l237));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    'blk_24: {
        if ops::i32_eq(l61, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l61, s_i32_1);
        }
    }
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, ops::i64_add(l2, 1i64), host)?;
            l238 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l238, 0u32)?;
            'blk_26: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l239 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l240 = s_i32_0;
                    ops::i32_store(vm, 0, l240, 0u32, ops::i32_add(l240, 16i32))?;
                    ops::i32_store(vm, 0, l240, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l240, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l240, 12u32, 1i32)?;
                    l241 = l240;
                    l242 = 0i32;
                    l243 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l244 = s_i32_0;
                    ops::i32_store(vm, 0, l244, 0u32, l241)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l244, 4u32, l242)?;
                    ops::i64_store(vm, 0, l244, 8u32, l243)?;
                    l245 = l244;
                    l246 = 12i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l247 = s_i32_0;
                    ops::i32_store(vm, 0, l247, 0u32, l246)?;
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l247, s_i32_1, host)?;
                    l248 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l249 = s_i32_0;
                    ops::i32_store(vm, 0, l249, 0u32, l239)?;
                    ops::i32_store(vm, 0, l249, 4u32, l245)?;
                    ops::i32_store(vm, 0, l249, 8u32, l248)?;
                    l250 = l249;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l250));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l238, 4u32)?;
                    l251 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                    'blk_27: {
                        if ops::i32_eq(l61, s_i32_1) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 13usize)?;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 14usize)?;
                        }
                    }
                    l252 = s_i32_0;
                    l253 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l252, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l251, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                    l254 = s_i32_0;
                    l255 = 0i32;
                    s_i64_0 = ops::i64_load(vm, 0, l251, 8u32)?;
                    l256 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l257 = s_i32_0;
                    ops::i32_store(vm, 0, l257, 0u32, l254)?;
                    ops::i32_store8(vm, 0, l257, 4u32, l255)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l257, 8u32, l256)?;
                    l258 = l257;
                    l259 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l260 = s_i32_0;
                    ops::i32_store(vm, 0, l260, 0u32, l259)?;
                    l261 = l260;
                    l262 = 0i64;
                    l263 = 0i64;
                    l264 = 0i32;
                    l265 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l266 = s_i32_0;
                    ops::i64_store(vm, 0, l266, 0u32, l262)?;
                    ops::i64_store(vm, 0, l266, 8u32, l263)?;
                    ops::i32_store(vm, 0, l266, 16u32, l264)?;
                    ops::i32_store(vm, 0, l266, 20u32, l265)?;
                    l267 = l266;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l268 = s_i32_0;
                    ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
                    ops::i32_store(vm, 0, l268, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l268, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
                    l269 = l268;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l270 = s_i32_0;
                    ops::i32_store(vm, 0, l270, 0u32, l261)?;
                    ops::i32_store(vm, 0, l270, 4u32, l267)?;
                    ops::i32_store(vm, 0, l270, 8u32, l269)?;
                    l271 = l270;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l272 = s_i32_0;
                    ops::i32_store(vm, 0, l272, 0u32, l253)?;
                    ops::i32_store(vm, 0, l272, 4u32, l258)?;
                    ops::i32_store(vm, 0, l272, 8u32, l271)?;
                    l273 = l272;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l273));
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    'blk_28: {
        if ops::i32_eq(l61, s_i32_1) != 0 {
            let __t0 = l0;
            let __t1 = l2;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 12usize, __t0, __t1);
        } else {
        }
    }
    l274 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l275 = s_i32_0;
    ops::i32_store(vm, 0, l275, 0u32, ops::i32_add(l275, 16i32))?;
    ops::i32_store(vm, 0, l275, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l275, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l275, 12u32, 1i32)?;
    l276 = l275;
    l277 = 0i32;
    l278 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l279 = s_i32_0;
    ops::i32_store(vm, 0, l279, 0u32, l276)?;
    ops::i32_store8(vm, 0, l279, 4u32, l277)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l279, 8u32, l278)?;
    l280 = l279;
    l281 = 13i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    l282 = s_i32_0;
    ops::i32_store(vm, 0, l282, 0u32, l281)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l282, s_i32_1, host)?;
    l283 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l284 = s_i32_0;
    ops::i32_store(vm, 0, l284, 0u32, l274)?;
    ops::i32_store(vm, 0, l284, 4u32, l280)?;
    ops::i32_store(vm, 0, l284, 8u32, l283)?;
    l285 = l284;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l285));
    }

    #[inline(never)]
    pub fn f_bbc06afbc23b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_bbc06afbc23b_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1890f883b186(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_gt_u(ops::i64_add(l2, 4i64), l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l2, 1i64), s_i32_2, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l4)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 32i64, host)?;
    l14 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l14, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l14, s_i32_1, host)?;
    l15 = ops::i64_add(l2, 2i64);
    l16 = 1i64;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            'blk_6: {
                if ops::i64_lt_u(l15, l3) != 0 {
                    s_i32_0 = ops::i64_gt_u(l16, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l15, host)?;
            l17 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(l17, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l15, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                            l19 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l14, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
                            l15 = s_i64_0;
                        } else {
                            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l0, l15, s_i32_2, host)?;
                            l20 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l14, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
                            l15 = s_i64_0;
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_eq(l17, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l14, s_i32_1, host)?;
                            l16 = ops::i64_add(l16, 1i64);
                            l15 = ops::i64_add(l15, 1i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_10: {
                                if ops::i32_eq(l17, s_i32_1) != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l14, s_i32_1, host)?;
                                    l16 = ops::i64_sub(l16, 1i64);
                                    l15 = ops::i64_add(l15, 1i64);
                                } else {
                                    l21 = l0;
                                    l22 = l15;
                                    s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                                    'blk_11: {
                                        if ops::i64_lt_u(l22, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l23 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l21, l22, host)?;
                                            l24 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                            l25 = s_i32_0;
                                            ops::i32_store8(vm, 0, l25, 0u32, l23)?;
                                            ops::i32_store(vm, 0, l25, 4u32, l24)?;
                                            s_i32_0 = l25;
                                        } else {
                                            l26 = 0i32;
                                            l27 = 0i64;
                                            l28 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l29 = s_i32_0;
                                            ops::i64_store(vm, 0, l29, 0u32, l27)?;
                                            ops::i64_store(vm, 0, l29, 8u32, l28)?;
                                            l30 = l29;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                            l31 = s_i32_0;
                                            ops::i32_store8(vm, 0, l31, 0u32, l26)?;
                                            ops::i32_store(vm, 0, l31, 4u32, l30)?;
                                            s_i32_0 = l31;
                                        }
                                    }
                                    l32 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                                            l33 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l14, l33, host)?;
                                        } else {
                                        }
                                    }
                                    l15 = ops::i64_add(l15, 1i64);
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    'blk_13: {
        if ops::i64_gt_u(l16, 0i64) != 0 {
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            l39 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l36)?;
            ops::i32_store(vm, 0, l40, 4u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l34)?;
            ops::i32_store(vm, 0, l42, 4u32, l41)?;
            l43 = l42;
            return Ok(l43);
        } else {
        }
    }
    l44 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    l46 = l45;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l14, host)?;
    l47 = s_i32_0;
    l48 = l15;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i32_store(vm, 0, l49, 0u32, l46)?;
    ops::i32_store(vm, 0, l49, 4u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    l50 = l49;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
    l51 = s_i32_0;
    ops::i32_store8(vm, 0, l51, 0u32, l44)?;
    ops::i32_store(vm, 0, l51, 4u32, l50)?;
    l52 = l51;
    return Ok(l52);
    }

    #[inline(never)]
    pub fn f_d17a5ad901a8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l4 = l1;
    l5 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, l4)?;
    ops::i32_store(vm, 0, l6, 4u32, l5)?;
    l7 = l6;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    vm.memory_copy(0, 0, l10, l3, 16i32, host)?;
    ops::i32_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_499a8fb80952(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    l4 = l1;
    l5 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, l4)?;
    ops::i32_store(vm, 0, l6, 4u32, l5)?;
    l7 = l6;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    vm.memory_copy(0, 0, l10, l3, 16i32, host)?;
    ops::i32_store(vm, 0, l10, 12u32, l9)?;
    l11 = l10;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_5de77c0d9cb5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, 0i64)) != 0 {
                break 'blk_1;
            }
            l3 = ops::i64_sub(l3, 1i64);
            l4 = l2;
            l5 = l3;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l6 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l6)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    s_i32_0 = l8;
                } else {
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    l13 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, l11)?;
                    ops::i32_store(vm, 0, l14, 4u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l9)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    s_i32_0 = l16;
                }
            }
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l1, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l19 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                            l20 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                            ops::i32_store(vm, 0, l21, 4u32, l20)?;
                            l22 = l21;
                            return Ok(l22);
                        } else {
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l23 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    l25 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l26 = s_i32_0;
    ops::i32_store8(vm, 0, l26, 0u32, l23)?;
    ops::i32_store(vm, 0, l26, 4u32, l25)?;
    l27 = l26;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_8fa03e1dd933(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    l2 = s_i32_0;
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
                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l7 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                        l8 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l9 = s_i32_0;
                        ops::i32_store8(vm, 0, l9, 0u32, l7)?;
                        ops::i32_store(vm, 0, l9, 4u32, l8)?;
                        l10 = l9;
                        return Ok(l10);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l11 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    l13 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l14 = s_i32_0;
    ops::i32_store8(vm, 0, l14, 0u32, l11)?;
    ops::i32_store(vm, 0, l14, 4u32, l13)?;
    l15 = l14;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_f0481959ff7f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l3, 1i64, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
        } else {
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            return Ok(l15);
        }
    }
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l20, l19) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
            l21 = s_i32_0;
            'blk_5: {
                s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l16, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                        l22 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                        l24 = s_i32_0;
                        l25 = 0i32;
                        'blk_7: {
                            'blk_8: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l25, l24) != 0 {
                                    break 'blk_7;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
                                l26 = s_i32_0;
                                'blk_9: {
                                    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l2, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l27 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                                            l28 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l29 = s_i32_0;
                                            ops::i32_store8(vm, 0, l29, 0u32, l27)?;
                                            ops::i32_store(vm, 0, l29, 4u32, l28)?;
                                            l30 = l29;
                                            return Ok(l30);
                                        } else {
                                        }
                                    }
                                }
                                l25 = ops::i32_add(l25, 1i32);
                                continue 'blk_8;
                                break 'blk_8;
                            }
                        }
                    } else {
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l31 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l34 = s_i32_0;
    ops::i32_store8(vm, 0, l34, 0u32, l31)?;
    ops::i32_store(vm, 0, l34, 4u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_9e90b2736245(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, 1i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
        } else {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            l14 = l13;
            return Ok(l14);
        }
    }
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l19, l18) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
            l20 = s_i32_0;
            'blk_5: {
                s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l15, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l21 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                        l22 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l23 = s_i32_0;
                        ops::i32_store8(vm, 0, l23, 0u32, l21)?;
                        ops::i32_store(vm, 0, l23, 4u32, l22)?;
                        l24 = l23;
                        return Ok(l24);
                    } else {
                    }
                }
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l25 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l28 = s_i32_0;
    ops::i32_store8(vm, 0, l28, 0u32, l25)?;
    ops::i32_store(vm, 0, l28, 4u32, l27)?;
    l29 = l28;
    return Ok(l29);
    }

    #[inline(never)]
    pub fn f_cfb4156c8813(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 1i32;
            return Ok(l1);
        } else {
        }
    }
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 4i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_4: {
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, s_i32_1, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l7 = 1i32;
                        return Ok(l7);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l8 = 0i32;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_57f6b830dfc3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, 0i64, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, l1) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    l8 = l2;
    l9 = 1i64;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l10 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_le_u(l9, l10) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i32_0 = ops::i64_le_u(l10, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l11 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l8, l9, l10, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l11)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = l13;
        } else {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l14)?;
            ops::i32_store(vm, 0, l17, 4u32, l16)?;
            s_i32_0 = l17;
        }
    }
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l19 = s_i32_0;
            l20 = 1i32;
            l21 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l20)?;
            ops::i32_store(vm, 0, l22, 4u32, l21)?;
            s_i32_0 = l22;
        } else {
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l23)?;
            ops::i32_store(vm, 0, l26, 4u32, l25)?;
            s_i32_0 = l26;
        }
    }
    l27 = s_i32_0;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_10bbcb84e634(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l2, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = l1;
            l4 = 1i64;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l5 = ops::i64_extend_i32_u(s_i32_0);
            'blk_3: {
                if ops::i64_le_u(l4, l5) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l5, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l6 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, l5, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l6)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    s_i32_0 = l8;
                } else {
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    s_i32_0 = l12;
                }
            }
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                    l14 = s_i32_0;
                    l15 = 1i32;
                    l16 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l15)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    s_i32_0 = l17;
                } else {
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l18)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                }
            }
        } else {
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l22)?;
            ops::i32_store(vm, 0, l25, 4u32, l24)?;
            s_i32_0 = l25;
        }
    }
    l26 = s_i32_0;
    return Ok(l26);
    }

    #[inline(never)]
    pub fn f_864dbdf1b4c3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l2, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = l1;
            l4 = 1i64;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l5 = ops::i64_extend_i32_u(s_i32_0);
            'blk_3: {
                if ops::i64_le_u(l4, l5) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l5, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l6 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, l5, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l6)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    s_i32_0 = l8;
                } else {
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    s_i32_0 = l12;
                }
            }
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                    l14 = s_i32_0;
                    l15 = 1i32;
                    l16 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l15)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    s_i32_0 = l17;
                } else {
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l18)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                }
            }
            l22 = s_i32_0;
            return Ok(l22);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l1, 0i64, s_i32_2, host)?;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l23 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l23)?;
            ops::i32_store(vm, 0, l25, 4u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    l27 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l29 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l30 = s_i32_0;
    ops::i32_store8(vm, 0, l30, 0u32, l27)?;
    ops::i32_store(vm, 0, l30, 4u32, l29)?;
    l31 = l30;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_dc183624a08a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, s_i32_2, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_692480e1189a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l1 = 0i32;
            return Ok(l1);
        } else {
        }
    }
    l2 = l0;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l2, 0i64, s_i32_2, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 3i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l2, 0i64, s_i32_2, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l4 = 4i32;
            return Ok(l4);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l2, 0i64, s_i32_2, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l5 = 5i32;
            return Ok(l5);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l2, 0i64, s_i32_2, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l6 = 6i32;
            return Ok(l6);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l2, 0i64, s_i32_2, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l7 = 7i32;
            return Ok(l7);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l2, 0i64, s_i32_2, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l8 = 8i32;
            return Ok(l8);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l2, 0i64, s_i32_2, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l9 = 9i32;
            return Ok(l9);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l2, 0i64, s_i32_2, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l10 = 10i32;
            return Ok(l10);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l2, 0i64, s_i32_2, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l11 = 11i32;
            return Ok(l11);
        } else {
        }
    }
    l12 = 0i32;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_83f63bae94ba(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l3 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l4 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l4)?;
    ops::i32_store(vm, 0, l6, 20u32, l5)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l7, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l7, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l3, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l0, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, 0i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 0i32, host)?;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l11 = 0i32;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, 3i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l10, 4i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l12 = s_i32_0;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, 4i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 6i32, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 8i32, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 10i32, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 11i32, host)?;
                                }
                            }
                        }
                    }
                }
            }
            l13 = s_i32_0;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, 5i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l10, 6i32, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l14 = s_i32_0;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, 6i32, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 8i32, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 10i32, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 11i32, host)?;
                        }
                    }
                }
            }
            l15 = s_i32_0;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, 7i32, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l10, 8i32, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l16 = s_i32_0;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, 8i32, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, 9i32, host)?;
        }
    }
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 10i32, host)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 11i32, host)?;
                }
            }
            l17 = s_i32_0;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, 10i32, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, 11i32, host)?;
            l18 = s_i32_0;
            return Ok(l18);
        } else {
        }
    }
    l19 = 0i32;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_180cb8be3007_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            l2 = l1;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l2));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            let __t1 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t1);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            let __t2 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l0, s_i32_1);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
            let __t3 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t3);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, 4i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, 6i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, 8i32, host)?;
                        }
                    }
                }
            }
            l4 = s_i32_0;
            'blk_11: {
                if l4 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l1, host)?;
                } else {
                    s_i32_0 = l1;
                }
            }
            l5 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_12: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            let __t4 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_14: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1, s_i32_1, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 16usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l7, host)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 17usize)?;
                    let __t5 = s_i32_0;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t5);
                }
            }
            l8 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_16: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 19usize)?;
            let __t6 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t6);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_17: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 21usize)?;
            let __t7 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t7);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_18: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 23usize)?;
            let __t8 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t8);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 24usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_19: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 25usize)?;
            let __t9 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t9);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 26usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_20: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l1, host)?;
            l9 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 17usize)?;
    let __t10 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t10);
    }

    #[inline(never)]
    pub fn f_180cb8be3007(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_180cb8be3007_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0b6dd89fabd8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l2;
        } else {
            s_i32_0 = l1;
        }
    }
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l4 = l3;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l4));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l5 = l1;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            let __t1 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t1);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_10: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            l6 = l3;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_11: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, 3i32, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, 9i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l8 = s_i32_0;
            'blk_14: {
                if l8 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l3, host)?;
                } else {
                    s_i32_0 = l3;
                }
            }
            l9 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_15: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l3, host)?;
            l10 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_17: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l1, host)?;
            l11 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_19: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, s_i32_1, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 18usize)?;
                    l12 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 19usize)?;
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 24i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l14, 16u32, l12)?;
                    ops::i32_store(vm, 0, l14, 20u32, l13)?;
                    l15 = l14;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l1, s_i32_1, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l17 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 18usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l17, host)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 21usize)?;
                    let __t2 = s_i32_0;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
                }
            }
            l18 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_22: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = l2;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l1, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                            l20 = s_i32_0;
                            s_i32_0 = l20;
                        } else {
                            s_i32_0 = l2;
                        }
                    }
                }
            }
            l21 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l21));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 23usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_25: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l1, s_i32_1, host)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l23, host)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 21usize)?;
                    let __t3 = s_i32_0;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t3);
                }
            }
            l24 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 24usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_27: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 25usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l1, host)?;
            l25 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 26usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_28: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 27usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l0, s_i32_1);
        }
    }
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 28usize)?;
            let __t4 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 29usize)?;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_30: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
            l26 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 30usize)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 24i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l28, 16u32, l26)?;
            ops::i32_store(vm, 0, l28, 20u32, l27)?;
            l29 = l28;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 31usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_31: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 20usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l3, host)?;
            l30 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l30));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 32usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_32: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            l31 = l1;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 21usize)?;
    let __t5 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t5);
    }

    #[inline(never)]
    pub fn f_0b6dd89fabd8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0b6dd89fabd8_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_76bb826fb9d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_mul(ops::i64_extend_i32_u(s_i32_0), 2i64), host)?;
    l1 = s_i32_0;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 1i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_3: {
                l7 = l6;
                l8 = 4i32;
                'blk_4: {
                    if ops::i32_ge_u(l8, 8i32) != 0 {
                        l9 = 0i32;
                        l10 = 0i32;
                        l11 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                        l12 = s_i32_0;
                        ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                        ops::i32_store8(vm, 0, l12, 1u32, l10)?;
                        ops::i32_store8(vm, 0, l12, 2u32, l11)?;
                        s_i32_0 = l12;
                    } else {
                        l13 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
                        l14 = s_i32_0;
                        l15 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                        l16 = s_i32_0;
                        ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                        ops::i32_store8(vm, 0, l16, 1u32, l14)?;
                        ops::i32_store8(vm, 0, l16, 2u32, l15)?;
                        s_i32_0 = l16;
                    }
                }
                l17 = s_i32_0;
                l18 = 0i32;
                s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 1u32)?;
                    } else {
                        s_i32_0 = l18;
                    }
                }
                l19 = s_i32_0;
                l20 = ops::i32_and(ops::i32_and(l6, 15i32), 255i32);
                s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l19, 10i32, host)?;
                s_i32_0 = l1;
                'blk_6: {
                    if s_i32_1 != 0 {
                        s_i32_1 = ops::i32_and(ops::i32_add(48i32, l19), 255i32);
                    } else {
                        s_i32_1 = ops::i32_and(ops::i32_add(87i32, l19), 255i32);
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l20, 10i32, host)?;
                s_i32_0 = l1;
                'blk_7: {
                    if s_i32_1 != 0 {
                        s_i32_1 = ops::i32_and(ops::i32_add(48i32, l20), 255i32);
                    } else {
                        s_i32_1 = ops::i32_and(ops::i32_add(87i32, l20), 255i32);
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    l21 = s_i32_0;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_69a1a349c95f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 0i32;
            return Ok(l1);
        } else {
        }
    }
    l2 = l0;
    l3 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_2: {
        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l7)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l14, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
                    l15 = 95i64;
                    l16 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l17 = s_i32_1;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l17, host)?;
                }
            }
        }
    }
    l18 = s_i32_0;
    'blk_5: {
        if ops::i32_eqz(l18) != 0 {
            l19 = 0i32;
            return Ok(l19);
        } else {
        }
    }
    l20 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
    l22 = s_i32_0;
    l23 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l23, l22) != 0 {
                break 'blk_6;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
            l24 = s_i32_0;
            'blk_8: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l24, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l24, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l24, host)?;
                                l25 = 95i64;
                                l26 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l27 = s_i32_1;
                                ops::i64_store(vm, 0, l27, 0u32, l25)?;
                                ops::i64_store(vm, 0, l27, 8u32, l26)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l27, host)?;
                            }
                        }
                    }
                }
                l28 = s_i32_0;
                'blk_11: {
                    if ops::i32_eqz(l28) != 0 {
                        l29 = 0i32;
                        return Ok(l29);
                    } else {
                    }
                }
            }
            l23 = ops::i32_add(l23, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l30 = 1i32;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_4523214ae6ba_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = l1;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l2));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 22i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 95i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 109i32)?;
    ops::i32_store8(vm, 0, l4, 19u32, 51i32)?;
    ops::i32_store8(vm, 0, l4, 20u32, 120i32)?;
    ops::i32_store8(vm, 0, l4, 21u32, 95i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
    }

    #[inline(never)]
    pub fn f_4523214ae6ba(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4523214ae6ba_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_291b98f55667(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 0i32;
            return Ok(l1);
        } else {
        }
    }
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 4i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
                l7 = s_i32_0;
                l8 = 33i64;
                l9 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l10 = s_i32_1;
                ops::i64_store(vm, 0, l10, 0u32, l8)?;
                ops::i64_store(vm, 0, l10, 8u32, l9)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l10, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l11 = 126i64;
                        l12 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l13 = s_i32_1;
                        ops::i64_store(vm, 0, l13, 0u32, l11)?;
                        ops::i64_store(vm, 0, l13, 8u32, l12)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l13, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                l14 = 47i64;
                                l15 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l16 = s_i32_1;
                                ops::i64_store(vm, 0, l16, 0u32, l14)?;
                                ops::i64_store(vm, 0, l16, 8u32, l15)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l16, host)?;
                            }
                        }
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        l17 = 0i32;
                        return Ok(l17);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l18 = 1i32;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_c211b986ef37(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_gt_u(ops::i64_add(l1, 5i64), l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_3: {
                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 2i64), host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_4: {
                                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 3i64), host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l3)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l13 = s_i32_0;
    l14 = ops::i64_add(l1, 4i64);
    l15 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            'blk_8: {
                if ops::i64_lt_u(l14, l2) != 0 {
                    s_i32_0 = ops::i32_eqz(l15);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_6;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l14, host)?;
            l16 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l16, s_i32_1) != 0 {
                    l14 = ops::i64_add(l14, 1i64);
                    l15 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eq(l16, s_i32_1) != 0 {
                            l17 = l0;
                            l18 = ops::i64_add(l14, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                            'blk_11: {
                                if ops::i64_lt_u(l18, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l19 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
                                    l20 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l21 = s_i32_0;
                                    ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                                    s_i32_0 = l21;
                                } else {
                                    l22 = 0i32;
                                    l23 = 0i64;
                                    l24 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l25 = s_i32_0;
                                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                                    l26 = l25;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l27 = s_i32_0;
                                    ops::i32_store8(vm, 0, l27, 0u32, l22)?;
                                    ops::i32_store(vm, 0, l27, 4u32, l26)?;
                                    s_i32_0 = l27;
                                }
                            }
                            l28 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
                            'blk_12: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l29 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l30 = s_i32_0;
                                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                                    l31 = l30;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l32 = s_i32_0;
                                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                                    l33 = l32;
                                    l34 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l35 = s_i32_0;
                                    ops::i32_store(vm, 0, l35, 0u32, l31)?;
                                    ops::i32_store(vm, 0, l35, 4u32, l33)?;
                                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                    l36 = l35;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store8(vm, 0, l37, 0u32, l29)?;
                                    ops::i32_store(vm, 0, l37, 4u32, l36)?;
                                    l38 = l37;
                                    return Ok(l38);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                                    l39 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l13, l39, host)?;
                                }
                            }
                            l14 = ops::i64_add(l14, 2i64);
                        } else {
                            l40 = l0;
                            l41 = l14;
                            s_i32_1 = ops::i32_load(vm, 0, l40, 4u32)?;
                            'blk_13: {
                                if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l42 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l40, l41, host)?;
                                    l43 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                                    ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                    s_i32_0 = l44;
                                } else {
                                    l45 = 0i32;
                                    l46 = 0i64;
                                    l47 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l48 = s_i32_0;
                                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                                    l49 = l48;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l50 = s_i32_0;
                                    ops::i32_store8(vm, 0, l50, 0u32, l45)?;
                                    ops::i32_store(vm, 0, l50, 4u32, l49)?;
                                    s_i32_0 = l50;
                                }
                            }
                            l51 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l52 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l53 = s_i32_0;
                                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                                    l54 = l53;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                    l56 = l55;
                                    l57 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store(vm, 0, l58, 0u32, l54)?;
                                    ops::i32_store(vm, 0, l58, 4u32, l56)?;
                                    ops::i64_store(vm, 0, l58, 8u32, l57)?;
                                    l59 = l58;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l60 = s_i32_0;
                                    ops::i32_store8(vm, 0, l60, 0u32, l52)?;
                                    ops::i32_store(vm, 0, l60, 4u32, l59)?;
                                    l61 = l60;
                                    return Ok(l61);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                                    l62 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l13, l62, host)?;
                                }
                            }
                            l14 = ops::i64_add(l14, 1i64);
                        }
                    }
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    'blk_15: {
        if ops::i32_eqz(l15) != 0 {
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            l68 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l65)?;
            ops::i32_store(vm, 0, l69, 4u32, l67)?;
            ops::i64_store(vm, 0, l69, 8u32, l68)?;
            l70 = l69;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l71 = s_i32_0;
            ops::i32_store8(vm, 0, l71, 0u32, l63)?;
            ops::i32_store(vm, 0, l71, 4u32, l70)?;
            l72 = l71;
            return Ok(l72);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
    l73 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l73, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = l73;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l74, 16u32, 95i32)?;
            ops::i32_store8(vm, 0, l74, 17u32, 101i32)?;
            ops::i32_store8(vm, 0, l74, 18u32, 109i32)?;
            ops::i32_store8(vm, 0, l74, 19u32, 51i32)?;
            ops::i32_store8(vm, 0, l74, 20u32, 120i32)?;
            ops::i32_store8(vm, 0, l74, 21u32, 95i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l73, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l74, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
        }
    }
    l75 = s_i32_0;
    l76 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l77 = s_i32_0;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    l78 = l77;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l75, host)?;
    l79 = s_i32_0;
    l80 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, l78)?;
    ops::i32_store(vm, 0, l81, 4u32, l79)?;
    ops::i64_store(vm, 0, l81, 8u32, l80)?;
    l82 = l81;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l83 = s_i32_0;
    ops::i32_store8(vm, 0, l83, 0u32, l76)?;
    ops::i32_store(vm, 0, l83, 4u32, l82)?;
    l84 = l83;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_758c7770ca66_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, s_i32_2, host)?;
    let __t0 = l3;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_758c7770ca66(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_758c7770ca66_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8e04d3a78696(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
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
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = 1i32;
    l5 = 0i32;
    l6 = 0i32;
    l7 = 0i32;
    l8 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l10 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l11 = s_i32_0;
    ops::i32_store8(vm, 0, l11, 0u32, l6)?;
    ops::i32_store8(vm, 0, l11, 1u32, l7)?;
    ops::i32_store8(vm, 0, l11, 2u32, l8)?;
    ops::i32_store(vm, 0, l11, 4u32, l10)?;
    l12 = l11;
    l13 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    l17 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    l25 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l29 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    l33 = l32;
    l34 = 0i32;
    l35 = 0i32;
    l36 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    l38 = l37;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l39 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l39, 0u32, l36)?;
    ops::i32_store(vm, 0, l39, 4u32, l38)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, l34)?;
    ops::i32_store8(vm, 0, l41, 4u32, l35)?;
    ops::i32_store(vm, 0, l41, 8u32, l40)?;
    l42 = l41;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    l44 = l43;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    l46 = l45;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
    l48 = l47;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
    l50 = l49;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l51 = s_i32_0;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    l52 = l51;
    l53 = 0i64;
    l54 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    l56 = l55;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
    l58 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    l60 = l59;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 84i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, l5)?;
    ops::i32_store(vm, 0, l61, 4u32, l12)?;
    ops::i32_store(vm, 0, l61, 8u32, l15)?;
    ops::i32_store(vm, 0, l61, 12u32, l17)?;
    ops::i32_store(vm, 0, l61, 16u32, l19)?;
    ops::i32_store(vm, 0, l61, 20u32, l21)?;
    ops::i32_store(vm, 0, l61, 24u32, l23)?;
    ops::i32_store(vm, 0, l61, 28u32, l25)?;
    ops::i32_store(vm, 0, l61, 32u32, l27)?;
    ops::i32_store(vm, 0, l61, 36u32, l29)?;
    ops::i32_store(vm, 0, l61, 40u32, l31)?;
    ops::i32_store(vm, 0, l61, 44u32, l33)?;
    ops::i32_store(vm, 0, l61, 48u32, l42)?;
    ops::i32_store(vm, 0, l61, 52u32, l44)?;
    ops::i32_store(vm, 0, l61, 56u32, l46)?;
    ops::i32_store(vm, 0, l61, 60u32, l48)?;
    ops::i32_store(vm, 0, l61, 64u32, l50)?;
    ops::i32_store(vm, 0, l61, 68u32, l52)?;
    ops::i32_store(vm, 0, l61, 72u32, l56)?;
    ops::i32_store(vm, 0, l61, 76u32, l58)?;
    ops::i32_store(vm, 0, l61, 80u32, l60)?;
    l62 = l61;
    l63 = 0i64;
    l64 = 0i32;
    l65 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l66 = s_i32_0;
    ops::i64_store(vm, 0, l66, 0u32, l63)?;
    ops::i32_store(vm, 0, l66, 8u32, l64)?;
    ops::i32_store(vm, 0, l66, 12u32, l65)?;
    vm.deduct_1(host)?;
    l67 = l66;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, l62)?;
    ops::i32_store(vm, 0, l68, 4u32, l67)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, l3, host)?;
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, l4)?;
    ops::i32_store(vm, 0, l71, 4u32, l69)?;
    ops::i32_store(vm, 0, l71, 8u32, l70)?;
    l72 = l71;
    return Ok(l72);
    }

    #[inline(never)]
    pub fn f_1e6b3f0992ae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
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
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = ops::i64_add(l1, 1i64);
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = l2;
    l5 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l7 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                    l9 = l8;
                    l10 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    l12 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l7)?;
                    ops::i32_store(vm, 0, l13, 4u32, l12)?;
                    l14 = l13;
                    return Ok(l14);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
            l16 = s_i32_0;
            l17 = 92i64;
            l18 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l19, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                } else {
                    l20 = 40i64;
                    l21 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_1;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l22, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l5 = ops::i32_add(l5, 1i32);
                            l4 = ops::i64_add(l4, 1i64);
                        } else {
                            l23 = 41i64;
                            l24 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l25 = s_i32_1;
                            ops::i64_store(vm, 0, l25, 0u32, l23)?;
                            ops::i64_store(vm, 0, l25, 8u32, l24)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l25, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    l5 = ops::i32_sub(l5, 1i32);
                                    'blk_7: {
                                        if ops::i32_eq(l5, 0i32) != 0 {
                                            l26 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l0, l2, l4, host)?;
                                            l27 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                                            'blk_8: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l28 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l29 = s_i32_0;
                                                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                                    l30 = l29;
                                                    l31 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l32 = s_i32_0;
                                                    ops::i32_store(vm, 0, l32, 0u32, l30)?;
                                                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                                    l33 = l32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l34 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l34, 0u32, l28)?;
                                                    ops::i32_store(vm, 0, l34, 4u32, l33)?;
                                                    l35 = l34;
                                                    return Ok(l35);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                            l36 = s_i32_0;
                                            l37 = ops::i64_add(l4, 1i64);
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l38 = s_i32_0;
                                            ops::i32_store(vm, 0, l38, 0u32, l36)?;
                                            ops::i64_store(vm, 0, l38, 8u32, l37)?;
                                            l39 = l38;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l40 = s_i32_0;
                                            ops::i32_store8(vm, 0, l40, 0u32, l26)?;
                                            ops::i32_store(vm, 0, l40, 4u32, l39)?;
                                            l41 = l40;
                                            return Ok(l41);
                                        } else {
                                            l4 = ops::i64_add(l4, 1i64);
                                        }
                                    }
                                } else {
                                    l4 = ops::i64_add(l4, 1i64);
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
    l42 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    l44 = l43;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i32_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    l47 = l46;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l48 = s_i32_0;
    ops::i32_store8(vm, 0, l48, 0u32, l42)?;
    ops::i32_store(vm, 0, l48, 4u32, l47)?;
    l49 = l48;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_65efbe0fe638(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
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
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = l1;
    l4 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l6 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l7 = s_i32_0;
                    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
                    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
                    l8 = l7;
                    l9 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    l11 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l6)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    l13 = l12;
                    return Ok(l13);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l14, host)?;
            l15 = s_i32_0;
            l16 = 92i64;
            l17 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l18, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l3 = ops::i64_add(l3, 2i64);
                } else {
                    l19 = 123i64;
                    l20 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l21 = s_i32_1;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l21, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l4 = ops::i32_add(l4, 1i32);
                            l3 = ops::i64_add(l3, 1i64);
                        } else {
                            l22 = 125i64;
                            l23 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l24 = s_i32_1;
                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l24, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    l4 = ops::i32_sub(l4, 1i32);
                                    'blk_7: {
                                        if ops::i32_eq(l4, 0i32) != 0 {
                                            l25 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l0, l1, l3, host)?;
                                            l26 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                                            'blk_8: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l27 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l28 = s_i32_0;
                                                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                                                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                                                    l29 = l28;
                                                    l30 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l31 = s_i32_0;
                                                    ops::i32_store(vm, 0, l31, 0u32, l29)?;
                                                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                                                    l32 = l31;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l33 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l33, 0u32, l27)?;
                                                    ops::i32_store(vm, 0, l33, 4u32, l32)?;
                                                    l34 = l33;
                                                    return Ok(l34);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                                            l35 = s_i32_0;
                                            l36 = ops::i64_add(l3, 1i64);
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l37 = s_i32_0;
                                            ops::i32_store(vm, 0, l37, 0u32, l35)?;
                                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                            l38 = l37;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l39 = s_i32_0;
                                            ops::i32_store8(vm, 0, l39, 0u32, l25)?;
                                            ops::i32_store(vm, 0, l39, 4u32, l38)?;
                                            l40 = l39;
                                            return Ok(l40);
                                        } else {
                                            l3 = ops::i64_add(l3, 1i64);
                                        }
                                    }
                                } else {
                                    l3 = ops::i64_add(l3, 1i64);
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
    l41 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    l43 = l42;
    l44 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, l43)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    l46 = l45;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l47 = s_i32_0;
    ops::i32_store8(vm, 0, l47, 0u32, l41)?;
    ops::i32_store(vm, 0, l47, 4u32, l46)?;
    l48 = l47;
    return Ok(l48);
    }

    #[inline(never)]
    pub fn f_09530153916d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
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
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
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
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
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
    let mut l101: i32 = 0i32;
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
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = ops::i64_add(l2, 1i64);
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    l6 = l4;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l5)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l6 = l5;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l8, host)?;
                    l9 = 39i64;
                    l10 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l11 = s_i32_1;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l11, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l0, l4, l6, host)?;
                            l12 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                                    l13 = s_i32_0;
                                    s_i32_0 = l13;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l14 = s_i32_0;
                                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                                    s_i32_0 = l14;
                                }
                            }
                            l15 = s_i32_0;
                            'blk_6: {
                                if l3 != 0 {
                                    l16 = 16i32;
                                    l17 = 0i32;
                                    l18 = 0i32;
                                    l19 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l20 = s_i32_0;
                                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                                    l21 = l20;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l22 = s_i32_0;
                                    ops::i32_store8(vm, 0, l22, 0u32, l17)?;
                                    ops::i32_store8(vm, 0, l22, 1u32, l18)?;
                                    ops::i32_store8(vm, 0, l22, 2u32, l19)?;
                                    ops::i32_store(vm, 0, l22, 4u32, l21)?;
                                    l23 = l22;
                                    l24 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l25 = s_i32_0;
                                    ops::i32_store(vm, 0, l25, 0u32, l24)?;
                                    l26 = l25;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l27 = s_i32_0;
                                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                    l28 = l27;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                    l30 = l29;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l31 = s_i32_0;
                                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                                    l32 = l31;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l33 = s_i32_0;
                                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                    l34 = l33;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l35 = s_i32_0;
                                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                    l36 = l35;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                                    l38 = l37;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l39 = s_i32_0;
                                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                                    l40 = l39;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l41 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                                    l42 = l41;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l43 = s_i32_0;
                                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                                    l44 = l43;
                                    l45 = 0i32;
                                    l46 = 0i32;
                                    l47 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l48 = s_i32_0;
                                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                    l49 = l48;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l50 = s_i32_0;
                                    ops::i32_store8(vm, 0, l50, 0u32, l47)?;
                                    ops::i32_store(vm, 0, l50, 4u32, l49)?;
                                    l51 = l50;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l52 = s_i32_0;
                                    ops::i32_store(vm, 0, l52, 0u32, l45)?;
                                    ops::i32_store8(vm, 0, l52, 4u32, l46)?;
                                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                                    l53 = l52;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l54 = s_i32_0;
                                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                    l55 = l54;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                    l57 = l56;
                                    l58 = l15;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l59 = s_i32_0;
                                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                                    l60 = l59;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                                    l62 = l61;
                                    l63 = 0i64;
                                    l64 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l65 = s_i32_0;
                                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                                    l66 = l65;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l67 = s_i32_0;
                                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                                    l68 = l67;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l69 = s_i32_0;
                                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                                    l70 = l69;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 84i32, host)?;
                                    l71 = s_i32_0;
                                    ops::i32_store(vm, 0, l71, 0u32, l16)?;
                                    ops::i32_store(vm, 0, l71, 4u32, l23)?;
                                    ops::i32_store(vm, 0, l71, 8u32, l26)?;
                                    ops::i32_store(vm, 0, l71, 12u32, l28)?;
                                    ops::i32_store(vm, 0, l71, 16u32, l30)?;
                                    ops::i32_store(vm, 0, l71, 20u32, l32)?;
                                    ops::i32_store(vm, 0, l71, 24u32, l34)?;
                                    ops::i32_store(vm, 0, l71, 28u32, l36)?;
                                    ops::i32_store(vm, 0, l71, 32u32, l38)?;
                                    ops::i32_store(vm, 0, l71, 36u32, l40)?;
                                    ops::i32_store(vm, 0, l71, 40u32, l42)?;
                                    ops::i32_store(vm, 0, l71, 44u32, l44)?;
                                    ops::i32_store(vm, 0, l71, 48u32, l53)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l71, 52u32, l55)?;
                                    ops::i32_store(vm, 0, l71, 56u32, l57)?;
                                    ops::i32_store(vm, 0, l71, 60u32, l58)?;
                                    ops::i32_store(vm, 0, l71, 64u32, l60)?;
                                    ops::i32_store(vm, 0, l71, 68u32, l62)?;
                                    ops::i32_store(vm, 0, l71, 72u32, l66)?;
                                    ops::i32_store(vm, 0, l71, 76u32, l68)?;
                                    ops::i32_store(vm, 0, l71, 80u32, l70)?;
                                    s_i32_0 = l71;
                                } else {
                                    l72 = 15i32;
                                    l73 = 0i32;
                                    l74 = 0i32;
                                    l75 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                    l77 = l76;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l78 = s_i32_0;
                                    ops::i32_store8(vm, 0, l78, 0u32, l73)?;
                                    ops::i32_store8(vm, 0, l78, 1u32, l74)?;
                                    ops::i32_store8(vm, 0, l78, 2u32, l75)?;
                                    ops::i32_store(vm, 0, l78, 4u32, l77)?;
                                    l79 = l78;
                                    l80 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l81 = s_i32_0;
                                    ops::i32_store(vm, 0, l81, 0u32, l80)?;
                                    l82 = l81;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l83 = s_i32_0;
                                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                                    l84 = l83;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                                    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                                    l86 = l85;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l87 = s_i32_0;
                                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                                    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                                    l88 = l87;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                    l90 = l89;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l91 = s_i32_0;
                                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                    l92 = l91;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l93 = s_i32_0;
                                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                                    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                                    l94 = l93;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l95 = s_i32_0;
                                    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                                    ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                                    l96 = l95;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l97 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                    l98 = l97;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                                    l100 = l99;
                                    l101 = 0i32;
                                    l102 = 0i32;
                                    l103 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l104 = s_i32_0;
                                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                                    ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                                    l105 = l104;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l106 = s_i32_0;
                                    ops::i32_store8(vm, 0, l106, 0u32, l103)?;
                                    ops::i32_store(vm, 0, l106, 4u32, l105)?;
                                    l107 = l106;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store(vm, 0, l108, 0u32, l101)?;
                                    ops::i32_store8(vm, 0, l108, 4u32, l102)?;
                                    ops::i32_store(vm, 0, l108, 8u32, l107)?;
                                    l109 = l108;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l110 = s_i32_0;
                                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                                    l111 = l110;
                                    l112 = l15;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l113 = s_i32_0;
                                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                    l114 = l113;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l115 = s_i32_0;
                                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                                    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                                    l116 = l115;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l117 = s_i32_0;
                                    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                                    ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                                    l118 = l117;
                                    l119 = 0i64;
                                    l120 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l121 = s_i32_0;
                                    ops::i64_store(vm, 0, l121, 0u32, l119)?;
                                    ops::i64_store(vm, 0, l121, 8u32, l120)?;
                                    l122 = l121;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l123 = s_i32_0;
                                    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                                    ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                                    l124 = l123;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l125 = s_i32_0;
                                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                                    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                                    l126 = l125;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 84i32, host)?;
                                    l127 = s_i32_0;
                                    ops::i32_store(vm, 0, l127, 0u32, l72)?;
                                    ops::i32_store(vm, 0, l127, 4u32, l79)?;
                                    ops::i32_store(vm, 0, l127, 8u32, l82)?;
                                    ops::i32_store(vm, 0, l127, 12u32, l84)?;
                                    ops::i32_store(vm, 0, l127, 16u32, l86)?;
                                    ops::i32_store(vm, 0, l127, 20u32, l88)?;
                                    ops::i32_store(vm, 0, l127, 24u32, l90)?;
                                    ops::i32_store(vm, 0, l127, 28u32, l92)?;
                                    ops::i32_store(vm, 0, l127, 32u32, l94)?;
                                    ops::i32_store(vm, 0, l127, 36u32, l96)?;
                                    ops::i32_store(vm, 0, l127, 40u32, l98)?;
                                    ops::i32_store(vm, 0, l127, 44u32, l100)?;
                                    ops::i32_store(vm, 0, l127, 48u32, l109)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l127, 52u32, l111)?;
                                    ops::i32_store(vm, 0, l127, 56u32, l112)?;
                                    ops::i32_store(vm, 0, l127, 60u32, l114)?;
                                    ops::i32_store(vm, 0, l127, 64u32, l116)?;
                                    ops::i32_store(vm, 0, l127, 68u32, l118)?;
                                    ops::i32_store(vm, 0, l127, 72u32, l122)?;
                                    ops::i32_store(vm, 0, l127, 76u32, l124)?;
                                    ops::i32_store(vm, 0, l127, 80u32, l126)?;
                                    s_i32_0 = l127;
                                }
                            }
                            l128 = s_i32_0;
                            l129 = 0i32;
                            l130 = l128;
                            s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 6usize, l0, l1, ops::i64_add(l6, 1i64), host)?;
                            l131 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l132 = s_i32_0;
                            ops::i32_store(vm, 0, l132, 0u32, l130)?;
                            ops::i32_store(vm, 0, l132, 4u32, l131)?;
                            l133 = l132;
                            l134 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l135 = s_i32_0;
                            ops::i32_store(vm, 0, l135, 0u32, l134)?;
                            l136 = l135;
                            l137 = 0i64;
                            l138 = 0i64;
                            l139 = 0i32;
                            l140 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l141 = s_i32_0;
                            ops::i64_store(vm, 0, l141, 0u32, l137)?;
                            ops::i64_store(vm, 0, l141, 8u32, l138)?;
                            ops::i32_store(vm, 0, l141, 16u32, l139)?;
                            ops::i32_store(vm, 0, l141, 20u32, l140)?;
                            l142 = l141;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l143 = s_i32_0;
                            ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
                            ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
                            l144 = l143;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l145 = s_i32_0;
                            ops::i32_store(vm, 0, l145, 0u32, l136)?;
                            ops::i32_store(vm, 0, l145, 4u32, l142)?;
                            ops::i32_store(vm, 0, l145, 8u32, l144)?;
                            l146 = l145;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l147 = s_i32_0;
                            ops::i32_store(vm, 0, l147, 0u32, l129)?;
                            ops::i32_store(vm, 0, l147, 4u32, l133)?;
                            ops::i32_store(vm, 0, l147, 8u32, l146)?;
                            l148 = l147;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l148));
                        } else {
                            l6 = ops::i64_add(l6, 1i64);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l149 = 4i32;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
    l150 = s_i32_3;
    ops::i32_store(vm, 0, l150, 0u32, l149)?;
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = l5;
    let __t3 = l150;
    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t0, __t1, __t2, __t3);
    }

    #[inline(never)]
    pub fn f_09530153916d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_09530153916d_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_172ab1219de3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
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
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l4 = s_i32_0;
    l5 = ops::i64_add(l2, 1i64);
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i32_eqz(l6) != 0 {
                    s_i32_0 = ops::i64_lt_u(l5, l3);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l5 = l3;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
                    l9 = s_i32_0;
                    l10 = 34i64;
                    l11 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l12 = s_i32_1;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l12, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l6 = 1i32;
                            l5 = ops::i64_add(l5, 1i64);
                        } else {
                            l13 = 92i64;
                            l14 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l15 = s_i32_1;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l15, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l5, host)?;
                                    l16 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
                                    'blk_7: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l17 = 6i32;
                                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                            l18 = s_i32_3;
                                            ops::i32_store(vm, 0, l18, 0u32, l17)?;
                                            let __t0 = l0;
                                            let __t1 = l1;
                                            let __t2 = ops::i64_add(l5, 2i64);
                                            let __t3 = l18;
                                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t0, __t1, __t2, __t3);
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                                            l19 = s_i32_0;
                                            s_i32_1 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
                                            l5 = s_i64_0;
                                        }
                                    }
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l8, host)?;
                                    l20 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                                    'blk_8: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l21 = 6i32;
                                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                            l22 = s_i32_3;
                                            ops::i32_store(vm, 0, l22, 0u32, l21)?;
                                            let __t4 = l0;
                                            let __t5 = l1;
                                            let __t6 = ops::i64_add(l5, 1i64);
                                            let __t7 = l22;
                                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t4, __t5, __t6, __t7);
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 1u32)?;
                                            l23 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, l23, host)?;
                                            l5 = ops::i64_add(l5, 1i64);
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l4, host)?;
    l24 = s_i32_0;
    'blk_9: {
        if ops::i32_eqz(l6) != 0 {
            l25 = 4i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l26 = s_i32_3;
            ops::i32_store(vm, 0, l26, 0u32, l25)?;
            let __t8 = l0;
            let __t9 = l1;
            let __t10 = l3;
            let __t11 = l26;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t8, __t9, __t10, __t11);
        } else {
            l27 = 0i32;
            l28 = 14i32;
            l29 = 0i32;
            l30 = 0i32;
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l29)?;
            ops::i32_store8(vm, 0, l34, 1u32, l30)?;
            ops::i32_store8(vm, 0, l34, 2u32, l31)?;
            ops::i32_store(vm, 0, l34, 4u32, l33)?;
            l35 = l34;
            l36 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l36)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            l54 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            l57 = 0i32;
            l58 = 0i32;
            l59 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            l61 = l60;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l62 = s_i32_0;
            ops::i32_store8(vm, 0, l62, 0u32, l59)?;
            ops::i32_store(vm, 0, l62, 4u32, l61)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, l57)?;
            ops::i32_store8(vm, 0, l64, 4u32, l58)?;
            ops::i32_store(vm, 0, l64, 8u32, l63)?;
            l65 = l64;
            l66 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            l70 = l69;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            l72 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            l74 = l73;
            l75 = 0i64;
            l76 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i64_store(vm, 0, l77, 0u32, l75)?;
            ops::i64_store(vm, 0, l77, 8u32, l76)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            l80 = l79;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l82 = l81;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 84i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, l28)?;
            ops::i32_store(vm, 0, l83, 4u32, l35)?;
            ops::i32_store(vm, 0, l83, 8u32, l38)?;
            ops::i32_store(vm, 0, l83, 12u32, l40)?;
            ops::i32_store(vm, 0, l83, 16u32, l42)?;
            ops::i32_store(vm, 0, l83, 20u32, l44)?;
            ops::i32_store(vm, 0, l83, 24u32, l46)?;
            ops::i32_store(vm, 0, l83, 28u32, l48)?;
            ops::i32_store(vm, 0, l83, 32u32, l50)?;
            ops::i32_store(vm, 0, l83, 36u32, l52)?;
            ops::i32_store(vm, 0, l83, 40u32, l54)?;
            ops::i32_store(vm, 0, l83, 44u32, l56)?;
            ops::i32_store(vm, 0, l83, 48u32, l65)?;
            ops::i32_store(vm, 0, l83, 52u32, l66)?;
            ops::i32_store(vm, 0, l83, 56u32, l68)?;
            ops::i32_store(vm, 0, l83, 60u32, l70)?;
            ops::i32_store(vm, 0, l83, 64u32, l72)?;
            ops::i32_store(vm, 0, l83, 68u32, l74)?;
            ops::i32_store(vm, 0, l83, 72u32, l78)?;
            ops::i32_store(vm, 0, l83, 76u32, l80)?;
            ops::i32_store(vm, 0, l83, 80u32, l82)?;
            l84 = l83;
            s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 11usize, l0, l1, l5, host)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l84)?;
            ops::i32_store(vm, 0, l86, 4u32, l85)?;
            vm.deduct_1(host)?;
            l87 = l86;
            l88 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, l88)?;
            l90 = l89;
            l91 = 0i64;
            l92 = 0i64;
            l93 = 0i32;
            l94 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l95 = s_i32_0;
            ops::i64_store(vm, 0, l95, 0u32, l91)?;
            ops::i64_store(vm, 0, l95, 8u32, l92)?;
            ops::i32_store(vm, 0, l95, 16u32, l93)?;
            ops::i32_store(vm, 0, l95, 20u32, l94)?;
            l96 = l95;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            l98 = l97;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, l90)?;
            ops::i32_store(vm, 0, l99, 4u32, l96)?;
            ops::i32_store(vm, 0, l99, 8u32, l98)?;
            l100 = l99;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, l27)?;
            ops::i32_store(vm, 0, l101, 4u32, l87)?;
            ops::i32_store(vm, 0, l101, 8u32, l100)?;
            s_i32_0 = l101;
        }
    }
    l102 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l102));
    }

    #[inline(never)]
    pub fn f_172ab1219de3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_172ab1219de3_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_39fe7ed02948_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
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
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    let mut l70: i32 = 0i32;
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
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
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
    let mut l101: i32 = 0i32;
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
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if l3 != 0 {
            l4 = 34i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 39i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l11 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 2i64, host)?;
    l12 = s_i32_0;
    l13 = ops::i64_add(l2, 1i64);
    l14 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            'blk_4: {
                if ops::i32_eqz(l14) != 0 {
                    s_i32_0 = ops::i64_lt_u(l13, l11);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l13 = l11;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l16, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l10, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l14 = 1i32;
                            l13 = ops::i64_add(l13, 1i64);
                        } else {
                            'blk_7: {
                                if l3 != 0 {
                                    l18 = 92i64;
                                    l19 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l20 = s_i32_1;
                                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l20, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l13, host)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                                    'blk_9: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l22 = 6i32;
                                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
                                            l23 = s_i32_3;
                                            ops::i32_store(vm, 0, l23, 0u32, l22)?;
                                            let __t0 = l0;
                                            let __t1 = l1;
                                            let __t2 = ops::i64_add(l13, 2i64);
                                            let __t3 = l23;
                                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t0, __t1, __t2, __t3);
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                                            l24 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l24, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l12, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l24, 8u32)?;
                                            l13 = s_i64_0;
                                        }
                                    }
                                } else {
                                    'blk_10: {
                                        if l3 != 0 {
                                            l25 = 64i64;
                                            l26 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l27 = s_i32_1;
                                            ops::i64_store(vm, 0, l27, 0u32, l25)?;
                                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l27, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l13, host)?;
                                            l28 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
                                            'blk_12: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l29 = 7i32;
                                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
                                                    l30 = s_i32_3;
                                                    ops::i32_store(vm, 0, l30, 0u32, l29)?;
                                                    let __t4 = l0;
                                                    let __t5 = l1;
                                                    let __t6 = ops::i64_add(l13, 2i64);
                                                    let __t7 = l30;
                                                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t4, __t5, __t6, __t7);
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                                                    l31 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l12, s_i32_1, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
                                                    l13 = s_i64_0;
                                                }
                                            }
                                        } else {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l12, l16, host)?;
                                            l13 = ops::i64_add(l13, 1i64);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l12, host)?;
    l32 = s_i32_0;
    'blk_13: {
        if ops::i32_eqz(l14) != 0 {
            l33 = 4i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            l34 = s_i32_3;
            ops::i32_store(vm, 0, l34, 0u32, l33)?;
            let __t8 = l0;
            let __t9 = l1;
            let __t10 = l11;
            let __t11 = l34;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t8, __t9, __t10, __t11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    'blk_14: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l35 = 8i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            l36 = s_i32_3;
            ops::i32_store(vm, 0, l36, 0u32, l35)?;
            let __t12 = l0;
            let __t13 = l1;
            let __t14 = l13;
            let __t15 = l36;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t12, __t13, __t14, __t15);
        } else {
        }
    }
    l37 = l32;
    l38 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l37, 4u32)?;
    'blk_15: {
        if ops::i64_lt_u(l38, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l39 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l37, l38, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l39)?;
            ops::i32_store(vm, 0, l41, 4u32, l40)?;
            s_i32_0 = l41;
        } else {
            l42 = 0i32;
            l43 = 0i64;
            l44 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i64_store(vm, 0, l45, 0u32, l43)?;
            ops::i64_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l42)?;
            ops::i32_store(vm, 0, l47, 4u32, l46)?;
            s_i32_0 = l47;
        }
    }
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
    'blk_16: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l49 = 8i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            l50 = s_i32_3;
            ops::i32_store(vm, 0, l50, 0u32, l49)?;
            let __t16 = l0;
            let __t17 = l1;
            let __t18 = l13;
            let __t19 = l50;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t16, __t17, __t18, __t19);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
            l51 = s_i32_0;
            l52 = 0i32;
            l53 = 19i32;
            l54 = 0i32;
            l55 = 0i32;
            l56 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l54)?;
            ops::i32_store8(vm, 0, l59, 1u32, l55)?;
            ops::i32_store8(vm, 0, l59, 2u32, l56)?;
            ops::i32_store(vm, 0, l59, 4u32, l58)?;
            l60 = l59;
            l61 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, l61)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            l69 = l68;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            l71 = l70;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            l73 = l72;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            l77 = l76;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            l81 = l80;
            l82 = 0i32;
            l83 = 0i32;
            l84 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            l86 = l85;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l87 = s_i32_0;
            ops::i32_store8(vm, 0, l87, 0u32, l84)?;
            ops::i32_store(vm, 0, l87, 4u32, l86)?;
            l88 = l87;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, l82)?;
            ops::i32_store8(vm, 0, l89, 4u32, l83)?;
            ops::i32_store(vm, 0, l89, 8u32, l88)?;
            l90 = l89;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            l92 = l91;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            l94 = l93;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l95 = s_i32_0;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            l96 = l95;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            l98 = l97;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            l100 = l99;
            l101 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            l103 = l102;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l104 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            l105 = l104;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 84i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, l53)?;
            ops::i32_store(vm, 0, l106, 4u32, l60)?;
            ops::i32_store(vm, 0, l106, 8u32, l63)?;
            ops::i32_store(vm, 0, l106, 12u32, l65)?;
            ops::i32_store(vm, 0, l106, 16u32, l67)?;
            ops::i32_store(vm, 0, l106, 20u32, l69)?;
            ops::i32_store(vm, 0, l106, 24u32, l71)?;
            ops::i32_store(vm, 0, l106, 28u32, l73)?;
            ops::i32_store(vm, 0, l106, 32u32, l75)?;
            ops::i32_store(vm, 0, l106, 36u32, l77)?;
            ops::i32_store(vm, 0, l106, 40u32, l79)?;
            ops::i32_store(vm, 0, l106, 44u32, l81)?;
            ops::i32_store(vm, 0, l106, 48u32, l90)?;
            ops::i32_store(vm, 0, l106, 52u32, l92)?;
            ops::i32_store(vm, 0, l106, 56u32, l94)?;
            ops::i32_store(vm, 0, l106, 60u32, l96)?;
            ops::i32_store(vm, 0, l106, 64u32, l98)?;
            ops::i32_store(vm, 0, l106, 68u32, l100)?;
            ops::i32_store(vm, 0, l106, 72u32, l101)?;
            ops::i32_store(vm, 0, l106, 76u32, l103)?;
            ops::i32_store(vm, 0, l106, 80u32, l105)?;
            l107 = l106;
            s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 12usize, l0, l1, l13, host)?;
            l108 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, l107)?;
            ops::i32_store(vm, 0, l109, 4u32, l108)?;
            l110 = l109;
            l111 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            l112 = s_i32_0;
            ops::i32_store(vm, 0, l112, 0u32, l111)?;
            l113 = l112;
            l114 = 0i64;
            l115 = 0i64;
            l116 = 0i32;
            l117 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l118 = s_i32_0;
            ops::i64_store(vm, 0, l118, 0u32, l114)?;
            ops::i64_store(vm, 0, l118, 8u32, l115)?;
            ops::i32_store(vm, 0, l118, 16u32, l116)?;
            ops::i32_store(vm, 0, l118, 20u32, l117)?;
            l119 = l118;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            l121 = l120;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l122 = s_i32_0;
            ops::i32_store(vm, 0, l122, 0u32, l113)?;
            ops::i32_store(vm, 0, l122, 4u32, l119)?;
            ops::i32_store(vm, 0, l122, 8u32, l121)?;
            l123 = l122;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, l52)?;
            ops::i32_store(vm, 0, l124, 4u32, l110)?;
            ops::i32_store(vm, 0, l124, 8u32, l123)?;
            s_i32_0 = l124;
        }
    }
    l125 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l125));
    }

    #[inline(never)]
    pub fn f_39fe7ed02948(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_39fe7ed02948_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0bbb5bc4e3bf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
            l5 = s_i32_0;
            l6 = 36i64;
            l7 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l8, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l9 = l5;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
                    'blk_3: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 0i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                            l10 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l10, host)?;
                            l11 = 40i64;
                            l12 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l13 = s_i32_1;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l13, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l1, 1i64), host)?;
                                }
                            }
                        }
                    }
                } else {
                    l14 = 123i64;
                    l15 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l16 = s_i32_1;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l16, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l17 = l5;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
                            'blk_6: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = 0i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                                    l18 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l18, host)?;
                                    l19 = 36i64;
                                    l20 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l21 = s_i32_1;
                                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l21, host)?;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    l22 = s_i32_0;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_c48e14c326a9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    l5 = l4;
    l6 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    l9 = 6i32;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
    l10 = s_i32_3;
    ops::i32_store(vm, 0, l10, 0u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, l3)?;
    ops::i32_store(vm, 0, l12, 4u32, l8)?;
    ops::i32_store(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_26be619dc04a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    l5 = l4;
    l6 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    l9 = 7i32;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
    l10 = s_i32_3;
    ops::i32_store(vm, 0, l10, 0u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, l3)?;
    ops::i32_store(vm, 0, l12, 4u32, l8)?;
    ops::i32_store(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_7ae619cde2d3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l4 = s_i32_0;
    l5 = l2;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i32_eqz(l6) != 0 {
                    s_i32_0 = ops::i64_lt_u(l5, l3);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = l8;
                } else {
                    l9 = 1114112i64;
                    l10 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l11 = s_i32_0;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = l11;
                }
            }
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l5, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l14 = 34i64;
                    l15 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l16 = s_i32_1;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l16, host)?;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l6 = 1i32;
                } else {
                    l17 = 92i64;
                    l18 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l19 = s_i32_1;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l19, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l5, host)?;
                            l20 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    let __t0 = l0;
                                    let __t1 = l1;
                                    let __t2 = ops::i64_add(l5, 2i64);
                                    return dispatch.tail_step_p_i32_i32_i64_ret_i32(c_map, 8usize, __t0, __t1, __t2);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                                    l21 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l21, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
                                    l5 = s_i64_0;
                                }
                            }
                        } else {
                            l22 = 64i64;
                            l23 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l24 = s_i32_1;
                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l24, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l5, host)?;
                                    l25 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
                                    'blk_10: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            let __t3 = l0;
                                            let __t4 = l1;
                                            let __t5 = ops::i64_add(l5, 2i64);
                                            return dispatch.tail_step_p_i32_i32_i64_ret_i32(c_map, 11usize, __t3, __t4, __t5);
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                                            l26 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l26, 8u32)?;
                                            l5 = s_i64_0;
                                        }
                                    }
                                } else {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, l12, host)?;
                                    l5 = ops::i64_add(l5, 1i64);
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
    l27 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l4, host)?;
    l28 = s_i32_0;
    l29 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    l31 = l30;
    l32 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
    l33 = s_i32_0;
    ops::i32_store(vm, 0, l33, 0u32, l32)?;
    l34 = l33;
    l35 = 0i64;
    l36 = 0i64;
    l37 = 0i32;
    l38 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l39 = s_i32_0;
    ops::i64_store(vm, 0, l39, 0u32, l35)?;
    ops::i64_store(vm, 0, l39, 8u32, l36)?;
    ops::i32_store(vm, 0, l39, 16u32, l37)?;
    ops::i32_store(vm, 0, l39, 20u32, l38)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    l42 = l41;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l43 = s_i32_0;
    ops::i32_store(vm, 0, l43, 0u32, l34)?;
    ops::i32_store(vm, 0, l43, 4u32, l40)?;
    ops::i32_store(vm, 0, l43, 8u32, l42)?;
    l44 = l43;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, l27)?;
    ops::i32_store(vm, 0, l45, 4u32, l31)?;
    ops::i32_store(vm, 0, l45, 8u32, l44)?;
    l46 = l45;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l46));
    }

    #[inline(never)]
    pub fn f_7ae619cde2d3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7ae619cde2d3_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ee3195937195(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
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
    let mut l23: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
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
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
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
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        }
    }
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
    l9 = 123i64;
    l10 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_1;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l11, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l2, 1i64), host)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l13 = 1i32;
                    l14 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    l16 = l15;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    l18 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, l14)?;
                    ops::i32_store(vm, 0, l21, 4u32, l16)?;
                    ops::i32_store(vm, 0, l21, 8u32, l18)?;
                    ops::i32_store(vm, 0, l21, 12u32, l20)?;
                    l22 = l21;
                    l23 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    l26 = 15i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l27 = s_i32_3;
                    ops::i32_store(vm, 0, l27, 0u32, l26)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l1, l2, l27, host)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, l13)?;
                    ops::i32_store(vm, 0, l29, 4u32, l25)?;
                    ops::i32_store(vm, 0, l29, 8u32, l28)?;
                    s_i32_0 = l29;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                    l30 = s_i32_0;
                    l31 = 0i32;
                    l32 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l32)?;
                    ops::i32_store(vm, 0, l38, 4u32, l34)?;
                    ops::i32_store(vm, 0, l38, 8u32, l36)?;
                    ops::i32_store(vm, 0, l38, 12u32, l37)?;
                    l39 = l38;
                    s_i64_0 = ops::i64_load(vm, 0, l30, 8u32)?;
                    l40 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    l43 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l43)?;
                    l45 = l44;
                    l46 = 0i64;
                    l47 = 0i64;
                    l48 = 0i32;
                    l49 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l50 = s_i32_0;
                    ops::i64_store(vm, 0, l50, 0u32, l46)?;
                    ops::i64_store(vm, 0, l50, 8u32, l47)?;
                    ops::i32_store(vm, 0, l50, 16u32, l48)?;
                    ops::i32_store(vm, 0, l50, 20u32, l49)?;
                    l51 = l50;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    l53 = l52;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, l45)?;
                    ops::i32_store(vm, 0, l54, 4u32, l51)?;
                    ops::i32_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l31)?;
                    ops::i32_store(vm, 0, l56, 4u32, l42)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    s_i32_0 = l56;
                }
            }
        } else {
            l57 = ops::i64_add(l2, 1i64);
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l57, host)?;
            l58 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l59 = 1i32;
                    l60 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    l64 = l63;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, l60)?;
                    ops::i32_store(vm, 0, l67, 4u32, l62)?;
                    ops::i32_store(vm, 0, l67, 8u32, l64)?;
                    ops::i32_store(vm, 0, l67, 12u32, l66)?;
                    l68 = l67;
                    l69 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    l72 = 4i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l73 = s_i32_3;
                    ops::i32_store(vm, 0, l73, 0u32, l72)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l1, l57, l73, host)?;
                    l74 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, l59)?;
                    ops::i32_store(vm, 0, l75, 4u32, l71)?;
                    ops::i32_store(vm, 0, l75, 8u32, l74)?;
                    s_i32_0 = l75;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                    l76 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l76, host)?;
                    l77 = 40i64;
                    l78 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l79 = s_i32_1;
                    ops::i64_store(vm, 0, l79, 0u32, l77)?;
                    ops::i64_store(vm, 0, l79, 8u32, l78)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l79, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l57, host)?;
                            l80 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l80, 0u32)?;
                            'blk_6: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l81 = 1i32;
                                    l82 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l83 = s_i32_0;
                                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                                    l84 = l83;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                                    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                                    l86 = l85;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l87 = s_i32_0;
                                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                                    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                                    l88 = l87;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, l82)?;
                                    ops::i32_store(vm, 0, l89, 4u32, l84)?;
                                    ops::i32_store(vm, 0, l89, 8u32, l86)?;
                                    ops::i32_store(vm, 0, l89, 12u32, l88)?;
                                    l90 = l89;
                                    l91 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store(vm, 0, l92, 0u32, l90)?;
                                    ops::i64_store(vm, 0, l92, 8u32, l91)?;
                                    l93 = l92;
                                    l94 = 15i32;
                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l95 = s_i32_3;
                                    ops::i32_store(vm, 0, l95, 0u32, l94)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l1, l57, l95, host)?;
                                    l96 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store(vm, 0, l97, 0u32, l81)?;
                                    ops::i32_store(vm, 0, l97, 4u32, l93)?;
                                    ops::i32_store(vm, 0, l97, 8u32, l96)?;
                                    s_i32_0 = l97;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
                                    l98 = s_i32_0;
                                    l99 = 0i32;
                                    l100 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l101 = s_i32_0;
                                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                                    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                                    l102 = l101;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                                    l104 = l103;
                                    s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
                                    l105 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l106 = s_i32_0;
                                    ops::i32_store(vm, 0, l106, 0u32, l100)?;
                                    ops::i32_store(vm, 0, l106, 4u32, l102)?;
                                    ops::i32_store(vm, 0, l106, 8u32, l104)?;
                                    ops::i32_store(vm, 0, l106, 12u32, l105)?;
                                    l107 = l106;
                                    s_i64_0 = ops::i64_load(vm, 0, l98, 8u32)?;
                                    l108 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l109 = s_i32_0;
                                    ops::i32_store(vm, 0, l109, 0u32, l107)?;
                                    ops::i64_store(vm, 0, l109, 8u32, l108)?;
                                    l110 = l109;
                                    l111 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l112 = s_i32_0;
                                    ops::i32_store(vm, 0, l112, 0u32, l111)?;
                                    l113 = l112;
                                    l114 = 0i64;
                                    l115 = 0i64;
                                    l116 = 0i32;
                                    l117 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l118 = s_i32_0;
                                    ops::i64_store(vm, 0, l118, 0u32, l114)?;
                                    ops::i64_store(vm, 0, l118, 8u32, l115)?;
                                    ops::i32_store(vm, 0, l118, 16u32, l116)?;
                                    ops::i32_store(vm, 0, l118, 20u32, l117)?;
                                    l119 = l118;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l120 = s_i32_0;
                                    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                                    ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                                    l121 = l120;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l122 = s_i32_0;
                                    ops::i32_store(vm, 0, l122, 0u32, l113)?;
                                    ops::i32_store(vm, 0, l122, 4u32, l119)?;
                                    ops::i32_store(vm, 0, l122, 8u32, l121)?;
                                    l123 = l122;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l124 = s_i32_0;
                                    ops::i32_store(vm, 0, l124, 0u32, l99)?;
                                    ops::i32_store(vm, 0, l124, 4u32, l110)?;
                                    ops::i32_store(vm, 0, l124, 8u32, l123)?;
                                    s_i32_0 = l124;
                                }
                            }
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 8usize, l0, l1, l57, host)?;
                            l125 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l125, 8u32)?;
                                    l126 = s_i32_0;
                                    l127 = 1i32;
                                    l128 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l129 = s_i32_0;
                                    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                                    ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                                    l130 = l129;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l131 = s_i32_0;
                                    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                                    ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                                    l132 = l131;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l133 = s_i32_0;
                                    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                                    ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                                    l134 = l133;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l135 = s_i32_0;
                                    ops::i32_store(vm, 0, l135, 0u32, l128)?;
                                    ops::i32_store(vm, 0, l135, 4u32, l130)?;
                                    ops::i32_store(vm, 0, l135, 8u32, l132)?;
                                    ops::i32_store(vm, 0, l135, 12u32, l134)?;
                                    l136 = l135;
                                    l137 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l138 = s_i32_0;
                                    ops::i32_store(vm, 0, l138, 0u32, l136)?;
                                    ops::i64_store(vm, 0, l138, 8u32, l137)?;
                                    l139 = l138;
                                    l140 = l126;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l141 = s_i32_0;
                                    ops::i32_store(vm, 0, l141, 0u32, l127)?;
                                    ops::i32_store(vm, 0, l141, 4u32, l139)?;
                                    ops::i32_store(vm, 0, l141, 8u32, l140)?;
                                    s_i32_0 = l141;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l125, 4u32)?;
                                    l142 = s_i32_0;
                                    l143 = 0i32;
                                    l144 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l145 = s_i32_0;
                                    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                                    ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                                    l146 = l145;
                                    s_i32_0 = ops::i32_load(vm, 0, l142, 0u32)?;
                                    l147 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l148 = s_i32_0;
                                    ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
                                    ops::i32_store(vm, 0, l148, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l148, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
                                    l149 = l148;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l150 = s_i32_0;
                                    ops::i32_store(vm, 0, l150, 0u32, l144)?;
                                    ops::i32_store(vm, 0, l150, 4u32, l146)?;
                                    ops::i32_store(vm, 0, l150, 8u32, l147)?;
                                    ops::i32_store(vm, 0, l150, 12u32, l149)?;
                                    l151 = l150;
                                    s_i64_0 = ops::i64_load(vm, 0, l142, 8u32)?;
                                    l152 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l153 = s_i32_0;
                                    ops::i32_store(vm, 0, l153, 0u32, l151)?;
                                    ops::i64_store(vm, 0, l153, 8u32, l152)?;
                                    l154 = l153;
                                    l155 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l156 = s_i32_0;
                                    ops::i32_store(vm, 0, l156, 0u32, l155)?;
                                    l157 = l156;
                                    l158 = 0i64;
                                    l159 = 0i64;
                                    l160 = 0i32;
                                    l161 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l162 = s_i32_0;
                                    ops::i64_store(vm, 0, l162, 0u32, l158)?;
                                    ops::i64_store(vm, 0, l162, 8u32, l159)?;
                                    ops::i32_store(vm, 0, l162, 16u32, l160)?;
                                    ops::i32_store(vm, 0, l162, 20u32, l161)?;
                                    l163 = l162;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l164 = s_i32_0;
                                    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                                    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                                    l165 = l164;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l166 = s_i32_0;
                                    ops::i32_store(vm, 0, l166, 0u32, l157)?;
                                    ops::i32_store(vm, 0, l166, 4u32, l163)?;
                                    ops::i32_store(vm, 0, l166, 8u32, l165)?;
                                    l167 = l166;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l168 = s_i32_0;
                                    ops::i32_store(vm, 0, l168, 0u32, l143)?;
                                    ops::i32_store(vm, 0, l168, 4u32, l154)?;
                                    ops::i32_store(vm, 0, l168, 8u32, l167)?;
                                    s_i32_0 = l168;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l169 = s_i32_0;
    return Ok(l169);
    }

}
