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

//! Generated native Rust WebAssembly substitute chunk `85899_99792`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_e53557bf66a6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, l0)?;
    ops::i32_store(vm, 0, l3, 4u32, l1)?;
    ops::i32_store(vm, 0, l3, 8u32, l2)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, s_i32_0, l3, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_db52aed80eed(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    ops::i32_store(vm, 0, s_i32_0, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_d512512941df(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 48i32, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l1, 1114629i32) != 0 {
            ops::i32_store(vm, 0, l0, 0u32, 1i32)?;
        } else {
            'blk_2: {
                if ops::i32_ne(l1, 1114630i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            ops::i32_store(vm, 0, l0, 0u32, 0i32)?;
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l0, 4u32, l4)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    ops::i32_store(vm, 0, l0, 8u32, s_i32_1)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    ops::i32_store(vm, 0, l0, 12u32, s_i32_1)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l0, 16u32, l4)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    ops::i32_store(vm, 0, l0, 20u32, s_i32_1)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l2 = s_i32_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            if ops::i32_ne(s_i32_0, 1116317i32) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
            l3 = s_i32_0;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            ops::i32_store(vm, 0, l3, 0u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l3, 4u32, l4)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l3, 8u32, s_i32_1)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, l3, host)?;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    ops::i32_store(vm, 0, l0, 24u32, l2)?;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            if ops::i32_ne(s_i32_0, 1116318i32) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            dispatch.call_p_unit_ret_void(vm, c_map, 8usize, host)?;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    'blk_7: {
        if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 8u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, 1i32, s_i32_1, s_i32_2, host)?;
        } else {
            s_i32_1 = ops::i32_load(vm, 0, l0, 16u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 20u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, 0i32, s_i32_1, s_i32_2, host)?;
        }
    }
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
    ops::i32_store(vm, 0, l0, 28u32, s_i32_1)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 11usize, host)?;
    dispatch.call_p_i32_ret_void(vm, c_map, 12usize, 1116316i32, host)?;
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_bfc3c3cb881f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 36i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 2usize, l1, 4i32, 1852796513i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 95i32, host)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 48i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
    ops::i32_store(vm, 0, l0, 12u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    ops::i32_store(vm, 0, l0, 16u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    ops::i32_store(vm, 0, l0, 20u32, s_i32_1)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 7usize, host)?;
            if ops::i32_ne(s_i32_0, 1116317i32) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l3 = s_i32_0;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            ops::i32_store(vm, 0, l3, 0u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l3, 4u32, l4)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l3, 8u32, s_i32_1)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l2, l3, host)?;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    ops::i32_store(vm, 0, l0, 24u32, l2)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 16u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l0, 20u32)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 11usize, 0i32, s_i32_1, s_i32_2, host)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
    ops::i32_store(vm, 0, l0, 28u32, s_i32_1)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 13usize, host)?;
    dispatch.call_p_i32_ret_void(vm, c_map, 14usize, 1116353i32, host)?;
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_2b6eb9904982(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l0, 1114629i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 1i32)?;
            ops::i32_store(vm, 0, l1, 4u32, 1i32)?;
            return Ok(l1);
        }
    }
    'blk_2: {
        if ops::i32_eq(l0, 1114630i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 1i32)?;
            ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
            return Ok(l1);
        }
    }
    'blk_3: {
        if ops::i32_eq(l0, 1114118i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_4: {
        if ops::i32_eq(l0, 1114315i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_5: {
        if ops::i32_eq(l0, 1116690i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 4i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116691i32) != 0 {
                        break 'blk_6;
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116691i32, host)?;
            ops::i32_store(vm, 0, l1, 8u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_8: {
        if ops::i32_eq(l0, 1116327i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            l4 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l4, l3) != 0 {
                        break 'blk_9;
                    }
                    'blk_11: {
                        if ops::i32_gt_u(l4, 0i32) != 0 {
                            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1114424i32, host)?;
                        }
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    l4 = ops::i32_add(l4, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116328i32, host)?;
            ops::i32_store(vm, 0, l1, 0u32, 5i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_12: {
        if ops::i32_eq(l0, 1116331i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 0u32, 6i32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116332i32) != 0 {
                        break 'blk_13;
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116332i32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            ops::i32_store(vm, 0, l1, 16u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_16: {
        if ops::i32_eq(l0, 1116659i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 7i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_17: {
        if ops::i32_eq(l0, 1116660i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 8i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_18: {
        if ops::i32_eq(l0, 1116692i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 9i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_19: {
        if ops::i32_eq(l0, 1116314i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 10i32)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_20: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
                } else {
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            l5 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            ops::i32_store(vm, 0, l1, 12u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_21: {
        if ops::i32_eq(l0, 1116310i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 11i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_22: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 16u32, 0i32)?;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
                }
            }
            return Ok(l1);
        }
    }
    'blk_23: {
        if ops::i32_eq(l0, 1116311i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 12i32)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_24: {
        if ops::i32_eq(l0, 1116313i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 13i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_25: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
                } else {
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    vm.deduct_1(host)?;
    'blk_26: {
        if ops::i32_eq(l0, 1116315i32) != 0 {
            vm.set_mapped_i32(g_map, 2usize, 1i32)?;
            ops::i32_store(vm, 0, l1, 0u32, 14i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_27: {
        if ops::i32_eq(l0, 1116323i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_28: {
                if ops::i32_eq(s_i32_0, 1116352i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    vm.set_mapped_i32(g_map, 2usize, 1i32)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 15usize, host)?;
                    l5 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l2 = s_i32_0;
                    'blk_29: {
                        'blk_30: loop {
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                            if ops::i32_eq(s_i32_0, 1116324i32) != 0 {
                                break 'blk_29;
                            }
                            vm.enter_call()?;
                            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                            vm.exit_call();
                            s_i32_1 = __call_res?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                            continue 'blk_30;
                            break 'blk_30;
                        }
                    }
                    dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116324i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                    l3 = s_i32_0;
                    ops::i32_store(vm, 0, l3, 0u32, 14i32)?;
                    ops::i32_store(vm, 0, l3, 4u32, l5)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                    l4 = s_i32_0;
                    ops::i32_store(vm, 0, l4, 0u32, 15i32)?;
                    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l5, 16u32)?;
                    ops::i32_store(vm, 0, l4, 8u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l5, 20u32)?;
                    ops::i32_store(vm, 0, l4, 12u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l4, 16u32, l2)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l2 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, l3, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, l4, host)?;
                    ops::i32_store(vm, 0, l1, 0u32, 16i32)?;
                    ops::i32_store(vm, 0, l1, 4u32, l2)?;
                    return Ok(l1);
                } else {
                    ops::i32_store(vm, 0, l1, 0u32, 15i32)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
                    l5 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    'blk_31: {
                        if ops::i32_and(s_i32_0, ops::i32_eq(s_i32_1, 1114711i32)) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                            l4 = s_i32_0;
                            'blk_32: {
                                if ops::i32_eqz(l4) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, ops::i32_sub(l4, 1i32), host)?;
                            l3 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 0u32)?;
                            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 8u32)?;
                            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                            ops::i32_store(vm, 0, l1, 8u32, l5)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l2 = s_i32_0;
                    'blk_33: {
                        'blk_34: loop {
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                            if ops::i32_eq(s_i32_0, 1116324i32) != 0 {
                                break 'blk_33;
                            }
                            vm.enter_call()?;
                            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                            vm.exit_call();
                            s_i32_1 = __call_res?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                            continue 'blk_34;
                            break 'blk_34;
                        }
                    }
                    dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116324i32, host)?;
                    ops::i32_store(vm, 0, l1, 16u32, l2)?;
                    return Ok(l1);
                }
            }
        }
    }
    'blk_35: {
        if ops::i32_eq(l0, 1116325i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 16i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            'blk_36: {
                'blk_37: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116326i32) != 0 {
                        break 'blk_36;
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    continue 'blk_37;
                    break 'blk_37;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116326i32, host)?;
            ops::i32_store(vm, 0, l1, 4u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_38: {
        if ops::i32_eq(l0, 1116560i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 17i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_39: {
        if ops::i32_eq(l0, 1116561i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 18i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_40: {
        if ops::i32_eq(l0, 1116562i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 19i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 20u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_41: {
        if ops::i32_eq(l0, 1116563i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 20i32)?;
            return Ok(l1);
        }
    }
    'blk_42: {
        if ops::i32_eq(l0, 1116564i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 21i32)?;
            return Ok(l1);
        }
    }
    'blk_43: {
        if ops::i32_eq(l0, 1116565i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 22i32)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_44: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                }
            }
            return Ok(l1);
        }
    }
    'blk_45: {
        if ops::i32_eq(l0, 1116566i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 23i32)?;
            return Ok(l1);
        }
    }
    'blk_46: {
        if ops::i32_eq(l0, 1116567i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 24i32)?;
            return Ok(l1);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l0, host)?;
    'blk_47: {
        if s_i32_0 != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 25i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l0)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l0, host)?;
    'blk_48: {
        if s_i32_0 != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 26i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l0)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_49: {
        if ops::i32_or(ops::i32_eq(l0, 1116657i32), ops::i32_eq(l0, 1116696i32)) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 27i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l0)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_50: {
        if ops::i32_eq(l0, 1116653i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 28i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_51: {
        if ops::i32_eq(l0, 1116654i32) != 0 {
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l1, 0u32, 29i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_606531429a4e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l0) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l4 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l4, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l1, s_i32_1, s_i32_2, host)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l0, 16u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l2, s_i32_1, s_i32_2, host)?;
                        }
                    }
                }
            }
            return Ok(());
        }
    }
    'blk_5: {
        if ops::i32_eq(l4, 13i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l1, s_i32_1, s_i32_2, host)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l2, s_i32_1, s_i32_2, host)?;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_7: {
        if ops::i32_eq(l4, 15i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_1, s_i32_2, host)?;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
                    vm.exit_call();
                    __call_res?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            return Ok(());
        }
    }
    'blk_11: {
        if ops::i32_or(ops::i32_eq(l4, 4i32), ops::i32_eq(l4, 6i32)) != 0 {
            'blk_12: {
                if ops::i32_eq(l4, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                }
            }
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
                    vm.exit_call();
                    __call_res?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            return Ok(());
        }
    }
    'blk_15: {
        if ops::i32_eq(l4, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
                    vm.exit_call();
                    __call_res?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            return Ok(());
        }
    }
    'blk_18: {
        if ops::i32_eq(l4, 16i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_19;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
                    'blk_21: {
                        if ops::i32_or(ops::i32_eq(s_i32_0, 11i32), ops::i32_eq(s_i32_1, 12i32)) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 16u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l9, l2, l3, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_1 = ops::i32_load(vm, 0, l8, 8u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l8, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l9, s_i32_1, s_i32_2, host)?;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, l8, l9, l2, l3, host);
                            vm.exit_call();
                            __call_res?;
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            return Ok(());
        }
    }
    'blk_22: {
        if ops::i32_eq(l4, 14i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 24u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l12, host)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l14, l13) != 0 {
                        break 'blk_23;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l14, host)?;
                    l15 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l15, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l10, s_i32_1, s_i32_2, host)?;
                    l14 = ops::i32_add(l14, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 28u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l10, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_25: {
        if ops::i32_eq(l4, 19i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l9 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l9, s_i32_1, s_i32_2, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l9, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_26: {
        if ops::i32_or(ops::i32_eq(l4, 11i32), ops::i32_eq(l4, 12i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_27: {
        if ops::i32_or(ops::i32_eq(l4, 7i32), ops::i32_or(ops::i32_eq(l4, 28i32), ops::i32_eq(l4, 29i32))) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_28: {
        if ops::i32_or(ops::i32_eq(l4, 9i32), ops::i32_eq(l4, 25i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_29: {
        if ops::i32_eq(l4, 22i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_30: {
        if ops::i32_eq(l4, 8i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_31: {
        if ops::i32_eq(l4, 18i32) != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    vm.deduct_1(host)?;
    'blk_32: {
        if ops::i32_eq(l4, 26i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_33: {
        if ops::i32_eq(l4, 17i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_34: {
        if ops::i32_eq(l4, 27i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_f6d2ef4f3f2e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l3, 13i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_4: {
        if ops::i32_eq(l3, 16i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l6, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 0u32)?;
                    'blk_7: {
                        if ops::i32_or(ops::i32_eq(s_i32_0, 11i32), ops::i32_eq(s_i32_1, 12i32)) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l7, 16u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    return Ok(1i32);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l7, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    return Ok(0i32);
                                }
                            }
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, l7, l1, l2, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    return Ok(1i32);
                                }
                            }
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_11: {
        if ops::i32_eq(l3, 14i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 24u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l9, host)?;
            l10 = s_i32_0;
            l6 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l10) != 0 {
                        break 'blk_12;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l6, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            return Ok(0i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l8, 28u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_15: {
        if ops::i32_eq(l3, 19i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_16: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_18: {
        if ops::i32_or(ops::i32_eq(l3, 15i32), ops::i32_eq(l3, 6i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_19;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            return Ok(1i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_22: {
        if ops::i32_or(ops::i32_eq(l3, 4i32), ops::i32_eq(l3, 5i32)) != 0 {
            'blk_23: {
                if ops::i32_eq(l3, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                }
            }
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_24: {
                'blk_25: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_24;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_26: {
                        if s_i32_0 != 0 {
                            return Ok(1i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_25;
                    break 'blk_25;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_27: {
        if ops::i32_or(ops::i32_eq(l3, 11i32), ops::i32_eq(l3, 12i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_28: {
        if ops::i32_or(ops::i32_eq(l3, 7i32), ops::i32_or(ops::i32_eq(l3, 28i32), ops::i32_or(ops::i32_eq(l3, 29i32), ops::i32_eq(l3, 22i32)))) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_29: {
        if ops::i32_or(ops::i32_eq(l3, 9i32), ops::i32_eq(l3, 25i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_30: {
        if ops::i32_eq(l3, 8i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, s_i32_1));
        }
    }
    'blk_31: {
        if ops::i32_eq(l3, 18i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, s_i32_1));
        }
    }
    'blk_32: {
        if ops::i32_eq(l3, 26i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, s_i32_1));
        }
    }
    'blk_33: {
        if ops::i32_eq(l3, 17i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_2, l1, l2, host);
            vm.exit_call();
            s_i32_2 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, ops::i32_or(s_i32_1, s_i32_2)));
        }
    }
    vm.deduct_1(host)?;
    'blk_34: {
        if ops::i32_eq(l3, 27i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_2, l1, l2, host);
            vm.exit_call();
            s_i32_2 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, ops::i32_or(s_i32_1, s_i32_2)));
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_3f35394f3961(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, 0i32, 0u32)?;
    l0 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, 4i32, 0u32)?;
    l1 = ops::i32_add(l0, s_i32_1);
    'blk_1: {
        if ops::i32_lt_u(l1, l0) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = vm.memory_size(0)?;
    vm.set_mapped_i32(g_map, 0usize, ops::i32_shl(s_i32_0, 16i32))?;
    'blk_2: {
        if ops::i32_gt_u(l1, 256i32) != 0 {
            s_i32_0 = l1;
        } else {
            s_i32_0 = 256i32;
        }
    }
    vm.set_mapped_i32(g_map, 1usize, ops::i32_and(ops::i32_add(s_i32_0, 15i32), -16i32))?;
    vm.set_mapped_i32(g_map, 2usize, l0)?;
    vm.set_mapped_i32(g_map, 3usize, l1)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 64i32, host)?;
    vm.set_mapped_i32(g_map, 4usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    vm.set_mapped_i32(g_map, 5usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 64i32, host)?;
    vm.set_mapped_i32(g_map, 6usize, s_i32_0)?;
    vm.set_mapped_i32(g_map, 7usize, 0i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 64i32, host)?;
    vm.set_mapped_i32(g_map, 8usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    vm.set_mapped_i32(g_map, 9usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.set_mapped_i32(g_map, 10usize, s_i32_0)?;
    vm.set_mapped_i32(g_map, 11usize, 0i32)?;
    vm.set_mapped_i32(g_map, 12usize, 0i32)?;
    vm.set_mapped_i32(g_map, 13usize, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.set_mapped_i32(g_map, 14usize, s_i32_0)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 1usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 2usize, host)?;
    l2 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            dispatch.call_p_unit_ret_void(vm, c_map, 3usize, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            if ops::i32_ge_u(s_i32_0, s_i32_1) != 0 {
                break 'blk_3;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    'blk_5: {
        if ops::i32_or(ops::i32_eqz(l2), ops::i32_ne(s_i32_1, s_i32_2)) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    dispatch.call_p_unit_ret_void(vm, c_map, 6usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 7usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 8usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 9usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 10usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 11usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, 8i32, 0u32, l3)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    ops::i32_store(vm, 0, 12i32, 0u32, s_i32_1)?;
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_ae92d5ac78e1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l213: i64 = 0i64;
    let mut l214: i32 = 0i32;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i64 = 0i64;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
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
    let mut l243: i32 = 0i32;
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
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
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
    let mut l279: i64 = 0i64;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i64 = 0i64;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i64 = 0i64;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i64 = 0i64;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i64 = 0i64;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i64 = 0i64;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i64 = 0i64;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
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
    let mut l340: i64 = 0i64;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i64 = 0i64;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i64 = 0i64;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i64 = 0i64;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i64 = 0i64;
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
    let mut l367: i64 = 0i64;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i64 = 0i64;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut l379: i32 = 0i32;
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i64 = 0i64;
    let mut l384: i32 = 0i32;
    let mut l385: i32 = 0i32;
    let mut l386: i32 = 0i32;
    let mut l387: i32 = 0i32;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i32 = 0i32;
    let mut l391: i32 = 0i32;
    let mut l392: i32 = 0i32;
    let mut l393: i32 = 0i32;
    let mut l394: i64 = 0i64;
    let mut l395: i32 = 0i32;
    let mut l396: i32 = 0i32;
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
    let mut l408: i32 = 0i32;
    let mut l409: i64 = 0i64;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i64 = 0i64;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i32 = 0i32;
    let mut l423: i32 = 0i32;
    let mut l424: i32 = 0i32;
    let mut l425: i32 = 0i32;
    let mut l426: i32 = 0i32;
    let mut l427: i32 = 0i32;
    let mut l428: i64 = 0i64;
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
    let mut l441: i64 = 0i64;
    let mut l442: i32 = 0i32;
    let mut l443: i32 = 0i32;
    let mut l444: i32 = 0i32;
    let mut l445: i32 = 0i32;
    let mut l446: i32 = 0i32;
    let mut l447: i32 = 0i32;
    let mut l448: i32 = 0i32;
    let mut l449: i32 = 0i32;
    let mut l450: i32 = 0i32;
    let mut l451: i32 = 0i32;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i32 = 0i32;
    let mut l455: i32 = 0i32;
    let mut l456: i64 = 0i64;
    let mut l457: i32 = 0i32;
    let mut l458: i32 = 0i32;
    let mut l459: i32 = 0i32;
    let mut l460: i32 = 0i32;
    let mut l461: i64 = 0i64;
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
    let mut l473: i64 = 0i64;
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
    let mut l486: i64 = 0i64;
    let mut l487: i32 = 0i32;
    let mut l488: i32 = 0i32;
    let mut l489: i64 = 0i64;
    let mut l490: i32 = 0i32;
    let mut l491: i32 = 0i32;
    let mut l492: i32 = 0i32;
    let mut l493: i32 = 0i32;
    let mut l494: i32 = 0i32;
    let mut l495: i32 = 0i32;
    let mut l496: i32 = 0i32;
    let mut l497: i32 = 0i32;
    let mut l498: i32 = 0i32;
    let mut l499: i32 = 0i32;
    let mut l500: i32 = 0i32;
    let mut l501: i32 = 0i32;
    let mut l502: i32 = 0i32;
    let mut l503: i32 = 0i32;
    let mut l504: i32 = 0i32;
    let mut l505: i32 = 0i32;
    let mut l506: i32 = 0i32;
    let mut l507: i32 = 0i32;
    let mut l508: i32 = 0i32;
    let mut l509: i64 = 0i64;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i32 = 0i32;
    let mut l513: i32 = 0i32;
    let mut l514: i32 = 0i32;
    let mut l515: i32 = 0i32;
    let mut l516: i32 = 0i32;
    let mut l517: i64 = 0i64;
    let mut l518: i32 = 0i32;
    let mut l519: i32 = 0i32;
    let mut l520: i32 = 0i32;
    let mut l521: i64 = 0i64;
    let mut l522: i32 = 0i32;
    let mut l523: i32 = 0i32;
    let mut l524: i32 = 0i32;
    let mut l525: i32 = 0i32;
    let mut l526: i32 = 0i32;
    let mut l527: i32 = 0i32;
    let mut l528: i32 = 0i32;
    let mut l529: i32 = 0i32;
    let mut l530: i32 = 0i32;
    let mut l531: i32 = 0i32;
    let mut l532: i32 = 0i32;
    let mut l533: i32 = 0i32;
    let mut l534: i32 = 0i32;
    let mut l535: i32 = 0i32;
    let mut l536: i32 = 0i32;
    let mut l537: i32 = 0i32;
    let mut l538: i32 = 0i32;
    let mut l539: i32 = 0i32;
    let mut l540: i32 = 0i32;
    let mut l541: i32 = 0i32;
    let mut l542: i32 = 0i32;
    let mut l543: i32 = 0i32;
    let mut l544: i32 = 0i32;
    let mut l545: i32 = 0i32;
    let mut l546: i32 = 0i32;
    let mut l547: i32 = 0i32;
    let mut l548: i32 = 0i32;
    let mut l549: i32 = 0i32;
    let mut l550: i32 = 0i32;
    let mut l551: i32 = 0i32;
    let mut l552: i64 = 0i64;
    let mut l553: i32 = 0i32;
    let mut l554: i32 = 0i32;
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
                            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l71, host);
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
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l88, host);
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
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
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
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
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
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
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
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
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
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l149, host);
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
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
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
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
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
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l5, host)?;
            l213 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_45: {
                if ops::i64_lt_u(l213, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l213, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_46: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l213, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
                    l214 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l214, 8u32)?;
                    l215 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
                    l216 = s_i32_0;
                    l217 = 0i32;
                    'blk_47: {
                        'blk_48: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i32_eqz(l217)) != 0 {
                                break 'blk_47;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l215, host)?;
                            l215 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_49: {
                                if ops::i64_lt_u(l215, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l215, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 2205i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_50: {
                                if s_i32_0 != 0 {
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l215, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
                                    l218 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l218, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                                    l219 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l218, 0u32)?;
                                    l220 = s_i32_1;
                                    s_i32_1 = ops::i32_load(vm, 0, l219, 0u32)?;
                                    l221 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l222 = s_i32_1;
                                    ops::i32_store(vm, 0, l222, 0u32, l220)?;
                                    ops::i32_store(vm, 0, l222, 4u32, l221)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l216, l222, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l219, 8u32)?;
                                    l215 = s_i64_0;
                                } else {
                                    l217 = 1i32;
                                }
                            }
                            continue 'blk_48;
                            break 'blk_48;
                        }
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l215, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l223 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l223, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, s_i64_1, 2241i32, host)?;
                    l224 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 26i32, host)?;
                    l225 = s_i32_0;
                    ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
                    ops::i32_store(vm, 0, l225, 4u32, 10i32)?;
                    ops::i32_store(vm, 0, l225, 8u32, 10i32)?;
                    ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l225, 16u32, 8029462248218124127i64)?;
                    ops::i32_store8(vm, 0, l225, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l225, 25u32, 95i32)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 27usize, l213, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l225, s_i32_1, host)?;
                    l226 = s_i32_0;
                    l227 = 0i32;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    l228 = s_i32_0;
                    l229 = l226;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l230 = s_i32_0;
                    ops::i32_store8(vm, 0, l230, 0u32, l227)?;
                    ops::i32_store(vm, 0, l230, 4u32, l228)?;
                    ops::i32_store(vm, 0, l230, 8u32, l229)?;
                    l231 = l230;
                    s_i32_0 = ops::i32_load(vm, 0, l223, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, s_i32_0, l231, host)?;
                    l232 = s_i32_0;
                    l233 = 0i32;
                    l234 = 0i32;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    l235 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l236 = s_i32_0;
                    ops::i32_store8(vm, 0, l236, 0u32, l234)?;
                    ops::i32_store(vm, 0, l236, 4u32, l235)?;
                    l237 = l236;
                    s_i32_0 = ops::i32_load(vm, 0, l214, 0u32)?;
                    l238 = s_i32_0;
                    l239 = l226;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l216, host)?;
                    l240 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l241 = s_i32_0;
                    ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
                    ops::i32_store(vm, 0, l241, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l241, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
                    l242 = l241;
                    l243 = l232;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l244 = s_i32_0;
                    ops::i32_store8(vm, 0, l244, 0u32, l233)?;
                    ops::i32_store(vm, 0, l244, 4u32, l237)?;
                    ops::i32_store(vm, 0, l244, 8u32, l238)?;
                    ops::i32_store(vm, 0, l244, 12u32, l239)?;
                    ops::i32_store(vm, 0, l244, 16u32, l240)?;
                    ops::i32_store(vm, 0, l244, 20u32, l242)?;
                    ops::i32_store(vm, 0, l244, 24u32, l243)?;
                    l245 = l244;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
                    l246 = s_i32_0;
                    l247 = 0i32;
                    'blk_51: {
                        'blk_52: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i32_eqz(l247)) != 0 {
                                break 'blk_51;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l224, host)?;
                            l224 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_53: {
                                if ops::i64_ge_u(l224, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l224, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_54: {
                                if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l224, 1i64, host)?;
                                    l224 = s_i64_0;
                                    l247 = 1i32;
                                } else {
                                    vm.enter_call()?;
                                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l224, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l248 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l248, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l246, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l248, 8u32)?;
                                    l224 = s_i64_0;
                                }
                            }
                            continue 'blk_52;
                            break 'blk_52;
                        }
                    }
                    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l249 = s_i32_3;
                    ops::i32_store(vm, 0, l249, 0u32, ops::i32_add(l249, 16i32))?;
                    ops::i32_store(vm, 0, l249, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l249, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l249, 12u32, 1i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l250 = s_i32_4;
                    ops::i32_store(vm, 0, l250, 0u32, ops::i32_add(l250, 16i32))?;
                    ops::i32_store(vm, 0, l250, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l250, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l250, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l251 = s_i32_6;
                    ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
                    ops::i32_store(vm, 0, l251, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l251, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l252 = s_i32_7;
                    ops::i32_store(vm, 0, l252, 0u32, ops::i32_add(l252, 16i32))?;
                    ops::i32_store(vm, 0, l252, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l252, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l252, 12u32, 1i32)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l253 = s_i32_8;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                    ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l254 = s_i32_9;
                    ops::i32_store(vm, 0, l254, 0u32, ops::i32_add(l254, 16i32))?;
                    ops::i32_store(vm, 0, l254, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l254, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l254, 12u32, 1i32)?;
                    l255 = l245;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l256 = s_i32_10;
                    ops::i32_store(vm, 0, l256, 0u32, ops::i32_add(l256, 16i32))?;
                    ops::i32_store(vm, 0, l256, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l256, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l256, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l256, 16u32, l255)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 15i32, 0i32, s_i32_2, l249, l250, s_i32_5, l251, l252, l253, l254, l256, host)?;
                    l257 = s_i32_0;
                    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l258 = s_i32_3;
                    ops::i32_store(vm, 0, l258, 0u32, ops::i32_add(l258, 16i32))?;
                    ops::i32_store(vm, 0, l258, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l258, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l258, 12u32, 1i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l259 = s_i32_4;
                    ops::i32_store(vm, 0, l259, 0u32, ops::i32_add(l259, 16i32))?;
                    ops::i32_store(vm, 0, l259, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l259, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l259, 12u32, 1i32)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l260 = s_i32_6;
                    ops::i32_store(vm, 0, l260, 0u32, ops::i32_add(l260, 16i32))?;
                    ops::i32_store(vm, 0, l260, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l260, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l260, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l246, host)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l261 = s_i32_8;
                    ops::i32_store(vm, 0, l261, 0u32, ops::i32_add(l261, 16i32))?;
                    ops::i32_store(vm, 0, l261, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l261, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l261, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l262 = s_i32_9;
                    ops::i32_store(vm, 0, l262, 0u32, ops::i32_add(l262, 16i32))?;
                    ops::i32_store(vm, 0, l262, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l262, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l262, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l263 = s_i32_10;
                    ops::i32_store(vm, 0, l263, 0u32, ops::i32_add(l263, 16i32))?;
                    ops::i32_store(vm, 0, l263, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 16i32, 0i32, s_i32_2, l258, l259, l231, l260, s_i32_7, l261, l262, l263, host)?;
                    l264 = s_i32_0;
                    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l265 = s_i32_3;
                    ops::i32_store(vm, 0, l265, 0u32, ops::i32_add(l265, 16i32))?;
                    ops::i32_store(vm, 0, l265, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l265, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l265, 12u32, 1i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l266 = s_i32_4;
                    ops::i32_store(vm, 0, l266, 0u32, ops::i32_add(l266, 16i32))?;
                    ops::i32_store(vm, 0, l266, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l266, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l266, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l267 = s_i32_6;
                    ops::i32_store(vm, 0, l267, 0u32, ops::i32_add(l267, 16i32))?;
                    ops::i32_store(vm, 0, l267, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l267, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l267, 12u32, 1i32)?;
                    l268 = l257;
                    l269 = l264;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                    l270 = s_i32_7;
                    ops::i32_store(vm, 0, l270, 0u32, ops::i32_add(l270, 16i32))?;
                    ops::i32_store(vm, 0, l270, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l270, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l270, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l270, 16u32, l268)?;
                    vm.deduct_1(host)?;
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
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 17i32, 0i32, s_i32_2, l265, l266, s_i32_5, l267, l270, l271, l272, l273, host)?;
                    l274 = s_i32_0;
                    l275 = l224;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l276 = s_i32_0;
                    ops::i32_store(vm, 0, l276, 0u32, l274)?;
                    ops::i64_store(vm, 0, l276, 8u32, l275)?;
                    l277 = l276;
                    return Ok(l277);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l5, host)?;
            l278 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l278, 8u32)?;
            l279 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l280 = s_i32_0;
            l281 = 0i32;
            'blk_55: {
                'blk_56: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l281)) != 0 {
                        break 'blk_55;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l279, host)?;
                    l279 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_57: {
                        if ops::i64_ge_u(l279, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l279, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_58: {
                        if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l279, 1i64, host)?;
                            l279 = s_i64_0;
                            l281 = 1i32;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l279, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l282 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l282, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l280, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l282, 8u32)?;
                            l279 = s_i64_0;
                        }
                    }
                    continue 'blk_56;
                    break 'blk_56;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l283 = s_i32_3;
            ops::i32_store(vm, 0, l283, 0u32, ops::i32_add(l283, 16i32))?;
            ops::i32_store(vm, 0, l283, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l283, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l283, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l284 = s_i32_4;
            ops::i32_store(vm, 0, l284, 0u32, ops::i32_add(l284, 16i32))?;
            ops::i32_store(vm, 0, l284, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l284, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l284, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l278, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l285 = s_i32_6;
            ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
            ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l280, host)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l286 = s_i32_8;
            ops::i32_store(vm, 0, l286, 0u32, ops::i32_add(l286, 16i32))?;
            ops::i32_store(vm, 0, l286, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l286, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l286, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l287 = s_i32_9;
            ops::i32_store(vm, 0, l287, 0u32, ops::i32_add(l287, 16i32))?;
            ops::i32_store(vm, 0, l287, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l287, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l287, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l288 = s_i32_10;
            ops::i32_store(vm, 0, l288, 0u32, ops::i32_add(l288, 16i32))?;
            ops::i32_store(vm, 0, l288, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l288, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l288, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 16i32, 0i32, s_i32_2, l283, l284, s_i32_5, l285, s_i32_7, l286, l287, l288, host)?;
            l289 = s_i32_0;
            l290 = l279;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l291 = s_i32_0;
            ops::i32_store(vm, 0, l291, 0u32, l289)?;
            ops::i64_store(vm, 0, l291, 8u32, l290)?;
            l292 = l291;
            return Ok(l292);
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_59: {
        if ops::i32_eq(l4, 2213i32) != 0 {
            l293 = l5;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 8i64, host)?;
            l294 = s_i32_0;
            l295 = 0i32;
            'blk_60: {
                'blk_61: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l295)) != 0 {
                        break 'blk_60;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l293, host)?;
                    l293 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_62: {
                        if ops::i64_ge_u(l293, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l293, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_63: {
                        if ops::i32_eq(s_i32_0, 2214i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l293, 1i64, host)?;
                            l293 = s_i64_0;
                            l295 = 1i32;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l293, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l296 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l296, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l294, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l296, 8u32)?;
                            l293 = s_i64_0;
                        }
                    }
                    continue 'blk_61;
                    break 'blk_61;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l294, host)?;
            l297 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l297, 4u32)?;
            'blk_64: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 30usize, host)?;
                    l298 = s_i32_0;
                    l299 = l293;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l300 = s_i32_0;
                    ops::i32_store(vm, 0, l300, 0u32, l298)?;
                    ops::i64_store(vm, 0, l300, 8u32, l299)?;
                    l301 = l300;
                    return Ok(l301);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 17i32, 0i32, l297, host)?;
                    l302 = s_i32_0;
                    l303 = l293;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l304 = s_i32_0;
                    ops::i32_store(vm, 0, l304, 0u32, l302)?;
                    ops::i64_store(vm, 0, l304, 8u32, l303)?;
                    l305 = l304;
                    return Ok(l305);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_65: {
        if ops::i32_eq(l4, 2448i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l306 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l306, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l307 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l307, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l308 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l306, 0u32)?;
            l309 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l307, 0u32)?;
            l310 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l308, 0u32)?;
            l311 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l312 = s_i32_2;
            ops::i32_store(vm, 0, l312, 0u32, ops::i32_add(l312, 16i32))?;
            ops::i32_store(vm, 0, l312, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l312, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l312, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l312, 16u32, l309)?;
            ops::i32_store(vm, 0, l312, 20u32, l310)?;
            ops::i32_store(vm, 0, l312, 24u32, l311)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 18i32, 0i32, l312, host)?;
            l313 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l308, 8u32)?;
            l314 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l315 = s_i32_0;
            ops::i32_store(vm, 0, l315, 0u32, l313)?;
            ops::i64_store(vm, 0, l315, 8u32, l314)?;
            l316 = l315;
            return Ok(l316);
        } else {
        }
    }
    'blk_66: {
        if ops::i32_eq(l4, 2449i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l317 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l317, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l318 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l317, 0u32)?;
            l319 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l318, 0u32)?;
            l320 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l321 = s_i32_2;
            ops::i32_store(vm, 0, l321, 0u32, ops::i32_add(l321, 16i32))?;
            ops::i32_store(vm, 0, l321, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l321, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l321, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l321, 16u32, l319)?;
            ops::i32_store(vm, 0, l321, 20u32, l320)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 19i32, 0i32, l321, host)?;
            l322 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l318, 8u32)?;
            l323 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l324 = s_i32_0;
            ops::i32_store(vm, 0, l324, 0u32, l322)?;
            ops::i64_store(vm, 0, l324, 8u32, l323)?;
            l325 = l324;
            return Ok(l325);
        } else {
        }
    }
    'blk_67: {
        if ops::i32_eq(l4, 2450i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l326 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l326, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l327 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l327, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l328 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l328, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l329 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l327, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l330 = s_i32_4;
            ops::i32_store(vm, 0, l330, 0u32, ops::i32_add(l330, 16i32))?;
            ops::i32_store(vm, 0, l330, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l330, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l330, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l326, 0u32)?;
            l331 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l332 = s_i32_6;
            ops::i32_store(vm, 0, l332, 0u32, ops::i32_add(l332, 16i32))?;
            ops::i32_store(vm, 0, l332, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l332, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l332, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l332, 16u32, l331)?;
            s_i32_7 = ops::i32_load(vm, 0, l328, 0u32)?;
            l333 = s_i32_7;
            s_i32_7 = ops::i32_load(vm, 0, l329, 0u32)?;
            l334 = s_i32_7;
            vm.deduct_1(host)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l335 = s_i32_7;
            ops::i32_store(vm, 0, l335, 0u32, ops::i32_add(l335, 16i32))?;
            ops::i32_store(vm, 0, l335, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l335, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l335, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l335, 16u32, l333)?;
            ops::i32_store(vm, 0, l335, 20u32, l334)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l336 = s_i32_8;
            ops::i32_store(vm, 0, l336, 0u32, ops::i32_add(l336, 16i32))?;
            ops::i32_store(vm, 0, l336, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l336, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l336, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l337 = s_i32_9;
            ops::i32_store(vm, 0, l337, 0u32, ops::i32_add(l337, 16i32))?;
            ops::i32_store(vm, 0, l337, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l337, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l337, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l338 = s_i32_10;
            ops::i32_store(vm, 0, l338, 0u32, ops::i32_add(l338, 16i32))?;
            ops::i32_store(vm, 0, l338, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l338, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l338, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 20i32, 0i32, s_i32_2, s_i32_3, l330, s_i32_5, l332, l335, l336, l337, l338, host)?;
            l339 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l329, 8u32)?;
            l340 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l341 = s_i32_0;
            ops::i32_store(vm, 0, l341, 0u32, l339)?;
            ops::i64_store(vm, 0, l341, 8u32, l340)?;
            l342 = l341;
            return Ok(l342);
        } else {
        }
    }
    'blk_68: {
        if ops::i32_eq(l4, 2451i32) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l343 = s_i32_2;
            ops::i32_store(vm, 0, l343, 0u32, ops::i32_add(l343, 16i32))?;
            ops::i32_store(vm, 0, l343, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l343, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l343, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 21i32, 0i32, l343, host)?;
            l344 = s_i32_0;
            l345 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l346 = s_i32_0;
            ops::i32_store(vm, 0, l346, 0u32, l344)?;
            ops::i64_store(vm, 0, l346, 8u32, l345)?;
            l347 = l346;
            return Ok(l347);
        } else {
        }
    }
    'blk_69: {
        if ops::i32_eq(l4, 2452i32) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l348 = s_i32_2;
            ops::i32_store(vm, 0, l348, 0u32, ops::i32_add(l348, 16i32))?;
            ops::i32_store(vm, 0, l348, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l348, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l348, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 22i32, 0i32, l348, host)?;
            l349 = s_i32_0;
            l350 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l351 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l351, 0u32, l349)?;
            ops::i64_store(vm, 0, l351, 8u32, l350)?;
            l352 = l351;
            return Ok(l352);
        } else {
        }
    }
    'blk_70: {
        if ops::i32_eq(l4, 2453i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l5, host)?;
            l353 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_71: {
                if ops::i64_lt_u(l353, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l353, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_72: {
                if s_i32_0 != 0 {
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l354 = s_i32_2;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l354, 0u32, ops::i32_add(l354, 16i32))?;
                    ops::i32_store(vm, 0, l354, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l354, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l354, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 23i32, 0i32, l354, host)?;
                    l355 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l353, 1i64, host)?;
                    l356 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l357 = s_i32_0;
                    ops::i32_store(vm, 0, l357, 0u32, l355)?;
                    ops::i64_store(vm, 0, l357, 8u32, l356)?;
                    l358 = l357;
                    return Ok(l358);
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l353, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l359 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_2 = ops::i32_load(vm, 0, l359, 0u32)?;
                    l360 = s_i32_2;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l361 = s_i32_2;
                    ops::i32_store(vm, 0, l361, 0u32, ops::i32_add(l361, 16i32))?;
                    ops::i32_store(vm, 0, l361, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l361, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l361, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l361, 16u32, l360)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 23i32, 0i32, l361, host)?;
                    l362 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l359, 8u32)?;
                    l363 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l364 = s_i32_0;
                    ops::i32_store(vm, 0, l364, 0u32, l362)?;
                    ops::i64_store(vm, 0, l364, 8u32, l363)?;
                    l365 = l364;
                    return Ok(l365);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_73: {
        if ops::i32_eq(l4, 2455i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 30usize, host)?;
            l366 = s_i32_0;
            l367 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l368 = s_i32_0;
            ops::i32_store(vm, 0, l368, 0u32, l366)?;
            ops::i64_store(vm, 0, l368, 8u32, l367)?;
            l369 = l368;
            return Ok(l369);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, l4, host)?;
    'blk_74: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l370 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l370, 0u32)?;
            l371 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l372 = s_i32_2;
            ops::i32_store(vm, 0, l372, 0u32, ops::i32_add(l372, 16i32))?;
            ops::i32_store(vm, 0, l372, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l372, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l372, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l372, 16u32, l371)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 25i32, l4, l372, host)?;
            l373 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l370, 8u32)?;
            l374 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l375 = s_i32_0;
            ops::i32_store(vm, 0, l375, 0u32, l373)?;
            ops::i64_store(vm, 0, l375, 8u32, l374)?;
            l376 = l375;
            return Ok(l376);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 32usize, l4, host)?;
    'blk_75: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l377 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l377, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l378 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l377, 0u32)?;
            l379 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l378, 0u32)?;
            l380 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l381 = s_i32_2;
            ops::i32_store(vm, 0, l381, 0u32, ops::i32_add(l381, 16i32))?;
            ops::i32_store(vm, 0, l381, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l381, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l381, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l381, 16u32, l379)?;
            ops::i32_store(vm, 0, l381, 20u32, l380)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 26i32, l4, l381, host)?;
            l382 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l378, 8u32)?;
            l383 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l384 = s_i32_0;
            ops::i32_store(vm, 0, l384, 0u32, l382)?;
            ops::i64_store(vm, 0, l384, 8u32, l383)?;
            l385 = l384;
            return Ok(l385);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, l4, host)?;
    'blk_76: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l386 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l386, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l387 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l387, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l388 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l386, 0u32)?;
            l389 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l387, 0u32)?;
            l390 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l388, 0u32)?;
            l391 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l392 = s_i32_2;
            ops::i32_store(vm, 0, l392, 0u32, ops::i32_add(l392, 16i32))?;
            ops::i32_store(vm, 0, l392, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l392, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l392, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l392, 16u32, l389)?;
            ops::i32_store(vm, 0, l392, 20u32, l390)?;
            ops::i32_store(vm, 0, l392, 24u32, l391)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 27i32, l4, l392, host)?;
            l393 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l388, 8u32)?;
            l394 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l395 = s_i32_0;
            ops::i32_store(vm, 0, l395, 0u32, l393)?;
            ops::i64_store(vm, 0, l395, 8u32, l394)?;
            l396 = l395;
            return Ok(l396);
        } else {
        }
    }
    'blk_77: {
        if ops::i32_eq(l4, 2562i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l397 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l397, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
            l398 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l399 = s_i32_3;
            ops::i32_store(vm, 0, l399, 0u32, ops::i32_add(l399, 16i32))?;
            ops::i32_store(vm, 0, l399, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l399, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l399, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l400 = s_i32_4;
            ops::i32_store(vm, 0, l400, 0u32, ops::i32_add(l400, 16i32))?;
            ops::i32_store(vm, 0, l400, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l400, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l400, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l398, 0u32)?;
            l401 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l402 = s_i32_6;
            ops::i32_store(vm, 0, l402, 0u32, ops::i32_add(l402, 16i32))?;
            ops::i32_store(vm, 0, l402, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l402, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l402, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l402, 16u32, l401)?;
            s_i32_7 = ops::i32_load(vm, 0, l397, 0u32)?;
            l403 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l404 = s_i32_7;
            ops::i32_store(vm, 0, l404, 0u32, ops::i32_add(l404, 16i32))?;
            ops::i32_store(vm, 0, l404, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l404, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l404, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l404, 16u32, l403)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l405 = s_i32_8;
            ops::i32_store(vm, 0, l405, 0u32, ops::i32_add(l405, 16i32))?;
            ops::i32_store(vm, 0, l405, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l405, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l405, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l406 = s_i32_9;
            ops::i32_store(vm, 0, l406, 0u32, ops::i32_add(l406, 16i32))?;
            ops::i32_store(vm, 0, l406, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l406, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l406, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l407 = s_i32_10;
            ops::i32_store(vm, 0, l407, 0u32, ops::i32_add(l407, 16i32))?;
            ops::i32_store(vm, 0, l407, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l407, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l407, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 28i32, 0i32, s_i32_2, l399, l400, s_i32_5, l402, l404, l405, l406, l407, host)?;
            l408 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l398, 8u32)?;
            l409 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l410 = s_i32_0;
            ops::i32_store(vm, 0, l410, 0u32, l408)?;
            ops::i64_store(vm, 0, l410, 8u32, l409)?;
            l411 = l410;
            return Ok(l411);
        } else {
        }
    }
    'blk_78: {
        if ops::i32_eq(l4, 2227i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l5, host)?;
            l412 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l412, 8u32)?;
            l413 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l414 = s_i32_0;
            l415 = 0i32;
            'blk_79: {
                'blk_80: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l415)) != 0 {
                        break 'blk_79;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l413, host)?;
                    l413 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_81: {
                        if ops::i64_ge_u(l413, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l413, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_82: {
                        if ops::i32_eq(s_i32_0, 2228i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l413, 1i64, host)?;
                            l413 = s_i64_0;
                            l415 = 1i32;
                        } else {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, l413, 2229i32, host)?;
                            l413 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l413, host)?;
                            l416 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l416, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l417 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l416, 0u32)?;
                            l418 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l417, 0u32)?;
                            l419 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l420 = s_i32_1;
                            ops::i32_store(vm, 0, l420, 0u32, l418)?;
                            ops::i32_store(vm, 0, l420, 4u32, l419)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l414, l420, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l417, 8u32)?;
                            l413 = s_i64_0;
                        }
                    }
                    continue 'blk_80;
                    break 'blk_80;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l414, 4u32)?;
            'blk_83: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l421 = s_i32_3;
            ops::i32_store(vm, 0, l421, 0u32, ops::i32_add(l421, 16i32))?;
            ops::i32_store(vm, 0, l421, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l421, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l421, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l422 = s_i32_4;
            ops::i32_store(vm, 0, l422, 0u32, ops::i32_add(l422, 16i32))?;
            ops::i32_store(vm, 0, l422, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l422, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l422, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l412, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l423 = s_i32_6;
            ops::i32_store(vm, 0, l423, 0u32, ops::i32_add(l423, 16i32))?;
            ops::i32_store(vm, 0, l423, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l423, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l423, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l424 = s_i32_7;
            ops::i32_store(vm, 0, l424, 0u32, ops::i32_add(l424, 16i32))?;
            ops::i32_store(vm, 0, l424, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l424, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l424, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l414, host)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l425 = s_i32_9;
            ops::i32_store(vm, 0, l425, 0u32, ops::i32_add(l425, 16i32))?;
            ops::i32_store(vm, 0, l425, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l425, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l425, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l426 = s_i32_10;
            ops::i32_store(vm, 0, l426, 0u32, ops::i32_add(l426, 16i32))?;
            ops::i32_store(vm, 0, l426, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l426, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l426, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 29i32, 0i32, s_i32_2, l421, l422, s_i32_5, l423, l424, s_i32_8, l425, l426, host)?;
            l427 = s_i32_0;
            l428 = l413;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l429 = s_i32_0;
            ops::i32_store(vm, 0, l429, 0u32, l427)?;
            ops::i64_store(vm, 0, l429, 8u32, l428)?;
            l430 = l429;
            return Ok(l430);
        } else {
        }
    }
    'blk_84: {
        if ops::i32_eq(l4, 2549i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l431 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l431, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l432 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l432, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l433 = s_i32_4;
            ops::i32_store(vm, 0, l433, 0u32, ops::i32_add(l433, 16i32))?;
            ops::i32_store(vm, 0, l433, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l433, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l433, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l434 = s_i32_6;
            ops::i32_store(vm, 0, l434, 0u32, ops::i32_add(l434, 16i32))?;
            ops::i32_store(vm, 0, l434, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l434, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l434, 12u32, 1i32)?;
            s_i32_7 = ops::i32_load(vm, 0, l431, 0u32)?;
            l435 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l436 = s_i32_7;
            ops::i32_store(vm, 0, l436, 0u32, ops::i32_add(l436, 16i32))?;
            ops::i32_store(vm, 0, l436, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l436, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l436, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l436, 16u32, l435)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l437 = s_i32_8;
            ops::i32_store(vm, 0, l437, 0u32, ops::i32_add(l437, 16i32))?;
            ops::i32_store(vm, 0, l437, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l437, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l437, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l438 = s_i32_9;
            ops::i32_store(vm, 0, l438, 0u32, ops::i32_add(l438, 16i32))?;
            ops::i32_store(vm, 0, l438, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l438, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l438, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l439 = s_i32_10;
            ops::i32_store(vm, 0, l439, 0u32, ops::i32_add(l439, 16i32))?;
            ops::i32_store(vm, 0, l439, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l439, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l439, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 30i32, 0i32, s_i32_2, s_i32_3, l433, s_i32_5, l434, l436, l437, l438, l439, host)?;
            l440 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l432, 8u32)?;
            l441 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l442 = s_i32_0;
            ops::i32_store(vm, 0, l442, 0u32, l440)?;
            ops::i64_store(vm, 0, l442, 8u32, l441)?;
            l443 = l442;
            return Ok(l443);
        } else {
        }
    }
    'blk_85: {
        if ops::i32_eq(l4, 2550i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l444 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l444, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l445 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l445, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l446 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l445, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l447 = s_i32_4;
            ops::i32_store(vm, 0, l447, 0u32, ops::i32_add(l447, 16i32))?;
            ops::i32_store(vm, 0, l447, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l447, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l447, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l448 = s_i32_6;
            ops::i32_store(vm, 0, l448, 0u32, ops::i32_add(l448, 16i32))?;
            ops::i32_store(vm, 0, l448, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l448, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l448, 12u32, 1i32)?;
            s_i32_7 = ops::i32_load(vm, 0, l444, 0u32)?;
            l449 = s_i32_7;
            s_i32_7 = ops::i32_load(vm, 0, l446, 0u32)?;
            l450 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l451 = s_i32_7;
            ops::i32_store(vm, 0, l451, 0u32, ops::i32_add(l451, 16i32))?;
            ops::i32_store(vm, 0, l451, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l451, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l451, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l451, 16u32, l449)?;
            ops::i32_store(vm, 0, l451, 20u32, l450)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l452 = s_i32_8;
            ops::i32_store(vm, 0, l452, 0u32, ops::i32_add(l452, 16i32))?;
            ops::i32_store(vm, 0, l452, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l452, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l452, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l453 = s_i32_9;
            ops::i32_store(vm, 0, l453, 0u32, ops::i32_add(l453, 16i32))?;
            ops::i32_store(vm, 0, l453, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l453, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l453, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l454 = s_i32_10;
            ops::i32_store(vm, 0, l454, 0u32, ops::i32_add(l454, 16i32))?;
            ops::i32_store(vm, 0, l454, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l454, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l454, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 31i32, 0i32, s_i32_2, s_i32_3, l447, s_i32_5, l448, l451, l452, l453, l454, host)?;
            l455 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l446, 8u32)?;
            l456 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l457 = s_i32_0;
            ops::i32_store(vm, 0, l457, 0u32, l455)?;
            ops::i64_store(vm, 0, l457, 8u32, l456)?;
            l458 = l457;
            return Ok(l458);
        } else {
        }
    }
    'blk_86: {
        if ops::i32_eq(l4, 2233i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l5, host)?;
            l459 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l459, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l460 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l460, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l461 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l463 = s_i32_0;
            ops::i32_store(vm, 0, l463, 0u32, ops::i32_add(l463, 16i32))?;
            ops::i32_store(vm, 0, l463, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l463, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l463, 12u32, 1i32)?;
            l462 = l463;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_87: {
                if ops::i64_lt_u(l461, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l461, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_88: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l461, 1i64, host)?;
                    l461 = s_i64_0;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l461, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l464 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l464, 0u32)?;
                    l465 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l466 = s_i32_0;
                    ops::i32_store(vm, 0, l466, 0u32, ops::i32_add(l466, 16i32))?;
                    ops::i32_store(vm, 0, l466, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l466, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l466, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l466, 16u32, l465)?;
                    l462 = l466;
                    s_i64_0 = ops::i64_load(vm, 0, l464, 8u32)?;
                    l461 = s_i64_0;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l460, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l467 = s_i32_4;
            ops::i32_store(vm, 0, l467, 0u32, ops::i32_add(l467, 16i32))?;
            ops::i32_store(vm, 0, l467, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l467, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l467, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_5 = ops::i32_load(vm, 0, l459, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l468 = s_i32_6;
            ops::i32_store(vm, 0, l468, 0u32, ops::i32_add(l468, 16i32))?;
            ops::i32_store(vm, 0, l468, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l468, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l468, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l469 = s_i32_8;
            ops::i32_store(vm, 0, l469, 0u32, ops::i32_add(l469, 16i32))?;
            ops::i32_store(vm, 0, l469, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l469, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l469, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l470 = s_i32_9;
            ops::i32_store(vm, 0, l470, 0u32, ops::i32_add(l470, 16i32))?;
            ops::i32_store(vm, 0, l470, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l470, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l470, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l471 = s_i32_10;
            ops::i32_store(vm, 0, l471, 0u32, ops::i32_add(l471, 16i32))?;
            ops::i32_store(vm, 0, l471, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l471, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l471, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 32i32, 0i32, s_i32_2, s_i32_3, l467, s_i32_5, l468, l462, l469, l470, l471, host)?;
            l472 = s_i32_0;
            l473 = l461;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l474 = s_i32_0;
            ops::i32_store(vm, 0, l474, 0u32, l472)?;
            ops::i64_store(vm, 0, l474, 8u32, l473)?;
            l475 = l474;
            return Ok(l475);
        } else {
        }
    }
    'blk_89: {
        if ops::i32_eq(l4, 2234i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l476 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l477 = s_i32_3;
            ops::i32_store(vm, 0, l477, 0u32, ops::i32_add(l477, 16i32))?;
            ops::i32_store(vm, 0, l477, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l477, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l477, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l478 = s_i32_4;
            ops::i32_store(vm, 0, l478, 0u32, ops::i32_add(l478, 16i32))?;
            ops::i32_store(vm, 0, l478, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l478, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l478, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l476, 0u32)?;
            l479 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l480 = s_i32_6;
            ops::i32_store(vm, 0, l480, 0u32, ops::i32_add(l480, 16i32))?;
            ops::i32_store(vm, 0, l480, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l480, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l480, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l480, 16u32, l479)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l481 = s_i32_7;
            ops::i32_store(vm, 0, l481, 0u32, ops::i32_add(l481, 16i32))?;
            ops::i32_store(vm, 0, l481, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l481, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l481, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l482 = s_i32_8;
            ops::i32_store(vm, 0, l482, 0u32, ops::i32_add(l482, 16i32))?;
            ops::i32_store(vm, 0, l482, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l482, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l482, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l483 = s_i32_9;
            ops::i32_store(vm, 0, l483, 0u32, ops::i32_add(l483, 16i32))?;
            ops::i32_store(vm, 0, l483, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l483, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l483, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l484 = s_i32_10;
            ops::i32_store(vm, 0, l484, 0u32, ops::i32_add(l484, 16i32))?;
            ops::i32_store(vm, 0, l484, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l484, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l484, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 33i32, 0i32, s_i32_2, l477, l478, s_i32_5, l480, l481, l482, l483, l484, host)?;
            l485 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l476, 8u32)?;
            l486 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l487 = s_i32_0;
            ops::i32_store(vm, 0, l487, 0u32, l485)?;
            ops::i64_store(vm, 0, l487, 8u32, l486)?;
            l488 = l487;
            return Ok(l488);
        } else {
        }
    }
    'blk_90: {
        if ops::i32_eq(l4, 2235i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_91: {
                if ops::i32_eq(l4, 2236i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_92: {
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
    'blk_93: {
        if s_i32_0 != 0 {
            l489 = l5;
            'blk_94: {
                if ops::i32_eq(l4, 2551i32) != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l489, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l494 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l494, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
                    l495 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l494, 0u32)?;
                    l492 = s_i32_0;
                    l493 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l495, 0u32)?;
                    l490 = s_i32_0;
                    l491 = 1i32;
                    s_i64_0 = ops::i64_load(vm, 0, l495, 8u32)?;
                    l489 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l489, host)?;
                    l496 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l496, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l497 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l496, 0u32)?;
                    l490 = s_i32_0;
                    l491 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l497, 0u32)?;
                    l492 = s_i32_0;
                    l493 = 1i32;
                    s_i64_0 = ops::i64_load(vm, 0, l497, 8u32)?;
                    l489 = s_i64_0;
                }
            }
            'blk_95: {
                if ops::i32_eq(l4, 2235i32) != 0 {
                    s_i32_0 = 34i32;
                } else {
                    'blk_96: {
                        if ops::i32_eq(l4, 2236i32) != 0 {
                            s_i32_0 = 35i32;
                        } else {
                            'blk_97: {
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
            l498 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l499 = s_i32_3;
            ops::i32_store(vm, 0, l499, 0u32, ops::i32_add(l499, 16i32))?;
            ops::i32_store(vm, 0, l499, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l499, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l499, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l500 = s_i32_4;
            ops::i32_store(vm, 0, l500, 0u32, ops::i32_add(l500, 16i32))?;
            ops::i32_store(vm, 0, l500, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l500, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l500, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_0 = l498;
            s_i32_1 = 0i32;
            s_i32_3 = l499;
            s_i32_4 = l500;
            'blk_98: {
                if ops::i32_eqz(l491) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l501 = l490;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l502 = s_i32_6;
            ops::i32_store(vm, 0, l502, 0u32, ops::i32_add(l502, 16i32))?;
            ops::i32_store(vm, 0, l502, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l502, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l502, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l502, 16u32, l501)?;
            s_i32_6 = l502;
            'blk_99: {
                if ops::i32_eqz(l493) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l503 = l492;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l504 = s_i32_7;
            ops::i32_store(vm, 0, l504, 0u32, ops::i32_add(l504, 16i32))?;
            ops::i32_store(vm, 0, l504, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l504, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l504, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l504, 16u32, l503)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l505 = s_i32_8;
            ops::i32_store(vm, 0, l505, 0u32, ops::i32_add(l505, 16i32))?;
            ops::i32_store(vm, 0, l505, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l505, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l505, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l506 = s_i32_9;
            ops::i32_store(vm, 0, l506, 0u32, ops::i32_add(l506, 16i32))?;
            ops::i32_store(vm, 0, l506, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l506, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l506, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l507 = s_i32_10;
            ops::i32_store(vm, 0, l507, 0u32, ops::i32_add(l507, 16i32))?;
            ops::i32_store(vm, 0, l507, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l507, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l507, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, l504, l505, l506, l507, host)?;
            l508 = s_i32_0;
            l509 = l489;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l510 = s_i32_0;
            ops::i32_store(vm, 0, l510, 0u32, l508)?;
            ops::i64_store(vm, 0, l510, 8u32, l509)?;
            l511 = l510;
            return Ok(l511);
        } else {
        }
    }
    'blk_100: {
        if ops::i32_eq(l4, 2552i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l4, 2459i32);
        }
    }
    'blk_101: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l512 = s_i32_0;
            'blk_102: {
                if ops::i32_eq(l4, 2552i32) != 0 {
                    s_i32_0 = 38i32;
                } else {
                    s_i32_0 = 40i32;
                }
            }
            l513 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l512, 0u32)?;
            l514 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l515 = s_i32_2;
            ops::i32_store(vm, 0, l515, 0u32, ops::i32_add(l515, 16i32))?;
            ops::i32_store(vm, 0, l515, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l515, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l515, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l515, 16u32, l514)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l513, 0i32, l515, host)?;
            l516 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l512, 8u32)?;
            l517 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l518 = s_i32_0;
            ops::i32_store(vm, 0, l518, 0u32, l516)?;
            ops::i64_store(vm, 0, l518, 8u32, l517)?;
            l519 = l518;
            return Ok(l519);
        } else {
        }
    }
    'blk_103: {
        if ops::i32_eq(l4, 2456i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l520 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l520, 8u32)?;
            l521 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l522 = s_i32_0;
            l523 = 0i32;
            'blk_104: {
                'blk_105: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l523)) != 0 {
                        break 'blk_104;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l521, host)?;
                    l521 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_106: {
                        if ops::i64_ge_u(l521, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l521, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_107: {
                        if ops::i32_ne(s_i32_0, 2458i32) != 0 {
                            l523 = 1i32;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l521, 1i64, host)?;
                            l521 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l521, host)?;
                            l524 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l524, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l521 = s_i64_0;
                            l525 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 34usize, 0i32, host)?;
                            l526 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l528 = s_i32_0;
                            ops::i32_store(vm, 0, l528, 0u32, ops::i32_add(l528, 16i32))?;
                            ops::i32_store(vm, 0, l528, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l528, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l528, 12u32, 1i32)?;
                            l527 = l528;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_108: {
                                if ops::i64_lt_u(l521, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l521, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_109: {
                                if s_i32_0 != 0 {
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l521, 1i64, host)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, s_i64_1, 316i32, host)?;
                                    l521 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l521, host)?;
                                    l529 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l529, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                                    l530 = s_i32_0;
                                    l525 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l529, 0u32)?;
                                    l526 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l530, 0u32)?;
                                    l527 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l530, 8u32)?;
                                    l521 = s_i64_0;
                                }
                            }
                            vm.enter_call()?;
                            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l521, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l531 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l524, 0u32)?;
                            l532 = s_i32_1;
                            l533 = l525;
                            l534 = l526;
                            l535 = l527;
                            s_i32_1 = ops::i32_load(vm, 0, l531, 0u32)?;
                            l536 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                            l537 = s_i32_1;
                            ops::i32_store(vm, 0, l537, 0u32, l532)?;
                            ops::i32_store8(vm, 0, l537, 4u32, l533)?;
                            ops::i32_store(vm, 0, l537, 8u32, l534)?;
                            ops::i32_store(vm, 0, l537, 12u32, l535)?;
                            ops::i32_store(vm, 0, l537, 16u32, l536)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l522, l537, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l531, 8u32)?;
                            l521 = s_i64_0;
                        }
                    }
                    continue 'blk_105;
                    break 'blk_105;
                }
            }
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l521, host)?;
            l521 = s_i64_0;
            l538 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l520, 0u32)?;
            l540 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l541 = s_i32_0;
            ops::i32_store(vm, 0, l541, 0u32, ops::i32_add(l541, 16i32))?;
            ops::i32_store(vm, 0, l541, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l541, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l541, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l541, 16u32, l540)?;
            l539 = l541;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_110: {
                if ops::i64_lt_u(l521, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l521, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_111: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l521, 1i64, host)?;
                    l521 = s_i64_0;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l521, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l542 = s_i32_0;
                    l538 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l520, 0u32)?;
                    l543 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l542, 0u32)?;
                    l544 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                    l545 = s_i32_0;
                    ops::i32_store(vm, 0, l545, 0u32, ops::i32_add(l545, 16i32))?;
                    ops::i32_store(vm, 0, l545, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l545, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l545, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l545, 16u32, l543)?;
                    ops::i32_store(vm, 0, l545, 20u32, l544)?;
                    l539 = l545;
                    s_i64_0 = ops::i64_load(vm, 0, l542, 8u32)?;
                    l521 = s_i64_0;
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, l521, 2457i32, host)?;
            l521 = s_i64_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l546 = s_i32_3;
            ops::i32_store(vm, 0, l546, 0u32, ops::i32_add(l546, 16i32))?;
            ops::i32_store(vm, 0, l546, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l546, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l546, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l547 = s_i32_4;
            ops::i32_store(vm, 0, l547, 0u32, ops::i32_add(l547, 16i32))?;
            ops::i32_store(vm, 0, l547, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l547, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l547, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l548 = s_i32_6;
            ops::i32_store(vm, 0, l548, 0u32, ops::i32_add(l548, 16i32))?;
            ops::i32_store(vm, 0, l548, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l548, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l548, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l549 = s_i32_8;
            ops::i32_store(vm, 0, l549, 0u32, ops::i32_add(l549, 16i32))?;
            ops::i32_store(vm, 0, l549, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l549, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l549, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l522, host)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l550 = s_i32_10;
            ops::i32_store(vm, 0, l550, 0u32, ops::i32_add(l550, 16i32))?;
            ops::i32_store(vm, 0, l550, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l550, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l550, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 39i32, l538, s_i32_2, l546, l547, s_i32_5, l548, l539, l549, s_i32_9, l550, host)?;
            l551 = s_i32_0;
            l552 = l521;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l553 = s_i32_0;
            ops::i32_store(vm, 0, l553, 0u32, l551)?;
            ops::i64_store(vm, 0, l553, 8u32, l552)?;
            l554 = l553;
            return Ok(l554);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_b14e405c1700(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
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
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l15 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l15)?;
            ops::i32_store(vm, 0, l19, 4u32, l16)?;
            ops::i32_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = l19;
        } else {
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l20)?;
            ops::i32_store(vm, 0, l23, 4u32, l21)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = l23;
        }
    }
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l25 = s_i32_0;
    l26 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l26)) != 0 {
                break 'blk_6;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 2206i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                    l2 = s_i64_0;
                    l27 = 0i32;
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i32_eqz(l27)) != 0 {
                                break 'blk_10;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
                            l2 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_12: {
                                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l28 = s_i32_0;
                            'blk_13: {
                                if ops::i32_eq(l28, 2207i32) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                    l2 = s_i64_0;
                                    l27 = 1i32;
                                } else {
                                    'blk_14: {
                                        if ops::i32_ne(l28, 2208i32) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                    l2 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
                                    l29 = s_i32_0;
                                    l30 = 0i32;
                                    'blk_15: {
                                        'blk_16: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i32_eqz(l30)) != 0 {
                                                break 'blk_15;
                                            }
                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
                                            l2 = s_i64_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                            'blk_17: {
                                                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                            'blk_18: {
                                                if ops::i32_eq(s_i32_0, 2209i32) != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                                    l2 = s_i64_0;
                                                    l30 = 1i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l2, host)?;
                                                    l31 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_1, l24, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l29, s_i32_1, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
                                                    l2 = s_i64_0;
                                                }
                                            }
                                            continue 'blk_16;
                                            break 'blk_16;
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
                                    l2 = s_i64_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                    'blk_19: {
                                        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                    l32 = s_i32_0;
                                    'blk_20: {
                                        if ops::i32_eq(l32, 316i32) != 0 {
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l29, host)?;
                                            l33 = s_i32_1;
                                            l34 = 0i32;
                                            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 17usize, host)?;
                                            l35 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
                                            l36 = s_i32_1;
                                            ops::i32_store(vm, 0, l36, 0u32, l33)?;
                                            ops::i32_store8(vm, 0, l36, 4u32, l34)?;
                                            ops::i32_store(vm, 0, l36, 8u32, l35)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l25, l36, host)?;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                            l2 = s_i64_0;
                                        } else {
                                            'blk_21: {
                                                if ops::i32_eq(l32, 2454i32) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l2, host)?;
                                                    l37 = s_i32_0;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l29, host)?;
                                                    l38 = s_i32_1;
                                                    l39 = 2i32;
                                                    s_i32_1 = ops::i32_load(vm, 0, l37, 0u32)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_1, l24, host)?;
                                                    l40 = s_i32_1;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
                                                    l41 = s_i32_1;
                                                    ops::i32_store(vm, 0, l41, 0u32, l38)?;
                                                    ops::i32_store8(vm, 0, l41, 4u32, l39)?;
                                                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l25, l41, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l37, 8u32)?;
                                                    l2 = s_i64_0;
                                                }
                                            }
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l2, 2210i32, host)?;
                                    l2 = s_i64_0;
                                }
                            }
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                } else {
                    l26 = 1i32;
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l2, host)?;
    l42 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, s_i64_1, 2204i32, host)?;
    l2 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l43 = s_i32_0;
    l44 = l14;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l46 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l7, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l25, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l24, host)?;
    l49 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 28i32, host)?;
    l50 = s_i32_0;
    ops::i32_store8(vm, 0, l50, 0u32, l43)?;
    ops::i32_store(vm, 0, l50, 4u32, l44)?;
    ops::i32_store(vm, 0, l50, 8u32, l45)?;
    ops::i32_store(vm, 0, l50, 12u32, l46)?;
    ops::i32_store(vm, 0, l50, 16u32, l47)?;
    ops::i32_store(vm, 0, l50, 20u32, l48)?;
    ops::i32_store(vm, 0, l50, 24u32, l49)?;
    l51 = l50;
    l52 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i32_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    l54 = l53;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_92993bc7b2bc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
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
        let mut l43: i64 = 0i64;
        let mut l44: i64 = 0i64;
        let mut l45: i32 = 0i32;
        let mut l46: i64 = 0i64;
        let mut l47: i64 = 0i64;
        let mut l48: i64 = 0i64;
        let mut l49: i64 = 0i64;
        let mut l50: i64 = 0i64;
        let mut l51: i32 = 0i32;
        let mut l52: i32 = 0i32;
        let mut l53: i64 = 0i64;
        let mut l54: i64 = 0i64;
        let mut l55: i64 = 0i64;
        let mut l56: i32 = 0i32;
        let mut l57: i64 = 0i64;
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
                                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l11, host);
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
                        let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l16, host);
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
                                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l20, host);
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
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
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
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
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
            if ops::i32_eq(l3, 2240i32) != 0 {
                let __t15 = l0;
                let __t16 = l2;
                return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 16usize, __t15, __t16);
            } else {
            }
        }
        'blk_44: {
            if ops::i32_eq(l3, 2211i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l43 = s_i64_0;
                l44 = l43;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_45: {
                    if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l43, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_46: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l0, l43, host)?;
                        l44 = s_i64_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                        l45 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
                        l44 = s_i64_0;
                    }
                }
                'blk_47: {
                    'blk_48: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_47;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l44, host)?;
                        l44 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_49: {
                            if ops::i64_ge_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l44, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_50: {
                            if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l44, 1i64, host)?;
                                l46 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l46));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l44, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l44 = s_i64_0;
                            }
                        }
                        continue 'blk_48;
                        break 'blk_48;
                    }
                }
                l47 = l44;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l47));
            } else {
            }
        }
        'blk_51: {
            if ops::i32_eq(l3, 2213i32) != 0 {
                l48 = l4;
                'blk_52: {
                    'blk_53: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_52;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l48, host)?;
                        l48 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_54: {
                            if ops::i64_ge_u(l48, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l48, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_55: {
                            if ops::i32_eq(s_i32_0, 2214i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l48, 1i64, host)?;
                                l49 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l49));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l48, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l48 = s_i64_0;
                            }
                        }
                        continue 'blk_53;
                        break 'blk_53;
                    }
                }
                l50 = l48;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l50));
            } else {
            }
        }
        'blk_56: {
            if ops::i32_eq(l3, 2448i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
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
        'blk_57: {
            if ops::i32_eq(l3, 2449i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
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
        'blk_58: {
            if ops::i32_eq(l3, 2450i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l51 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l51, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l52 = s_i32_0;
                s_i64_2 = ops::i64_load(vm, 0, l52, 8u32)?;
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t21 = l0;
                let __t22 = s_i64_1;
                l0 = __t21;
                l1 = __t22;
                continue 'self_tail;
            } else {
            }
        }
        'blk_59: {
            if ops::i32_eq(l3, 2453i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l53 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_60: {
                    if ops::i64_lt_u(l53, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l53, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_61: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l53, 1i64, host)?;
                        l54 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l54));
                    } else {
                        let __t23 = l0;
                        let __t24 = l53;
                        l0 = __t23;
                        l1 = __t24;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        'blk_62: {
            if ops::i32_eq(l3, 2541i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = ops::i32_eq(l3, 2542i32);
            }
        }
        'blk_63: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l55 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l55, host)?;
                l56 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l56, 8u32)?;
                l57 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l57));
            } else {
            }
        }
        'blk_64: {
            if ops::i32_eq(l3, 2517i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_65: {
                    if ops::i32_eq(l3, 2524i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_66: {
                            if ops::i32_ge_u(l3, 2529i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l3, 2532i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_67: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_68: {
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
        'blk_69: {
            if s_i32_0 != 0 {
                let __t25 = l0;
                let __t26 = l4;
                l0 = __t25;
                l1 = __t26;
                continue 'self_tail;
            } else {
            }
        }
        'blk_70: {
            if ops::i32_ge_u(l3, 2512i32) != 0 {
                s_i32_0 = ops::i32_le_u(l3, 2516i32);
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_71: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_72: {
                    if ops::i32_ge_u(l3, 2518i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l3, 2523i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_73: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_74: {
                            if ops::i32_ge_u(l3, 2525i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l3, 2528i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_75: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_76: {
                                    if ops::i32_ge_u(l3, 2533i32) != 0 {
                                        s_i32_0 = ops::i32_le_u(l3, 2540i32);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_77: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        'blk_78: {
                                            if ops::i32_eq(l3, 2544i32) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                'blk_79: {
                                                    if ops::i32_eq(l3, 2546i32) != 0 {
                                                        s_i32_0 = 1i32;
                                                    } else {
                                                        'blk_80: {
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
        'blk_81: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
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
        'blk_82: {
            if ops::i32_eq(l3, 2545i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = ops::i32_eq(l3, 2584i32);
            }
        }
        'blk_83: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t29 = l0;
                let __t30 = s_i64_1;
                l0 = __t29;
                l1 = __t30;
                continue 'self_tail;
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_92993bc7b2bc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_92993bc7b2bc_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0c56c058efb8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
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
                                            s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                                            l47 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    l48 = 1i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                                                    l49 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                                                    l50 = s_i32_0;
                                                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                                                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                                                    l51 = l50;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                                    l52 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l52, 0u32, l48)?;
                                                    ops::i32_store(vm, 0, l52, 4u32, l49)?;
                                                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                                                    s_i32_0 = l52;
                                                } else {
                                                    l53 = 0i32;
                                                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 17usize, host)?;
                                                    l54 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                                                    l55 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                                    l56 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l56, 0u32, l53)?;
                                                    ops::i32_store(vm, 0, l56, 4u32, l54)?;
                                                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                                                    s_i32_0 = l56;
                                                }
                                            }
                                            l57 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l0, l39, l57, host)?;
                                            l58 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l58, 8u32)?;
                                            l4 = s_i64_0;
                                            s_i32_1 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
                                            l59 = s_i32_1;
                                            l60 = l47;
                                            s_i32_1 = ops::i32_load(vm, 0, l37, 0u32)?;
                                            l61 = s_i32_1;
                                            s_i32_1 = ops::i32_load(vm, 0, l38, 0u32)?;
                                            l62 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l40, host)?;
                                            l63 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                                            l64 = s_i32_1;
                                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                            l65 = l64;
                                            s_i32_1 = ops::i32_load(vm, 0, l58, 0u32)?;
                                            l66 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 28i32, host)?;
                                            l67 = s_i32_1;
                                            ops::i32_store8(vm, 0, l67, 0u32, l59)?;
                                            ops::i32_store(vm, 0, l67, 4u32, l60)?;
                                            ops::i32_store(vm, 0, l67, 8u32, l61)?;
                                            ops::i32_store(vm, 0, l67, 12u32, l62)?;
                                            ops::i32_store(vm, 0, l67, 16u32, l63)?;
                                            ops::i32_store(vm, 0, l67, 20u32, l65)?;
                                            ops::i32_store(vm, 0, l67, 24u32, l66)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l7, l67, host)?;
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
    l68 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l5, host)?;
    l75 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    l77 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    l79 = l78;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
    l81 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l6, host)?;
    l82 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l7, host)?;
    l83 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 64i32, host)?;
    l84 = s_i32_0;
    ops::i32_store8(vm, 0, l84, 0u32, l68)?;
    ops::i64_store(vm, 0, l84, 8u32, l69)?;
    ops::i64_store(vm, 0, l84, 16u32, l70)?;
    ops::i32_store8(vm, 0, l84, 24u32, l71)?;
    ops::i32_store(vm, 0, l84, 28u32, l72)?;
    ops::i32_store(vm, 0, l84, 32u32, l73)?;
    ops::i32_store(vm, 0, l84, 36u32, l74)?;
    ops::i32_store(vm, 0, l84, 40u32, l75)?;
    ops::i32_store(vm, 0, l84, 44u32, l77)?;
    ops::i32_store(vm, 0, l84, 48u32, l79)?;
    ops::i32_store(vm, 0, l84, 52u32, l81)?;
    ops::i32_store(vm, 0, l84, 56u32, l82)?;
    ops::i32_store(vm, 0, l84, 60u32, l83)?;
    l85 = l84;
    l86 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l87 = s_i32_0;
    ops::i32_store(vm, 0, l87, 0u32, l85)?;
    ops::i64_store(vm, 0, l87, 8u32, l86)?;
    l88 = l87;
    return Ok(l88);
    }

    #[inline(never)]
    pub fn f_75c632ca44b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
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
    let mut s_i32_11: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    l4 = 1i64;
    l5 = 0i64;
    l6 = 0i32;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l7 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l4, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 2i64, host)?;
                    l3 = s_i64_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l8, 270i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
                            l9 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
                            l3 = s_i64_0;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l8, 260i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l3, host)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                                    'blk_7: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, l10, 16u32)?;
                                    l3 = s_i64_0;
                                } else {
                                    'blk_8: {
                                        if ops::i32_eq(l8, 203i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l3, host)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                                            'blk_9: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
                                            l3 = s_i64_0;
                                        } else {
                                            'blk_10: {
                                                if ops::i32_eq(l8, 6i32) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l3, host)?;
                                                    l12 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                                                    'blk_11: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            return Err(WasmTrap::Unreachable);
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, l12, 16u32)?;
                                                    l3 = s_i64_0;
                                                } else {
                                                    'blk_12: {
                                                        if ops::i32_eq(l8, 2206i32) != 0 {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 1i64, host)?;
                                                            l5 = s_i64_0;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                            l3 = s_i64_0;
                                                        } else {
                                                            'blk_13: {
                                                                if ops::i32_eq(l8, 2207i32) != 0 {
                                                                    'blk_14: {
                                                                        if ops::i64_eq(l5, 0i64) != 0 {
                                                                            return Err(WasmTrap::Unreachable);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l5, 1i64, host)?;
                                                                    l5 = s_i64_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                    l3 = s_i64_0;
                                                                } else {
                                                                    'blk_15: {
                                                                        if ops::i32_eq(l8, 2203i32) != 0 {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                                                                            l4 = s_i64_0;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                            l3 = s_i64_0;
                                                                        } else {
                                                                            'blk_16: {
                                                                                if ops::i32_eq(l8, 2204i32) != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l4, 1i64, host)?;
                                                                                    l4 = s_i64_0;
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                    l3 = s_i64_0;
                                                                                } else {
                                                                                    'blk_17: {
                                                                                        if ops::i64_eq(l5, 0i64) != 0 {
                                                                                            'blk_18: {
                                                                                                if ops::i32_eq(l8, 2454i32) != 0 {
                                                                                                    l6 = 1i32;
                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                                    l3 = s_i64_0;
                                                                                                } else {
                                                                                                    'blk_19: {
                                                                                                        if ops::i32_eq(l8, 2211i32) != 0 {
                                                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
                                                                                                            l13 = s_i64_0;
                                                                                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                                                                                            'blk_20: {
                                                                                                                if ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                                                                                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                                                                                                } else {
                                                                                                                    s_i32_0 = 0i32;
                                                                                                                }
                                                                                                            }
                                                                                                            'blk_21: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l13, 1i64, host)?;
                                                                                                                    l3 = s_i64_0;
                                                                                                                } else {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l13, host)?;
                                                                                                                    l14 = s_i32_0;
                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                                                                                                                    l15 = s_i32_0;
                                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                                                                                                                    'blk_22: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                                                                                            s_i32_0 = ops::i32_eq(s_i32_0, 599i32);
                                                                                                                        } else {
                                                                                                                            s_i32_0 = 0i32;
                                                                                                                        }
                                                                                                                    }
                                                                                                                    'blk_23: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = l2;
                                                                                                                        } else {
                                                                                                                            s_i32_0 = l15;
                                                                                                                        }
                                                                                                                    }
                                                                                                                    l16 = s_i32_0;
                                                                                                                    s_i32_3 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
                                                                                                                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l17 = s_i32_4;
                                                                                                                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                                                                                                                    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l18 = s_i32_5;
                                                                                                                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                                                                                                                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l19 = s_i32_7;
                                                                                                                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                                                                                                                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l20 = s_i32_8;
                                                                                                                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                                                                                                                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l21 = s_i32_9;
                                                                                                                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                                                                                                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l22 = s_i32_10;
                                                                                                                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                                                                                                                    s_i32_11 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l23 = s_i32_11;
                                                                                                                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, 16i32, 0i32, s_i32_3, l17, l18, l16, l19, l20, l21, l22, l23, host)?;
                                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l7, s_i32_1, host)?;
                                                                                                                    s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
                                                                                                                    l3 = s_i64_0;
                                                                                                                }
                                                                                                            }
                                                                                                        } else {
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                                            l3 = s_i64_0;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        } else {
                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                            l3 = s_i64_0;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_24: {
        if l6 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l24 = s_i32_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l25 = s_i32_3;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l26 = s_i32_4;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 16usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l27 = s_i32_6;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l7, host)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l28 = s_i32_8;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l29 = s_i32_9;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l30 = s_i32_10;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, 0i32, l24, s_i32_2, l25, l26, s_i32_5, l27, s_i32_7, l28, l29, l30, host)?;
    l31 = s_i32_0;
    l32 = l31;
    l33 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l32)?;
    ops::i64_store(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_08fed1f8a5e5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 15i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l4 = s_i32_0;
    l5 = l4;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_2: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l6 = s_i32_0;
            l7 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l9 = s_i32_0;
            l10 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
                    l11 = s_i32_0;
                    'blk_5: {
                        vm.enter_call()?;
                        let __call_res = Self::f_08fed1f8a5e5(vm, dispatch, g_map, c_map, l11, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l6, s_i32_1, host)?;
                    }
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
            l5 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l12 = s_i32_0;
    l13 = l12;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l14 = s_i32_0;
            l15 = l12;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l17 = s_i32_0;
            l18 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l18, l17) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
                    l19 = s_i32_0;
                    'blk_9: {
                        s_i32_1 = ops::i32_load(vm, 0, l19, 0u32)?;
                        l20 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_08fed1f8a5e5(vm, dispatch, g_map, c_map, s_i32_1, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        l21 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                        l22 = s_i32_1;
                        ops::i32_store(vm, 0, l22, 0u32, l20)?;
                        ops::i32_store(vm, 0, l22, 4u32, l21)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l14, l22, host)?;
                    }
                    l18 = ops::i32_add(l18, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
            l13 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    l23 = s_i32_0;
    l24 = l23;
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_10: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l25 = s_i32_0;
            l26 = l23;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
            l28 = s_i32_0;
            l29 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l29, l28) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
                    l30 = s_i32_0;
                    'blk_13: {
                        s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
                        l31 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
                        l32 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 8u32)?;
                        l33 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                        l34 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 16u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_08fed1f8a5e5(vm, dispatch, g_map, c_map, s_i32_1, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        l35 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                        l36 = s_i32_1;
                        ops::i32_store(vm, 0, l36, 0u32, l31)?;
                        ops::i32_store8(vm, 0, l36, 4u32, l32)?;
                        ops::i32_store(vm, 0, l36, 8u32, l33)?;
                        ops::i32_store(vm, 0, l36, 12u32, l34)?;
                        ops::i32_store(vm, 0, l36, 16u32, l35)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l25, l36, host)?;
                    }
                    l29 = ops::i32_add(l29, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l25, host)?;
            l24 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 16i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 599i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            l37 = l1;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l0, 8u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l0, 12u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l0, 16u32)?;
    s_i32_6 = ops::i32_load(vm, 0, l0, 24u32)?;
    s_i32_10 = ops::i32_load(vm, 0, l0, 40u32)?;
    let __t0 = l2;
    let __t1 = s_i32_1;
    let __t2 = s_i32_2;
    let __t3 = s_i32_3;
    let __t4 = s_i32_4;
    let __t5 = l37;
    let __t6 = s_i32_6;
    let __t7 = l5;
    let __t8 = l13;
    let __t9 = l24;
    let __t10 = s_i32_10;
    return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(c_map, 7usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6, __t7, __t8, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_08fed1f8a5e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_08fed1f8a5e5_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0208243df46a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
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
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l1, 2240i32, host)?;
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
                        if ops::i32_eq(l4, 2240i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                            l3 = s_i64_0;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l4, 2241i32) != 0 {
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
    pub fn f_40495c54ce5b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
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
        let mut l43: i64 = 0i64;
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
                                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l11, host);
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
                        let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l16, host);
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
                                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l20, host);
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
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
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
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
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
            if ops::i32_eq(l3, 2240i32) != 0 {
                let __t15 = l0;
                let __t16 = l2;
                return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 16usize, __t15, __t16);
            } else {
            }
        }
        'blk_44: {
            if ops::i32_eq(l3, 2211i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l43 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_45: {
                    if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l43, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_46: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l0, l43, host)?;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                        s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    }
                }
                l44 = s_i64_0;
                'blk_47: {
                    'blk_48: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_47;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l44, host)?;
                        l44 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_49: {
                            if ops::i64_ge_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l44, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_50: {
                            if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l44, 1i64, host)?;
                                l45 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l45));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l44, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l44 = s_i64_0;
                            }
                        }
                        continue 'blk_48;
                        break 'blk_48;
                    }
                }
                l46 = l44;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l46));
            } else {
            }
        }
        'blk_51: {
            if ops::i32_eq(l3, 2213i32) != 0 {
                l47 = l4;
                'blk_52: {
                    'blk_53: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_52;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l47, host)?;
                        l47 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_54: {
                            if ops::i64_ge_u(l47, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l47, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_55: {
                            if ops::i32_eq(s_i32_0, 2214i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l47, 1i64, host)?;
                                l48 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l48));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l47, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l47 = s_i64_0;
                            }
                        }
                        continue 'blk_53;
                        break 'blk_53;
                    }
                }
                l49 = l47;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l49));
            } else {
            }
        }
        'blk_56: {
            if ops::i32_eq(l3, 2448i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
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
        'blk_57: {
            if ops::i32_eq(l3, 2449i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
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
        'blk_58: {
            if ops::i32_eq(l3, 2450i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l50 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l50, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l51 = s_i32_0;
                s_i64_2 = ops::i64_load(vm, 0, l51, 8u32)?;
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t21 = l0;
                let __t22 = s_i64_1;
                l0 = __t21;
                l1 = __t22;
                continue 'self_tail;
            } else {
            }
        }
        'blk_59: {
            if ops::i32_eq(l3, 2453i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l52 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_60: {
                    if ops::i64_lt_u(l52, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l52, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_61: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l52, 1i64, host)?;
                        l53 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l53));
                    } else {
                        let __t23 = l0;
                        let __t24 = l52;
                        l0 = __t23;
                        l1 = __t24;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        'blk_62: {
            if ops::i32_eq(l3, 2541i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = ops::i32_eq(l3, 2542i32);
            }
        }
        'blk_63: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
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
        'blk_64: {
            if ops::i32_eq(l3, 2517i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_65: {
                    if ops::i32_eq(l3, 2524i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_66: {
                            if ops::i32_ge_u(l3, 2529i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l3, 2532i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_67: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_68: {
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
        'blk_69: {
            if s_i32_0 != 0 {
                let __t25 = l0;
                let __t26 = l4;
                l0 = __t25;
                l1 = __t26;
                continue 'self_tail;
            } else {
            }
        }
        'blk_70: {
            if ops::i32_ge_u(l3, 2512i32) != 0 {
                s_i32_0 = ops::i32_le_u(l3, 2516i32);
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_71: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_72: {
                    if ops::i32_ge_u(l3, 2518i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l3, 2523i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_73: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_74: {
                            if ops::i32_ge_u(l3, 2525i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l3, 2528i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_75: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_76: {
                                    if ops::i32_ge_u(l3, 2533i32) != 0 {
                                        s_i32_0 = ops::i32_le_u(l3, 2540i32);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_77: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        'blk_78: {
                                            if ops::i32_eq(l3, 2544i32) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                'blk_79: {
                                                    if ops::i32_eq(l3, 2546i32) != 0 {
                                                        s_i32_0 = 1i32;
                                                    } else {
                                                        'blk_80: {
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
        'blk_81: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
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
        'blk_82: {
            if ops::i32_eq(l3, 2545i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = ops::i32_eq(l3, 2584i32);
            }
        }
        'blk_83: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t29 = l0;
                let __t30 = s_i64_1;
                l0 = __t29;
                l1 = __t30;
                continue 'self_tail;
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_40495c54ce5b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_40495c54ce5b_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e8da4f73cede(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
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
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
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
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i64 = 0i64;
    let mut l183: i64 = 0i64;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i64_11: i64 = 0i64;
    let mut s_i32_12: i32 = 0i32;
    let mut s_i32_13: i32 = 0i32;
    let mut s_i32_14: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 20u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 24u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 28u32)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 0i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_ne(l12, 0i32), host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_5 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l4, l5, l6, l12, s_i32_5, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 2i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 3i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2578i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2673i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l10, 16u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l18 = s_i32_0;
            l19 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l19, l18) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
                    l20 = s_i32_0;
                    'blk_7: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
                        dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
                        s_i64_2 = ops::i64_load(vm, 0, l20, 0u32)?;
                        dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
                        s_i64_2 = ops::i64_load(vm, 0, l20, 8u32)?;
                        dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
                    }
                    l19 = ops::i32_add(l19, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2579i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 4i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l21 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 0u32)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 8u32)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 5i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, ops::i64_extend_i32_u(l12), host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 6i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2578i32, host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            l22 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
            l24 = s_i32_0;
            l25 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l25, l24) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
                    l26 = s_i32_0;
                    'blk_13: {
                        vm.enter_call()?;
                        let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l26, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l25 = ops::i32_add(l25, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2579i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 7i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l27 = 0i64;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l27, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_15;
                    }
                    'blk_17: {
                        if ops::i64_gt_u(l27, 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                        } else {
                        }
                    }
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, l27, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l27, 1i64, host)?;
                    l27 = s_i64_0;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 8i32, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, ops::i64_extend_i32_u(l12), host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 9i32, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2548i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, ops::i64_extend_i32_u(l12), host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 10i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2580i32, host)?;
            vm.deduct_1(host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 11i32, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2202i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            'blk_22: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
                    s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l0, l13, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 12i32, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2198i32, host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            'blk_24: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 13i32, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 17i32, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
            l29 = ops::i32_ne(l12, 0i32);
            s_i32_1 = ops::i32_load(vm, 0, l10, 8u32)?;
            l30 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
            l31 = s_i32_1;
            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, l31, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l28, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 14i32, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2201i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            'blk_28: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
                    s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 15i32, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 40u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
            l32 = s_i32_0;
            s_i32_3 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l3, 8u32)?;
            s_i32_12 = ops::i32_load(vm, 0, l32, 12u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 18usize, l0, l1, l2, s_i32_3, s_i32_4, l4, l5, l6, l7, l8, l9, l32, s_i32_12, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 16i32, host)?;
    'blk_30: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l33 = s_i32_0;
            l34 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
            l36 = s_i32_0;
            l37 = 0i32;
            'blk_31: {
                'blk_32: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l37, l36) != 0 {
                        break 'blk_31;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l35, ops::i32_mul(l37, 4i32)), 0u32)?;
                    l38 = s_i32_0;
                    'blk_33: {
                        s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l38, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l33, s_i32_1, host)?;
                    }
                    l37 = ops::i32_add(l37, 1i32);
                    continue 'blk_32;
                    break 'blk_32;
                }
            }
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l33, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 23usize, l1, l2, l3, l13, s_i32_4, host)?;
            l39 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2211i32, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l13, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l1, 32u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l40), host)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                    l42 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 16u32)?;
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_36: {
                                if ops::i32_ne(l42, s_i32_1) != 0 {
                                    vm.deduct_1(host)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_2, ops::i64_extend_i32_u(l42), host)?;
                                    s_i32_3 = ops::i32_load(vm, 0, l13, 4u32)?;
                                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 24usize, l7, l5, s_i32_2, s_i32_3, host)?;
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, s_i32_1, host)?;
                        } else {
                            s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_37: {
                                if ops::i32_eq(l42, s_i32_1) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l45, host)?;
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                                    'blk_38: {
                                        if s_i32_0 != 0 {
                                            vm.deduct_1(host)?;
                                            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                                            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_2, ops::i64_extend_i32_u(l42), host)?;
                                            s_i32_3 = ops::i32_load(vm, 0, l43, 4u32)?;
                                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 24usize, l7, l5, s_i32_2, s_i32_3, host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, s_i32_1, host)?;
                                        } else {
                                            vm.deduct_1(host)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l45, l44, host)?;
                                            'blk_39: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l13, 8u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l42), host)?;
                                                    l46 = s_i32_0;
                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 27usize, l8, 5i32, l40, l46, l45, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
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
            vm.deduct_1(host)?;
            l47 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
            l49 = s_i32_0;
            l50 = 0i32;
            'blk_40: {
                'blk_41: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l50, l49) != 0 {
                        break 'blk_40;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l48, ops::i32_mul(l50, 4i32)), 0u32)?;
                    l51 = s_i32_0;
                    'blk_42: {
                        vm.enter_call()?;
                        let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l51, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l50 = ops::i32_add(l50, 1i32);
                    continue 'blk_41;
                    break 'blk_41;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2212i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 17i32, host)?;
    'blk_43: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l52 = s_i32_0;
            l53 = l52;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l54 = s_i32_0;
            l55 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
            l56 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
            l57 = s_i32_0;
            l58 = 0i32;
            'blk_44: {
                'blk_45: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l58, l57) != 0 {
                        break 'blk_44;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l56, ops::i32_mul(l58, 4i32)), 0u32)?;
                    l59 = s_i32_0;
                    'blk_46: {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
                        l60 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l60, 12i32, host)?;
                        'blk_47: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l60, 13i32, host)?;
                            }
                        }
                        'blk_48: {
                            if s_i32_0 != 0 {
                                s_i32_3 = ops::i32_load(vm, 0, l59, 24u32)?;
                                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_3, 0i64, host)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
                                l61 = s_i32_0;
                                s_i32_1 = ops::i32_load(vm, 0, l59, 12u32)?;
                                l62 = s_i32_1;
                                l63 = l61;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
                                l64 = s_i32_1;
                                ops::i32_store(vm, 0, l64, 0u32, l62)?;
                                ops::i32_store(vm, 0, l64, 4u32, l63)?;
                                l65 = l64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
                                l66 = s_i32_1;
                                ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                                ops::i32_store(vm, 0, l66, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l66, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l66, 16u32, l65)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l53, l66, host)?;
                                l53 = s_i32_0;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l60, 15i32, host)?;
                                'blk_49: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l59, 40u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                                        l67 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l67, 16u32)?;
                                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                        l68 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l67, 16u32)?;
                                        l69 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l69, 0u32)?;
                                        l70 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
                                        l71 = s_i32_0;
                                        l72 = 0i32;
                                        'blk_50: {
                                            'blk_51: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l72, l71) != 0 {
                                                    break 'blk_50;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l70, ops::i32_mul(l72, 4i32)), 0u32)?;
                                                l73 = s_i32_0;
                                                'blk_52: {
                                                    s_i32_4 = ops::i32_load(vm, 0, l73, 0u32)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_4, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l68, s_i32_1, host)?;
                                                }
                                                l72 = ops::i32_add(l72, 1i32);
                                                continue 'blk_51;
                                                break 'blk_51;
                                            }
                                        }
                                        s_i32_1 = ops::i32_load(vm, 0, l67, 12u32)?;
                                        l74 = s_i32_1;
                                        s_i32_4 = ops::i32_load(vm, 0, l67, 8u32)?;
                                        s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_4, host)?;
                                        l75 = s_i32_1;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l68, host)?;
                                        l76 = s_i32_1;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 12i32, host)?;
                                        l77 = s_i32_1;
                                        ops::i32_store(vm, 0, l77, 0u32, l74)?;
                                        ops::i32_store(vm, 0, l77, 4u32, l75)?;
                                        ops::i32_store(vm, 0, l77, 8u32, l76)?;
                                        l78 = l77;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
                                        l79 = s_i32_1;
                                        ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                        ops::i32_store(vm, 0, l79, 4u32, 1i32)?;
                                        ops::i32_store(vm, 0, l79, 8u32, 1i32)?;
                                        ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                        ops::i32_store(vm, 0, l79, 16u32, l78)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l54, l79, host)?;
                                        l54 = s_i32_0;
                                    } else {
                                    }
                                }
                            }
                        }
                    }
                    l58 = ops::i32_add(l58, 1i32);
                    continue 'blk_45;
                    break 'blk_45;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
            l80 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l80, 0u32)?;
            l81 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
            l82 = s_i32_0;
            l83 = 0i32;
            'blk_53: {
                'blk_54: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l83, l82) != 0 {
                        break 'blk_53;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l81, ops::i32_mul(l83, 4i32)), 0u32)?;
                    l84 = s_i32_0;
                    'blk_55: {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
                        l85 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l85, 15i32, host)?;
                        'blk_56: {
                            if s_i32_0 != 0 {
                                s_i32_0 = l53;
                            } else {
                                s_i32_0 = l52;
                            }
                        }
                        l86 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
                        l87 = s_i32_0;
                        l88 = l86;
                        l89 = l54;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 12i32, host)?;
                        l90 = s_i32_0;
                        ops::i32_store(vm, 0, l90, 0u32, l87)?;
                        ops::i32_store(vm, 0, l90, 4u32, l88)?;
                        ops::i32_store(vm, 0, l90, 8u32, l89)?;
                        l91 = l90;
                        vm.enter_call()?;
                        let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l91, l4, l5, l6, l7, l8, l9, l84, host);
                        vm.exit_call();
                        __call_res?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l85, 12i32, host)?;
                        'blk_57: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l85, 13i32, host)?;
                            }
                        }
                        'blk_58: {
                            if s_i32_0 != 0 {
                                s_i32_3 = ops::i32_load(vm, 0, l84, 24u32)?;
                                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_3, 0i64, host)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
                                l92 = s_i32_0;
                                s_i32_1 = ops::i32_load(vm, 0, l84, 12u32)?;
                                l93 = s_i32_1;
                                l94 = l92;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
                                l95 = s_i32_1;
                                ops::i32_store(vm, 0, l95, 0u32, l93)?;
                                ops::i32_store(vm, 0, l95, 4u32, l94)?;
                                l96 = l95;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
                                l97 = s_i32_1;
                                ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                ops::i32_store(vm, 0, l97, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l97, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l97, 16u32, l96)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l52, l97, host)?;
                                l52 = s_i32_0;
                            } else {
                            }
                        }
                    }
                    l83 = ops::i32_add(l83, 1i32);
                    continue 'blk_54;
                    break 'blk_54;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 18i32, host)?;
    'blk_59: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            vm.deduct_1(host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 2i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 19i32, host)?;
    'blk_60: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2449i32, host)?;
            vm.deduct_1(host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 20i32, host)?;
    'blk_61: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l98 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l99 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2450i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l98, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l99, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l100 = l99;
            l101 = l98;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
            l102 = s_i32_1;
            ops::i32_store(vm, 0, l102, 0u32, l100)?;
            ops::i32_store(vm, 0, l102, 4u32, l101)?;
            l103 = l102;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
            l104 = s_i32_1;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l104, 16u32, l103)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, s_i32_0, l104, host)?;
            l105 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            l106 = s_i32_0;
            l107 = l105;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l108 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 12i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, l106)?;
            ops::i32_store(vm, 0, l109, 4u32, l107)?;
            ops::i32_store(vm, 0, l109, 8u32, l108)?;
            l110 = l109;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l110, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 21i32, host)?;
    'blk_62: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2451i32, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 22i32, host)?;
    'blk_63: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2452i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 23i32, host)?;
    'blk_64: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2453i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            'blk_65: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 24i32, host)?;
    'blk_66: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2455i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 25i32, host)?;
    'blk_67: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 29usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 26i32, host)?;
    'blk_68: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 30usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, s_i32_12, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 27i32, host)?;
    'blk_69: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            s_i32_13 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 2i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 31usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, s_i32_12, s_i32_13, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 28i32, host)?;
    'blk_70: {
        if s_i32_0 != 0 {
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            s_i32_14 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_11 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 32usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, s_i32_11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 29i32, host)?;
    'blk_71: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 33usize, l1, l2, 1i32, l13, host)?;
            l111 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 22i32, host)?;
            'blk_72: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
            l112 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l112), host)?;
            l113 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l113, 16u32)?;
            l114 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 32u32)?;
            l115 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l114, 4u32)?;
            l116 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = ops::i32_load(vm, 0, l115, 4u32)?;
            'blk_73: {
                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), l116) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l117 = 0i64;
            'blk_74: {
                'blk_75: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l117, l116)) != 0 {
                        break 'blk_74;
                    }
                    l118 = 0i64;
                    'blk_76: {
                        'blk_77: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l118, l117)) != 0 {
                                break 'blk_76;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l115, l118, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l115, l117, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, s_i32_0, s_i32_1, host)?;
                            'blk_78: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l118, 1i64, host)?;
                            l118 = s_i64_0;
                            continue 'blk_77;
                            break 'blk_77;
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l117, 1i64, host)?;
                    l117 = s_i64_0;
                    continue 'blk_75;
                    break 'blk_75;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 35usize, l116, host)?;
            l119 = s_i32_0;
            l120 = 1i32;
            l121 = 0i64;
            'blk_79: {
                'blk_80: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l121, l116)) != 0 {
                        break 'blk_79;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l114, l121, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l122 = s_i32_0;
                    l123 = 0i32;
                    l124 = 0i64;
                    l125 = 0i64;
                    'blk_81: {
                        'blk_82: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l125, l116)) != 0 {
                                break 'blk_81;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l115, l125, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, s_i32_0, l122, host)?;
                            'blk_83: {
                                if s_i32_0 != 0 {
                                    l123 = 1i32;
                                    l124 = l125;
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l125, 1i64, host)?;
                            l125 = s_i64_0;
                            continue 'blk_82;
                            break 'blk_82;
                        }
                    }
                    'blk_84: {
                        if ops::i32_eqz(l123) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    'blk_85: {
                        if ops::i64_ne(l124, l121) != 0 {
                            l120 = 0i32;
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 36usize, l119, l124, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l121, 1i64, host)?;
                    l121 = s_i64_0;
                    continue 'blk_80;
                    break 'blk_80;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l119, host)?;
            l126 = s_i32_0;
            'blk_86: {
                if l120 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 37usize, l10, host)?;
                }
            }
            'blk_87: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 1i32, l112, host)?;
                    l127 = 0i64;
                    'blk_88: {
                        'blk_89: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l127, l116)) != 0 {
                                break 'blk_88;
                            }
                            s_i64_11 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l126, l127, host)?;
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l115, s_i64_11, host)?;
                            s_i32_10 = ops::i32_load(vm, 0, s_i32_10, 4u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l127, 1i64, host)?;
                            l127 = s_i64_0;
                            continue 'blk_89;
                            break 'blk_89;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
                    return Ok(());
                } else {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, l116, host)?;
                    l128 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                    l129 = 0i64;
                    'blk_90: {
                        'blk_91: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l129, l116)) != 0 {
                                break 'blk_90;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l115, l129, host)?;
                            l130 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l130, 0u32)?;
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 40usize, l113, s_i32_1, host)?;
                            l131 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l114, l131, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            l132 = s_i32_0;
                            s_i32_3 = ops::i32_load(vm, 0, l130, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, s_i32_3, host)?;
                            l133 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l133, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                            'blk_92: {
                                if s_i32_0 != 0 {
                                    s_i32_10 = ops::i32_load(vm, 0, l130, 4u32)?;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                                    vm.exit_call();
                                    __call_res?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                                    return Ok(());
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l9, host)?;
                            l134 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l128, l134, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l132, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l134, host)?;
                            s_i32_10 = ops::i32_load(vm, 0, l130, 4u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l129, 1i64, host)?;
                            l129 = s_i64_0;
                            continue 'blk_91;
                            break 'blk_91;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l128, host)?;
                    l135 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 1i32, l112, host)?;
                    l136 = 0i64;
                    'blk_93: {
                        'blk_94: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l136, l116)) != 0 {
                                break 'blk_93;
                            }
                            s_i64_2 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l126, l136, host)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l135, s_i64_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l136, 1i64, host)?;
                            l136 = s_i64_0;
                            continue 'blk_94;
                            break 'blk_94;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                    return Ok(());
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 30i32, host)?;
    'blk_95: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l137 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l137, host)?;
            l138 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_96: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l137, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 22i32, host)?;
            'blk_97: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l138, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l139 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 40usize, l139, s_i32_1, host)?;
            l140 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l137, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l140, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 31i32, host)?;
    'blk_98: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l141 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l141, host)?;
            l142 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l142, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            vm.deduct_1(host)?;
            'blk_99: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l141, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l142, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 22i32, host)?;
            'blk_100: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l142, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l143 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 40usize, l143, s_i32_1, host)?;
            l144 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2548i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l141, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l144, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 32i32, host)?;
    'blk_101: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 33usize, l1, l2, 1i32, l13, host)?;
            l145 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l145, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 24i32, host)?;
            vm.deduct_1(host)?;
            'blk_102: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l145, 4u32)?;
            l146 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l146), host)?;
            l147 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 43usize, l147, s_i32_1, host)?;
            l148 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l147, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, l148, host)?;
            l149 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l149, 4u32)?;
            'blk_103: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    'blk_104: {
                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, s_i32_3, host)?;
                    l150 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l150, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                    'blk_105: {
                        if s_i32_0 != 0 {
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                            return Ok(());
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l149, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 44usize, l150, s_i32_1, host)?;
                    'blk_106: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    'blk_107: {
                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 3i32, l146, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 207i32, l148, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l147, 20u32)?;
            l151 = s_i32_0;
            l152 = 0i64;
            'blk_108: {
                'blk_109: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l151, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l152, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_108;
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l149, 4u32)?;
                    'blk_110: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 45usize, l152, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l149, 12u32)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_111: {
                        if s_i32_0 != 0 {
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l151, l152, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l152, 1i64, host)?;
                    l152 = s_i64_0;
                    continue 'blk_109;
                    break 'blk_109;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 33i32, host)?;
    'blk_112: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l153 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l153, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 34i32, host)?;
    'blk_113: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l154 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l154, host)?;
            l155 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l155, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_114: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l154, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l154, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 35i32, host)?;
    'blk_115: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l156 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l157 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l157, host)?;
            l158 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l158, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_116: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l157, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l156, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_117: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l157, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 24i32, host)?;
                    'blk_118: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l157, host);
                            vm.exit_call();
                            __call_res?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                        }
                    }
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l157, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 36i32, host)?;
    'blk_119: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l159 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l160 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l160, host)?;
            l161 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l161, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_120: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l160, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l159, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_121: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l160, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l159, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l160, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 37i32, host)?;
    'blk_122: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l162 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l162, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 23i32, host)?;
            'blk_123: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l162, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l163 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l163, 5u32)?;
            'blk_124: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_125: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l164 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l164, host)?;
            l165 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l165, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_126: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l164, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l162, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 2i32, s_i32_7, host)?;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l164, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 38i32, host)?;
    'blk_127: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l166 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l166, host)?;
            l167 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l167, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_128: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l166, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l167, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 23i32, host)?;
            'blk_129: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l167, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l168 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l168, 5u32)?;
            'blk_130: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l168, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_131: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l166, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 39i32, host)?;
    'blk_132: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l169 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l169, host)?;
            l170 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l170, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_133: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l169, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l170, 0u32)?;
            l171 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 47usize, l1, l170, host)?;
            l172 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 36u32)?;
            l173 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 35usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l174 = s_i32_0;
            l175 = 0i64;
            'blk_134: {
                'blk_135: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l173, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l175, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_134;
                    }
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l173, l175, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 48usize, l172, s_i32_1, host)?;
                    l176 = s_i64_0;
                    l177 = 0i64;
                    'blk_136: {
                        'blk_137: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l177, l175)) != 0 {
                                break 'blk_136;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 49usize, l174, l177, host)?;
                            'blk_138: {
                                if ops::i64_eq(s_i64_0, l176) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l177, 1i64, host)?;
                            l177 = s_i64_0;
                            continue 'blk_137;
                            break 'blk_137;
                        }
                    }
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 36usize, l174, l176, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l175, 1i64, host)?;
                    l175 = s_i64_0;
                    continue 'blk_135;
                    break 'blk_135;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l174, host)?;
            l178 = s_i32_0;
            'blk_139: {
                if ops::i32_eq(l12, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l172, 4u32)?;
                    'blk_140: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l172, 4u32)?;
                    'blk_141: {
                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l9, host)?;
            l179 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l170, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l179, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l169, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
            'blk_142: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    'blk_143: {
                        if ops::i32_eq(l12, 1i32) != 0 {
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2454i32, host)?;
                        }
                    }
                } else {
                    'blk_144: {
                        if ops::i32_eq(l12, 1i32) != 0 {
                            l180 = 0i64;
                            'blk_145: {
                                'blk_146: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l173, 4u32)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l180, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                        break 'blk_145;
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l178, l180, host)?;
                                    l181 = s_i64_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                                    dispatch.call_p_i32_i32_i32_i64_ret_void(vm, c_map, 50usize, l0, l171, l179, l181, host)?;
                                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l172, l181, host)?;
                                    s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l173, l180, host)?;
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 51usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l179, s_i32_11, s_i32_12, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l180, 1i64, host)?;
                                    l180 = s_i64_0;
                                    continue 'blk_146;
                                    break 'blk_146;
                                }
                            }
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 52usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
                            l182 = s_i64_0;
                            l183 = 0i64;
                            'blk_147: {
                                'blk_148: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l183, l182)) != 0 {
                                        break 'blk_147;
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l178, l183, host)?;
                                    l184 = s_i64_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                                    dispatch.call_p_i32_i32_i32_i64_ret_void(vm, c_map, 50usize, l0, l171, l179, l184, host)?;
                                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l172, l184, host)?;
                                    s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l173, l183, host)?;
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 51usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l179, s_i32_11, s_i32_12, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l183, 1i64, host)?;
                                    l183 = s_i64_0;
                                    continue 'blk_148;
                                    break 'blk_148;
                                }
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l178, l182, host)?;
                            l185 = s_i64_0;
                            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l172, l185, host)?;
                            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l173, l182, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 51usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l179, s_i32_11, s_i32_12, host)?;
                        }
                    }
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 40i32, host)?;
    'blk_149: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l186 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l186, host)?;
            l187 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l187, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_150: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l186, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            l188 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l9, host)?;
            l189 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l187, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 19i32, host)?;
            'blk_151: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l187, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l189, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l186, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2532i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2453i32, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l188, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 19i32, host)?;
                    'blk_152: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            s_i32_8 = ops::i32_load(vm, 0, l188, 8u32)?;
                            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_8, 0i64, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l188, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 20i32, host)?;
                            'blk_153: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l188, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                                    l190 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l190, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                                    'blk_154: {
                                        if s_i32_0 != 0 {
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 7i64, host)?;
                                        } else {
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l190, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 7i64, host)?;
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                                } else {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2455i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 1i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l187, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 20i32, host)?;
            'blk_155: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l188, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 20i32, host)?;
                    'blk_156: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l187, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                    l191 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l188, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                    l192 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l191, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                    'blk_157: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 1i64;
                        } else {
                            s_i64_0 = 2i64;
                        }
                    }
                    l193 = s_i64_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l187, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l189, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l186, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2532i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2453i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l192, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                    'blk_158: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l193, host)?;
                        } else {
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l192, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l193, host)?;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2455i32, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l191, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 0i32, host)?;
                    'blk_159: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 1i64, host)?;
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                    return Ok(());
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_15ca97116a9a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
    let mut l11: i32 = p11;
    let mut l12: i32 = p12;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_3 = ops::i32_load(vm, 0, l11, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, 1i32, s_i32_3, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 17i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2203i32, host)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l5, l6, l7, l8, l9, l13, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l12, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l11, 16u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l14, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1), host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
    l15 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l15, l3, host)?;
    l16 = l14;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l19, l18) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
            l20 = s_i32_0;
            'blk_4: {
                s_i32_3 = ops::i32_load(vm, 0, l20, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, 1i32, s_i32_3, host)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 17i32, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2205i32, host)?;
                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l5, l6, l7, l8, l9, l21, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                l22 = s_i32_1;
                l23 = l21;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 8i32, host)?;
                l24 = s_i32_1;
                ops::i32_store(vm, 0, l24, 0u32, l22)?;
                ops::i32_store(vm, 0, l24, 4u32, l23)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l15, l24, host)?;
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 20u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 0i32, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l26)?;
            ops::i32_store(vm, 0, l31, 4u32, l28)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2206i32, host)?;
            l33 = l25;
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
            l35 = s_i32_0;
            l36 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l36, l35) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l34, ops::i32_mul(l36, 4i32)), 0u32)?;
                    l37 = s_i32_0;
                    'blk_9: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2208i32, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                        l38 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                        l39 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                        l40 = s_i32_0;
                        l41 = 0i32;
                        'blk_10: {
                            'blk_11: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l41, l40) != 0 {
                                    break 'blk_10;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l39, ops::i32_mul(l41, 4i32)), 0u32)?;
                                l42 = s_i32_0;
                                'blk_12: {
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l0, l1, l2, l32, l5, l6, l7, l8, l9, l10, l42, host)?;
                                }
                                l41 = ops::i32_add(l41, 1i32);
                                continue 'blk_11;
                                break 'blk_11;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2209i32, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 0i32, host)?;
                        'blk_13: {
                            if s_i32_0 != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 316i32, host)?;
                            } else {
                                s_i32_10 = ops::i32_load(vm, 0, l37, 8u32)?;
                                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l0, l1, l2, l32, l5, l6, l7, l8, l9, l10, s_i32_10, host)?;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2210i32, host)?;
                    }
                    l36 = ops::i32_add(l36, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2207i32, host)?;
        } else {
        }
    }
    l43 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l15, host)?;
    l44 = s_i32_0;
    l45 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
    l46 = s_i32_0;
    ops::i32_store(vm, 0, l46, 0u32, l43)?;
    ops::i32_store(vm, 0, l46, 4u32, l44)?;
    ops::i32_store(vm, 0, l46, 8u32, l45)?;
    l47 = l46;
    s_i32_10 = ops::i32_load(vm, 0, l11, 24u32)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l0, l1, l2, l47, l5, l6, l7, l8, l9, l10, s_i32_10, host)?;
    let __t0 = l0;
    let __t1 = 2204i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_15ca97116a9a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_15ca97116a9a_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6288797c786e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i32_12: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 32u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 36u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 256i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 1i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l14 = s_i32_0;
    l15 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l15, l14) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l13, ops::i32_mul(l15, 4i32)), 0u32)?;
            l16 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                'blk_4: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2217i32, host)?;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l16, 8u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l16, 12u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l16, 16u32)?;
                        l17 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                        l18 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                        l19 = s_i32_0;
                        l20 = 0i32;
                        'blk_5: {
                            'blk_6: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l20, l19) != 0 {
                                    break 'blk_5;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
                                l21 = s_i32_0;
                                'blk_7: {
                                    s_i32_8 = ops::i32_load(vm, 0, l21, 4u32)?;
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, s_i32_8, host)?;
                                }
                                l20 = ops::i32_add(l20, 1i32);
                                continue 'blk_6;
                                break 'blk_6;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2218i32, host)?;
                    } else {
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l24 = s_i32_0;
    l25 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l25, l24) != 0 {
                break 'blk_8;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
            l26 = s_i32_0;
            'blk_10: {
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                'blk_11: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2217i32, host)?;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l26, 8u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l26, 12u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                        s_i32_8 = ops::i32_load(vm, 0, l26, 16u32)?;
                        dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, s_i32_8, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2218i32, host)?;
                    } else {
                    }
                }
            }
            l25 = ops::i32_add(l25, 1i32);
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l29 = s_i32_0;
    l30 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l30, l29) != 0 {
                break 'blk_12;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
            l31 = s_i32_0;
            'blk_14: {
                s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                'blk_15: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2217i32, host)?;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l31, 8u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l31, 12u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l7, 207i32, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l31, 20u32)?;
                        l32 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                        l33 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                        l34 = s_i32_0;
                        l35 = 0i32;
                        'blk_16: {
                            'blk_17: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l35, l34) != 0 {
                                    break 'blk_16;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l33, ops::i32_mul(l35, 4i32)), 0u32)?;
                                l36 = s_i32_0;
                                'blk_18: {
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, l36, host)?;
                                }
                                l35 = ops::i32_add(l35, 1i32);
                                continue 'blk_17;
                                break 'blk_17;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2218i32, host)?;
                    } else {
                    }
                }
            }
            l30 = ops::i32_add(l30, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 0i32, host)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    l39 = l38;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, l37)?;
    ops::i32_store(vm, 0, l42, 4u32, l39)?;
    ops::i32_store(vm, 0, l42, 8u32, l41)?;
    l43 = l42;
    s_i32_0 = ops::i32_load(vm, 0, l3, 56u32)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
    l46 = s_i32_0;
    l47 = 0i32;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l47, l46) != 0 {
                break 'blk_19;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
            l48 = s_i32_0;
            'blk_21: {
                s_i32_1 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
                s_i32_0 = l7;
                'blk_22: {
                    if s_i32_1 != 0 {
                        s_i32_1 = 2200i32;
                    } else {
                        s_i32_1 = 2199i32;
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                s_i32_11 = ops::i32_load(vm, 0, l48, 8u32)?;
                s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l1, l2, 1i32, s_i32_11, host)?;
                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, s_i32_8, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l48, 12u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                s_i32_10 = ops::i32_load(vm, 0, l48, 16u32)?;
                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, l1, l2, l43, l5, l6, l8, l9, l10, l11, s_i32_10, host)?;
            }
            l47 = ops::i32_add(l47, 1i32);
            continue 'blk_20;
            break 'blk_20;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 60u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l49 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 32u32)?;
    l50 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
    l52 = s_i32_0;
    l53 = 0i32;
    'blk_23: {
        'blk_24: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l53, l52) != 0 {
                break 'blk_23;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l51, ops::i32_mul(l53, 4i32)), 0u32)?;
            l54 = s_i32_0;
            'blk_25: {
                s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                'blk_26: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l54, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l49, s_i32_1, host)?;
                    } else {
                    }
                }
            }
            l53 = ops::i32_add(l53, 1i32);
            continue 'blk_24;
            break 'blk_24;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l49, host)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 60u32)?;
    l56 = s_i32_0;
    l57 = 0i64;
    'blk_27: {
        'blk_28: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l56, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l57, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_27;
            }
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l58 = s_i32_3;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l59 = s_i32_4;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l56, l57, host)?;
            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l55, l57, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 16usize, l7, l1, l2, l58, l59, l5, l6, l8, l9, l10, l11, s_i32_11, s_i32_12, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l57, 1i64, host)?;
            l57 = s_i64_0;
            continue 'blk_28;
            break 'blk_28;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2192i32, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 24u32)?;
    'blk_29: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2194i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l3, 28u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, s_i32_1, host)?;
        } else {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 316i32, host)?;
        }
    }
    l60 = 0i64;
    'blk_30: {
        'blk_31: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l60, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_30;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l6, l60, host)?;
            l61 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
            l62 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2195i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l61, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, s_i32_1, host)?;
            l63 = 1i32;
            'blk_32: {
                'blk_33: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                    'blk_34: {
                        if ops::i64_lt_u(l60, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = l63;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_32;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l6, l60, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, l62, host)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2197i32, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l64, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, l64, 12u32)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            'blk_36: {
                                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 316i32, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l64, 12u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l60, 1i64, host)?;
                            l60 = s_i64_0;
                        } else {
                            l63 = 0i32;
                        }
                    }
                    continue 'blk_33;
                    break 'blk_33;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2196i32, host)?;
            continue 'blk_31;
            break 'blk_31;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l10, host)?;
    l65 = s_i32_0;
    l66 = l65;
    s_i32_0 = ops::i32_load(vm, 0, l66, 0u32)?;
    l67 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
    l68 = s_i32_0;
    l69 = 0i32;
    'blk_37: {
        'blk_38: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l69, l68) != 0 {
                break 'blk_37;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l67, ops::i32_mul(l69, 4i32)), 0u32)?;
            l70 = s_i32_0;
            'blk_39: {
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2195i32, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l70, 12u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, s_i32_1, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2197i32, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l70, 16u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l70, 8u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2196i32, host)?;
            }
            l69 = ops::i32_add(l69, 1i32);
            continue 'blk_38;
            break 'blk_38;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l7, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l0, s_i32_1, host)?;
    let __t0 = l0;
    let __t1 = 2193i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_6288797c786e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_6288797c786e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5c847cc229be(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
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
    let mut s_i32_11: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    l4 = 1i64;
    l5 = 0i64;
    l6 = 0i32;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l7 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l4, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 2i64, host)?;
                    l3 = s_i64_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l8, 270i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
                            l9 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
                            l3 = s_i64_0;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l8, 260i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l3, host)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                                    'blk_7: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, l10, 16u32)?;
                                    l3 = s_i64_0;
                                } else {
                                    'blk_8: {
                                        if ops::i32_eq(l8, 203i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l3, host)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                                            'blk_9: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
                                            l3 = s_i64_0;
                                        } else {
                                            'blk_10: {
                                                if ops::i32_eq(l8, 6i32) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l3, host)?;
                                                    l12 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                                                    'blk_11: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            return Err(WasmTrap::Unreachable);
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, l12, 16u32)?;
                                                    l3 = s_i64_0;
                                                } else {
                                                    'blk_12: {
                                                        if ops::i32_eq(l8, 2206i32) != 0 {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 1i64, host)?;
                                                            l5 = s_i64_0;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                            l3 = s_i64_0;
                                                        } else {
                                                            'blk_13: {
                                                                if ops::i32_eq(l8, 2207i32) != 0 {
                                                                    'blk_14: {
                                                                        if ops::i64_eq(l5, 0i64) != 0 {
                                                                            return Err(WasmTrap::Unreachable);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l5, 1i64, host)?;
                                                                    l5 = s_i64_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                    l3 = s_i64_0;
                                                                } else {
                                                                    'blk_15: {
                                                                        if ops::i32_eq(l8, 2203i32) != 0 {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                                                                            l4 = s_i64_0;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                            l3 = s_i64_0;
                                                                        } else {
                                                                            'blk_16: {
                                                                                if ops::i32_eq(l8, 2204i32) != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l4, 1i64, host)?;
                                                                                    l4 = s_i64_0;
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                    l3 = s_i64_0;
                                                                                } else {
                                                                                    'blk_17: {
                                                                                        if ops::i64_eq(l5, 0i64) != 0 {
                                                                                            'blk_18: {
                                                                                                if ops::i32_eq(l8, 2454i32) != 0 {
                                                                                                    l6 = 1i32;
                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                                    l3 = s_i64_0;
                                                                                                } else {
                                                                                                    'blk_19: {
                                                                                                        if ops::i32_eq(l8, 2211i32) != 0 {
                                                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
                                                                                                            l13 = s_i64_0;
                                                                                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                                                                                            'blk_20: {
                                                                                                                if ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                                                                                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                                                                                                } else {
                                                                                                                    s_i32_0 = 0i32;
                                                                                                                }
                                                                                                            }
                                                                                                            'blk_21: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l13, 1i64, host)?;
                                                                                                                    l3 = s_i64_0;
                                                                                                                } else {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l13, host)?;
                                                                                                                    l14 = s_i32_0;
                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                                                                                                                    l15 = s_i32_0;
                                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                                                                                                                    'blk_22: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                                                                                            'blk_23: {
                                                                                                                                if ops::i32_eq(s_i32_0, 2242i32) != 0 {
                                                                                                                                    s_i32_0 = 1i32;
                                                                                                                                } else {
                                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                                                                                                    s_i32_0 = ops::i32_eq(s_i32_0, 599i32);
                                                                                                                                }
                                                                                                                            }
                                                                                                                        } else {
                                                                                                                            s_i32_0 = 0i32;
                                                                                                                        }
                                                                                                                    }
                                                                                                                    'blk_24: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = l2;
                                                                                                                        } else {
                                                                                                                            s_i32_0 = l15;
                                                                                                                        }
                                                                                                                    }
                                                                                                                    l16 = s_i32_0;
                                                                                                                    s_i32_3 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
                                                                                                                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l17 = s_i32_4;
                                                                                                                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                                                                                                                    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l18 = s_i32_5;
                                                                                                                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                                                                                                                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l19 = s_i32_7;
                                                                                                                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                                                                                                                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l20 = s_i32_8;
                                                                                                                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                                                                                                                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l21 = s_i32_9;
                                                                                                                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                                                                                                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l22 = s_i32_10;
                                                                                                                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                                                                                                                    s_i32_11 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l23 = s_i32_11;
                                                                                                                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, 16i32, 0i32, s_i32_3, l17, l18, l16, l19, l20, l21, l22, l23, host)?;
                                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l7, s_i32_1, host)?;
                                                                                                                    s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
                                                                                                                    l3 = s_i64_0;
                                                                                                                }
                                                                                                            }
                                                                                                        } else {
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                                            l3 = s_i64_0;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        } else {
                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                            l3 = s_i64_0;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_25: {
        if l6 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l24 = s_i32_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l25 = s_i32_3;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l26 = s_i32_4;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 16usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l27 = s_i32_6;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l7, host)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l28 = s_i32_8;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l29 = s_i32_9;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l30 = s_i32_10;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, 0i32, l24, s_i32_2, l25, l26, s_i32_5, l27, s_i32_7, l28, l29, l30, host)?;
    l31 = s_i32_0;
    l32 = l31;
    l33 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l32)?;
    ops::i64_store(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_959dfa7310a0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 15i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l4 = s_i32_0;
    l5 = l4;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_2: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l6 = s_i32_0;
            l7 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l9 = s_i32_0;
            l10 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
                    l11 = s_i32_0;
                    'blk_5: {
                        vm.enter_call()?;
                        let __call_res = Self::f_959dfa7310a0(vm, dispatch, g_map, c_map, l11, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l6, s_i32_1, host)?;
                    }
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
            l5 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l12 = s_i32_0;
    l13 = l12;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l14 = s_i32_0;
            l15 = l12;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l17 = s_i32_0;
            l18 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l18, l17) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
                    l19 = s_i32_0;
                    'blk_9: {
                        s_i32_1 = ops::i32_load(vm, 0, l19, 0u32)?;
                        l20 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_959dfa7310a0(vm, dispatch, g_map, c_map, s_i32_1, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        l21 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                        l22 = s_i32_1;
                        ops::i32_store(vm, 0, l22, 0u32, l20)?;
                        ops::i32_store(vm, 0, l22, 4u32, l21)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l14, l22, host)?;
                    }
                    l18 = ops::i32_add(l18, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
            l13 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    l23 = s_i32_0;
    l24 = l23;
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_10: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l25 = s_i32_0;
            l26 = l23;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
            l28 = s_i32_0;
            l29 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l29, l28) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
                    l30 = s_i32_0;
                    'blk_13: {
                        s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
                        l31 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
                        l32 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 8u32)?;
                        l33 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                        l34 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 16u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_959dfa7310a0(vm, dispatch, g_map, c_map, s_i32_1, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        l35 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                        l36 = s_i32_1;
                        ops::i32_store(vm, 0, l36, 0u32, l31)?;
                        ops::i32_store8(vm, 0, l36, 4u32, l32)?;
                        ops::i32_store(vm, 0, l36, 8u32, l33)?;
                        ops::i32_store(vm, 0, l36, 12u32, l34)?;
                        ops::i32_store(vm, 0, l36, 16u32, l35)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l25, l36, host)?;
                    }
                    l29 = ops::i32_add(l29, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l25, host)?;
            l24 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 16i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    'blk_16: {
                        if ops::i32_eq(s_i32_0, 2242i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 599i32);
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
    'blk_17: {
        if s_i32_0 != 0 {
            l37 = l1;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l0, 8u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l0, 12u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l0, 16u32)?;
    s_i32_6 = ops::i32_load(vm, 0, l0, 24u32)?;
    s_i32_10 = ops::i32_load(vm, 0, l0, 40u32)?;
    let __t0 = l2;
    let __t1 = s_i32_1;
    let __t2 = s_i32_2;
    let __t3 = s_i32_3;
    let __t4 = s_i32_4;
    let __t5 = l37;
    let __t6 = s_i32_6;
    let __t7 = l5;
    let __t8 = l13;
    let __t9 = l24;
    let __t10 = s_i32_10;
    return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(c_map, 7usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6, __t7, __t8, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_959dfa7310a0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_959dfa7310a0_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_dc95c29e6249(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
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
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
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
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 20i64) != 0 {
            l2 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            l4 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    l7 = ops::i64_sub(l1, 4i64);
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, 0i64, 16i64, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l8, 16u32, -8753712395831701260i64)?;
    ops::i32_store8(vm, 0, l8, 24u32, 244i32)?;
    ops::i32_store8(vm, 0, l8, 25u32, 144i32)?;
    ops::i32_store8(vm, 0, l8, 26u32, 132i32)?;
    ops::i32_store8(vm, 0, l8, 27u32, 136i32)?;
    ops::i32_store8(vm, 0, l8, 28u32, 244i32)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l9 = s_i32_2;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 144i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 132i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 135i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l7, l1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l10 = s_i32_1;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l10, 16u32, 244i32)?;
            ops::i32_store8(vm, 0, l10, 17u32, 144i32)?;
            ops::i32_store8(vm, 0, l10, 18u32, 132i32)?;
            ops::i32_store8(vm, 0, l10, 19u32, 133i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l10, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_sub(l7, 16i64), host)?;
    l16 = s_i32_0;
    l17 = 16i64;
    l18 = 0i32;
    l19 = 16i64;
    'blk_4: {
        if ops::i64_ge_u(l7, 5i64) != 0 {
            s_i64_0 = ops::i64_sub(l7, 5i64);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l20 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, l20)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l19, host)?;
            l21 = ops::i32_and(s_i32_0, 255i32);
            'blk_7: {
                if ops::i32_eq(l21, 244i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l19, 2i64), host)?;
                    l22 = ops::i32_and(s_i32_0, 255i32);
                    'blk_8: {
                        if ops::i32_le_u(ops::i32_sub(l22, 131i32), 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l19, 1i64), host)?;
                            'blk_9: {
                                if ops::i32_eq(ops::i32_and(s_i32_0, 255i32), 144i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l19, 3i64), host)?;
                                    l23 = ops::i32_and(s_i32_0, 255i32);
                                    'blk_10: {
                                        if ops::i32_eq(l22, 131i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l23, 191i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l18 = 1i32;
                                            'blk_12: {
                                                if ops::i64_gt_u(l19, l17) != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l17, l19, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            l19 = ops::i64_add(l19, 4i64);
                                            l17 = l19;
                                            s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l19, l7, host)?;
                                            l24 = s_i64_0;
                                            'blk_13: {
                                                if ops::i64_eq(l24, 0i64) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i64_gt_u(ops::i64_add(l19, l24), l7);
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l25 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l26 = s_i32_0;
                                                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                                                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                                                    l27 = l26;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l28 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l28, 0u32, l25)?;
                                                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                                                    l29 = l28;
                                                    return Ok(l29);
                                                } else {
                                                }
                                            }
                                            l19 = ops::i64_add(l19, l24);
                                            continue 'blk_6;
                                        } else {
                                        }
                                    }
                                    'blk_15: {
                                        if ops::i32_eq(l22, 132i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l23, 133i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            l30 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l31 = s_i32_0;
                                            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                                            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                                            l32 = l31;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l33 = s_i32_0;
                                            ops::i32_store8(vm, 0, l33, 0u32, l30)?;
                                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                                            l34 = l33;
                                            return Ok(l34);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l19 = ops::i64_add(l19, 4i64);
                } else {
                    'blk_17: {
                        if ops::i32_eq(l21, 248i32) != 0 {
                            l19 = ops::i64_add(l19, 5i64);
                        } else {
                            'blk_18: {
                                if ops::i32_lt_u(l21, 128i32) != 0 {
                                    l19 = ops::i64_add(l19, 1i64);
                                } else {
                                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l19, l7, host)?;
                                    l35 = s_i64_0;
                                    'blk_19: {
                                        if ops::i64_eq(l35, 0i64) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i64_gt_u(ops::i64_add(l19, l35), l7);
                                        }
                                    }
                                    'blk_20: {
                                        if s_i32_0 != 0 {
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
                                            ops::i32_store8(vm, 0, l39, 0u32, l36)?;
                                            ops::i32_store(vm, 0, l39, 4u32, l38)?;
                                            l40 = l39;
                                            return Ok(l40);
                                        } else {
                                        }
                                    }
                                    l19 = ops::i64_add(l19, l35);
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    'blk_21: {
        'blk_22: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, l7)) != 0 {
                break 'blk_21;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l19, host)?;
            l41 = ops::i32_and(s_i32_0, 255i32);
            'blk_23: {
                if ops::i32_eq(l41, 244i32) != 0 {
                    l42 = ops::i64_add(l19, 4i64);
                    'blk_24: {
                        if ops::i64_gt_u(l42, l7) != 0 {
                            l43 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                            l45 = l44;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store8(vm, 0, l46, 0u32, l43)?;
                            ops::i32_store(vm, 0, l46, 4u32, l45)?;
                            l47 = l46;
                            return Ok(l47);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l19, 2i64), host)?;
                    l48 = ops::i32_and(s_i32_0, 255i32);
                    'blk_25: {
                        if ops::i32_le_u(ops::i32_sub(l48, 131i32), 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l19, 1i64), host)?;
                            'blk_26: {
                                if ops::i32_eq(ops::i32_and(s_i32_0, 255i32), 144i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l19, 3i64), host)?;
                                    l49 = ops::i32_and(s_i32_0, 255i32);
                                    'blk_27: {
                                        if ops::i32_eq(l48, 131i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l49, 191i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            l18 = 1i32;
                                            'blk_29: {
                                                if ops::i64_gt_u(l19, l17) != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l17, l19, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            l19 = l42;
                                            l17 = l19;
                                            'blk_30: {
                                                if ops::i64_ge_u(l19, l7) != 0 {
                                                    l50 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l51 = s_i32_0;
                                                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                                                    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                                                    l52 = l51;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l53 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l53, 0u32, l50)?;
                                                    ops::i32_store(vm, 0, l53, 4u32, l52)?;
                                                    l54 = l53;
                                                    return Ok(l54);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l19, l7, host)?;
                                            l55 = s_i64_0;
                                            'blk_31: {
                                                if ops::i64_eq(l55, 0i64) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i64_gt_u(ops::i64_add(l19, l55), l7);
                                                }
                                            }
                                            'blk_32: {
                                                if s_i32_0 != 0 {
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
                                                    ops::i32_store8(vm, 0, l59, 0u32, l56)?;
                                                    ops::i32_store(vm, 0, l59, 4u32, l58)?;
                                                    l60 = l59;
                                                    return Ok(l60);
                                                } else {
                                                }
                                            }
                                            l19 = ops::i64_add(l19, l55);
                                            continue 'blk_22;
                                        } else {
                                        }
                                    }
                                    'blk_33: {
                                        if ops::i32_eq(l48, 132i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l49, 133i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            l61 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l62 = s_i32_0;
                                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                                            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                                            l63 = l62;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l64 = s_i32_0;
                                            ops::i32_store8(vm, 0, l64, 0u32, l61)?;
                                            ops::i32_store(vm, 0, l64, 4u32, l63)?;
                                            l65 = l64;
                                            return Ok(l65);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l19 = l42;
                } else {
                    'blk_35: {
                        if ops::i32_eq(l41, 248i32) != 0 {
                            l66 = ops::i64_add(l19, 5i64);
                            'blk_36: {
                                if ops::i64_gt_u(l66, l7) != 0 {
                                    l67 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l68 = s_i32_0;
                                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                                    l69 = l68;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i32_store8(vm, 0, l70, 0u32, l67)?;
                                    ops::i32_store(vm, 0, l70, 4u32, l69)?;
                                    l71 = l70;
                                    return Ok(l71);
                                } else {
                                }
                            }
                            l19 = l66;
                        } else {
                            'blk_37: {
                                if ops::i32_lt_u(l41, 128i32) != 0 {
                                    l19 = ops::i64_add(l19, 1i64);
                                } else {
                                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l19, l7, host)?;
                                    l72 = s_i64_0;
                                    'blk_38: {
                                        if ops::i64_eq(l72, 0i64) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i64_gt_u(ops::i64_add(l19, l72), l7);
                                        }
                                    }
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            l73 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l74 = s_i32_0;
                                            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                                            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                                            l75 = l74;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l76 = s_i32_0;
                                            ops::i32_store8(vm, 0, l76, 0u32, l73)?;
                                            ops::i32_store(vm, 0, l76, 4u32, l75)?;
                                            l77 = l76;
                                            return Ok(l77);
                                        } else {
                                        }
                                    }
                                    l19 = ops::i64_add(l19, l72);
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_22;
            break 'blk_22;
        }
    }
    'blk_40: {
        if ops::i32_eqz(l18) != 0 {
            l78 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, 16i64, l7, host)?;
            l79 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l80 = s_i32_0;
            ops::i32_store8(vm, 0, l80, 0u32, l78)?;
            ops::i32_store(vm, 0, l80, 4u32, l79)?;
            l81 = l80;
            return Ok(l81);
        } else {
        }
    }
    'blk_41: {
        if ops::i64_gt_u(l7, l17) != 0 {
            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l17, l7, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
        } else {
        }
    }
    l82 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l16, host)?;
    l83 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l84 = s_i32_0;
    ops::i32_store8(vm, 0, l84, 0u32, l82)?;
    ops::i32_store(vm, 0, l84, 4u32, l83)?;
    vm.deduct_1(host)?;
    l85 = l84;
    return Ok(l85);
    }

    #[inline(never)]
    pub fn f_d57309c91c42_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l3, host)?;
    l4 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i64_ret_i32(vm, c_map, 5usize, l0, l2, l4, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l7 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l6, 8u32)?;
            l8 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_i64_ret_i32(vm, c_map, 7usize, l0, l2, l4, l5, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l12 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
        }
    }
    let __t0 = l0;
    let __t1 = l4;
    let __t2 = l5;
    return dispatch.tail_step_p_i32_i32_i64_ret_i32(c_map, 8usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_d57309c91c42(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d57309c91c42_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_38bcfc3482b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_ret_i64(vm, c_map, 8usize, l0, l4, l9, l5, l6, l7, host)?;
                    l4 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = 0i32;
    l11 = l1;
    l12 = l4;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l5, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l6, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l7, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 64i32, host)?;
    l26 = s_i32_0;
    ops::i32_store8(vm, 0, l26, 0u32, l10)?;
    ops::i64_store(vm, 0, l26, 8u32, l11)?;
    ops::i64_store(vm, 0, l26, 16u32, l12)?;
    ops::i32_store8(vm, 0, l26, 24u32, l13)?;
    ops::i32_store(vm, 0, l26, 28u32, l14)?;
    ops::i32_store(vm, 0, l26, 32u32, l15)?;
    ops::i32_store(vm, 0, l26, 36u32, l16)?;
    ops::i32_store(vm, 0, l26, 40u32, l17)?;
    ops::i32_store(vm, 0, l26, 44u32, l19)?;
    ops::i32_store(vm, 0, l26, 48u32, l21)?;
    ops::i32_store(vm, 0, l26, 52u32, l23)?;
    ops::i32_store(vm, 0, l26, 56u32, l24)?;
    ops::i32_store(vm, 0, l26, 60u32, l25)?;
    l27 = l26;
    l28 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    l30 = l29;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_0958758b045c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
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
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(vm, c_map, 8usize, l0, l4, l11, l5, l6, l7, l8, l9, host)?;
                    l4 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = 1i32;
    l13 = l1;
    l14 = l4;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    l20 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l5, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l6, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l7, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l8, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l9, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 64i32, host)?;
    l26 = s_i32_0;
    ops::i32_store8(vm, 0, l26, 0u32, l12)?;
    ops::i64_store(vm, 0, l26, 8u32, l13)?;
    ops::i64_store(vm, 0, l26, 16u32, l14)?;
    ops::i32_store8(vm, 0, l26, 24u32, l15)?;
    ops::i32_store(vm, 0, l26, 28u32, l16)?;
    ops::i32_store(vm, 0, l26, 32u32, l17)?;
    ops::i32_store(vm, 0, l26, 36u32, l18)?;
    ops::i32_store(vm, 0, l26, 40u32, l20)?;
    ops::i32_store(vm, 0, l26, 44u32, l21)?;
    ops::i32_store(vm, 0, l26, 48u32, l22)?;
    ops::i32_store(vm, 0, l26, 52u32, l23)?;
    ops::i32_store(vm, 0, l26, 56u32, l24)?;
    ops::i32_store(vm, 0, l26, 60u32, l25)?;
    l27 = l26;
    l28 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    l30 = l29;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_a1e666ddf4b1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 32i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
    l7 = s_i32_0;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l3, l2, l4, l5, l6, l7, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l8 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l3, 0u32)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l0, s_i32_1, s_i32_2, l6, l7, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, l2, l8, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 16u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 24u32)?;
    l17 = s_i32_0;
    l18 = l8;
    l19 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 36i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, l11)?;
    ops::i32_store(vm, 0, l20, 4u32, l12)?;
    ops::i32_store(vm, 0, l20, 8u32, l13)?;
    ops::i32_store(vm, 0, l20, 12u32, l14)?;
    ops::i32_store(vm, 0, l20, 16u32, l15)?;
    ops::i32_store(vm, 0, l20, 20u32, l16)?;
    ops::i32_store(vm, 0, l20, 24u32, l17)?;
    ops::i32_store(vm, 0, l20, 28u32, l18)?;
    ops::i32_store(vm, 0, l20, 32u32, l19)?;
    l21 = l20;
    l22 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, l21)?;
    ops::i32_store(vm, 0, l23, 4u32, l22)?;
    l24 = l23;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_dc58010da155_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    'self_tail: loop {
        vm.deduct_1(host)?;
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
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
        l4 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
        l5 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 24u32)?;
        l6 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 28u32)?;
        l7 = s_i32_0;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 0i32, host)?;
        'blk_1: {
            if s_i32_0 != 0 {
                let __t0 = 2i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 1i32, host)?;
        'blk_2: {
            if s_i32_0 != 0 {
                let __t1 = ops::i32_and(l5, 65535i32);
                return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 2i32, host)?;
        'blk_3: {
            if s_i32_0 != 0 {
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 3i32, host)?;
                let __t2 = 16i32;
                let __t3 = s_i32_1;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t2, __t3);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 3i32, host)?;
        'blk_4: {
            if s_i32_0 != 0 {
                let __t4 = 14i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 4i32, host)?;
        'blk_5: {
            if s_i32_0 != 0 {
                let __t5 = 12i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t5);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 5i32, host)?;
        'blk_6: {
            if s_i32_0 != 0 {
                let __t6 = 15i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t6);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 6i32, host)?;
        'blk_7: {
            if s_i32_0 != 0 {
                s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                let __t7 = 16i32;
                let __t8 = s_i32_1;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t7, __t8);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 7i32, host)?;
        'blk_8: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                l8 = s_i32_0;
                l9 = 0i32;
                l10 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                l11 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                l12 = s_i32_0;
                l13 = 0i32;
                'blk_9: {
                    'blk_10: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l13, l12) != 0 {
                            break 'blk_9;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
                        l14 = s_i32_0;
                        'blk_11: {
                            vm.enter_call()?;
                            let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, l14, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l15 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l9 = 1i32;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l8, l15, host)?;
                        }
                        l13 = ops::i32_add(l13, 1i32);
                        continue 'blk_10;
                        break 'blk_10;
                    }
                }
                'blk_13: {
                    if l9 != 0 {
                        let __t9 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t9);
                    } else {
                        l16 = 18i32;
                        l17 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l8, host)?;
                        l18 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                        l19 = s_i32_0;
                        ops::i32_store8(vm, 0, l19, 0u32, l16)?;
                        ops::i32_store(vm, 0, l19, 4u32, l17)?;
                        ops::i32_store(vm, 0, l19, 8u32, l18)?;
                        l20 = l19;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 8i32, host)?;
        'blk_14: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_15: {
                    if s_i32_0 != 0 {
                        let __t10 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t10);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 18i32, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, ops::i64_extend_i32_u(l5), host)?;
                        l22 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 21i32, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
                        s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, ops::i64_extend_i32_u(l5), host)?;
                        l23 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l23));
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 9i32, host)?;
        'blk_18: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                let __t11 = l0;
                let __t12 = l1;
                let __t13 = l2;
                let __t14 = s_i32_3;
                l0 = __t11;
                l1 = __t12;
                l2 = __t13;
                l3 = __t14;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 10i32, host)?;
        'blk_19: {
            if s_i32_0 != 0 {
                s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                let __t15 = 17i32;
                let __t16 = s_i32_1;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t15, __t16);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 11i32, host)?;
        'blk_20: {
            if s_i32_0 != 0 {
                s_i32_3 = ops::i32_load(vm, 0, l3, 20u32)?;
                let __t17 = l0;
                let __t18 = l1;
                let __t19 = l2;
                let __t20 = s_i32_3;
                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 11usize, __t17, __t18, __t19, __t20);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, 12i32, host)?;
        'blk_21: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, 15i32, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_22: {
            if s_i32_0 != 0 {
                let __t21 = 0i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t21);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 16i32, host)?;
        'blk_23: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                l24 = s_i32_0;
                l25 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                l27 = s_i32_0;
                l28 = 0i32;
                'blk_24: {
                    'blk_25: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l28, l27) != 0 {
                            break 'blk_24;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l26, ops::i32_mul(l28, 4i32)), 0u32)?;
                        l29 = s_i32_0;
                        'blk_26: {
                            vm.enter_call()?;
                            let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, l29, host);
                            vm.exit_call();
                            s_i32_1 = __call_res?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l24, s_i32_1, host)?;
                        }
                        l28 = ops::i32_add(l28, 1i32);
                        continue 'blk_25;
                        break 'blk_25;
                    }
                }
                s_i32_3 = ops::i32_load(vm, 0, l3, 20u32)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l24, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l0, l1, l2, s_i32_3, s_i32_4, host)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
                l31 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 17i32, host)?;
        'blk_27: {
            if s_i32_0 != 0 {
                let __t22 = l0;
                let __t23 = l1;
                let __t24 = l2;
                let __t25 = l7;
                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 15usize, __t22, __t23, __t24, __t25);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 18i32, host)?;
        'blk_28: {
            if s_i32_0 != 0 {
                vm.deduct_1(host)?;
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l32 = s_i32_0;
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 1i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l33 = s_i32_0;
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 2i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l34 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_29: {
                    if s_i32_0 != 0 {
                        let __t26 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t26);
                    } else {
                    }
                }
                let __t27 = l33;
                let __t28 = l34;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 16usize, __t27, __t28);
            } else {
            }
        }
        vm.deduct_1(host)?;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 19i32, host)?;
        'blk_30: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 20i32, host)?;
            }
        }
        'blk_31: {
            if s_i32_0 != 0 {
                let __t29 = 0i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t29);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, 21i32, host)?;
        'blk_32: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, 23i32, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_33: {
            if s_i32_0 != 0 {
                let __t30 = 1i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t30);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 24i32, host)?;
        'blk_34: {
            if s_i32_0 != 0 {
                let __t31 = 0i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t31);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 25i32, host)?;
        'blk_35: {
            if s_i32_0 != 0 {
                s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                let __t32 = l0;
                let __t33 = l1;
                let __t34 = l2;
                let __t35 = l5;
                let __t36 = s_i32_4;
                return dispatch.tail_step_p_i32_i32_i32_i32_i32_ret_i32(c_map, 17usize, __t32, __t33, __t34, __t35, __t36);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 26i32, host)?;
        'blk_36: {
            if s_i32_0 != 0 {
                s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                s_i32_5 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 1i64, host)?;
                let __t37 = l0;
                let __t38 = l1;
                let __t39 = l2;
                let __t40 = l5;
                let __t41 = s_i32_4;
                let __t42 = s_i32_5;
                return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_ret_i32(c_map, 18usize, __t37, __t38, __t39, __t40, __t41, __t42);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 27i32, host)?;
        'blk_37: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l35 = s_i32_0;
                'blk_38: {
                    if ops::i32_eq(l5, 2564i32) != 0 {
                        let __t43 = 19i32;
                        let __t44 = l35;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t43, __t44);
                    } else {
                    }
                }
                'blk_39: {
                    if ops::i32_eq(l5, 2565i32) != 0 {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 0i32, host)?;
                        let __t45 = 20i32;
                        let __t46 = s_i32_1;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t45, __t46);
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 28i32, host)?;
        'blk_40: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l36 = s_i32_0;
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_3, host)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_41: {
                    if s_i32_0 != 0 {
                        let __t47 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t47);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l36, l37, host)?;
                'blk_42: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l37;
                    } else {
                        let __t48 = 20i32;
                        let __t49 = l37;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t48, __t49);
                    }
                }
                l38 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l38));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 29i32, host)?;
        'blk_43: {
            if s_i32_0 != 0 {
                s_i32_3 = ops::i32_load(vm, 0, l3, 20u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l0, l1, 1i32, s_i32_3, host)?;
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, 22i32, host)?;
                'blk_44: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l40 = 22i32;
                s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                l41 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                l42 = s_i32_0;
                ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                l43 = l42;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                l44 = s_i32_0;
                ops::i32_store8(vm, 0, l44, 0u32, l40)?;
                ops::i32_store(vm, 0, l44, 4u32, l41)?;
                ops::i32_store(vm, 0, l44, 8u32, l43)?;
                l45 = l44;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l45));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 30i32, host)?;
        'blk_45: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l46 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l46, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_46: {
                    if s_i32_0 != 0 {
                        let __t50 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t50);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l46, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, 22i32, host)?;
                'blk_47: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l46, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
                l47 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l47, 16u32)?;
                l48 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                l49 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
                l50 = s_i32_0;
                l51 = 0i32;
                'blk_48: {
                    'blk_49: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l51, l50) != 0 {
                            break 'blk_48;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l49, ops::i32_mul(l51, 4i32)), 0u32)?;
                        l52 = s_i32_0;
                        'blk_50: {
                            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, s_i32_0, s_i32_1, host)?;
                            'blk_51: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                                    l53 = s_i32_0;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l53));
                                } else {
                                }
                            }
                        }
                        l51 = ops::i32_add(l51, 1i32);
                        continue 'blk_49;
                        break 'blk_49;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 31i32, host)?;
        'blk_52: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                let __t51 = l0;
                let __t52 = l1;
                let __t53 = l2;
                let __t54 = s_i32_3;
                l0 = __t51;
                l1 = __t52;
                l2 = __t53;
                l3 = __t54;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 32i32, host)?;
        'blk_53: {
            if s_i32_0 != 0 {
                s_i32_3 = ops::i32_load(vm, 0, l3, 20u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l0, l1, 1i32, s_i32_3, host)?;
                l54 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l54, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, 24i32, host)?;
                'blk_54: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l55 = 24i32;
                s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                l56 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                l57 = s_i32_0;
                vm.deduct_1(host)?;
                ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                l58 = l57;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                l59 = s_i32_0;
                ops::i32_store8(vm, 0, l59, 0u32, l55)?;
                ops::i32_store(vm, 0, l59, 4u32, l56)?;
                ops::i32_store(vm, 0, l59, 8u32, l58)?;
                l60 = l59;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l60));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 33i32, host)?;
        'blk_55: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 34i32, host)?;
            }
        }
        'blk_56: {
            if s_i32_0 != 0 {
                s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                let __t55 = 19i32;
                let __t56 = s_i32_1;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t55, __t56);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 35i32, host)?;
        'blk_57: {
            if s_i32_0 != 0 {
                vm.deduct_1(host)?;
                s_i32_0 = 1i32;
            } else {
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 36i32, host)?;
            }
        }
        'blk_58: {
            if s_i32_0 != 0 {
                s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                let __t57 = 20i32;
                let __t58 = s_i32_1;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t57, __t58);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 37i32, host)?;
        'blk_59: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                let __t59 = l0;
                let __t60 = l1;
                let __t61 = 1i32;
                let __t62 = s_i32_3;
                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 6usize, __t59, __t60, __t61, __t62);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 38i32, host)?;
        'blk_60: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l61 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_61: {
                    if s_i32_0 != 0 {
                        let __t63 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t63);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, 23i32, host)?;
                'blk_62: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
                l62 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l62, 5u32)?;
                'blk_63: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                        s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
                        s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_64: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l62, 16u32)?;
                l63 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l63));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 39i32, host)?;
        'blk_65: {
            if s_i32_0 != 0 {
                s_i32_5 = ops::i32_load(vm, 0, l3, 36u32)?;
                let __t64 = l0;
                let __t65 = l1;
                let __t66 = l2;
                let __t67 = l5;
                let __t68 = l7;
                let __t69 = s_i32_5;
                return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_ret_i32(c_map, 23usize, __t64, __t65, __t66, __t67, __t68, __t69);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 40i32, host)?;
        'blk_66: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dc58010da155(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l64 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_67: {
                    if s_i32_0 != 0 {
                        let __t70 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t70);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 19i32, host)?;
                'blk_68: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 20i32, host)?;
                    }
                }
                'blk_69: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l64, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, host)?;
                        l65 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l65));
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_dc58010da155(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_dc58010da155_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cb2cd107b2d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
    let mut l11: i32 = p11;
    let mut l12: i32 = p12;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l10, 2533i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l10, 2534i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l10, 2535i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_4: {
                                if ops::i32_eq(l10, 2536i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_5: {
                                        if ops::i32_eq(l10, 2546i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_6: {
                                                if ops::i32_ge_u(l10, 2581i32) != 0 {
                                                    s_i32_0 = ops::i32_le_u(l10, 2583i32);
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
    'blk_7: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, l10, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, l3, l11, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, l3, l12, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 1i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, 1i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 17i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    return Ok(());
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                    l17 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
                    return Ok(());
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_12: {
        if ops::i32_ge_u(l10, 2518i32) != 0 {
            s_i32_0 = ops::i32_le_u(l10, 2523i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l15, 7i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 8i32, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    'blk_16: {
                        if ops::i32_eq(l10, 2518i32) != 0 {
                            s_i64_0 = 8589980711i64;
                        } else {
                            'blk_17: {
                                if ops::i32_eq(l10, 2519i32) != 0 {
                                    s_i64_0 = 8589980712i64;
                                } else {
                                    'blk_18: {
                                        if ops::i32_eq(l10, 2520i32) != 0 {
                                            s_i64_0 = 8589980713i64;
                                        } else {
                                            'blk_19: {
                                                if ops::i32_eq(l10, 2521i32) != 0 {
                                                    s_i64_0 = 8589980727i64;
                                                } else {
                                                    'blk_20: {
                                                        if ops::i32_eq(l10, 2522i32) != 0 {
                                                            s_i64_0 = 8589980728i64;
                                                        } else {
                                                            s_i64_0 = 8589980729i64;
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
                    l18 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 1i32, l18, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            'blk_21: {
                if ops::i32_eq(l10, 2518i32) != 0 {
                    s_i64_0 = 8589980765i64;
                } else {
                    'blk_22: {
                        if ops::i32_eq(l10, 2519i32) != 0 {
                            s_i64_0 = 8589980766i64;
                        } else {
                            'blk_23: {
                                if ops::i32_eq(l10, 2520i32) != 0 {
                                    s_i64_0 = 8589980768i64;
                                } else {
                                    vm.deduct_1(host)?;
                                    'blk_24: {
                                        if ops::i32_eq(l10, 2521i32) != 0 {
                                            s_i64_0 = 8589980776i64;
                                        } else {
                                            'blk_25: {
                                                if ops::i32_eq(l10, 2522i32) != 0 {
                                                    s_i64_0 = 8589980777i64;
                                                } else {
                                                    s_i64_0 = 8589980778i64;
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
            l19 = s_i64_0;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, l19, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_26: {
        if ops::i32_eq(l10, 2527i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l10, 2528i32);
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l15, 7i32, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            'blk_29: {
                if ops::i32_eq(l10, 2527i32) != 0 {
                    s_i64_0 = 8589980784i64;
                } else {
                    s_i64_0 = 8589980785i64;
                }
            }
            l20 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, l20, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_30: {
        if ops::i32_ge_u(l10, 2537i32) != 0 {
            s_i32_0 = ops::i32_le_u(l10, 2540i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_31: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l15, 7i32, host)?;
            'blk_32: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l10, 2537i32, host)?;
            l21 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 8i32, host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589980707i64, l21, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 1i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 9i32, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589980761i64, l21, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 10i32, host)?;
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589982113i64, l21, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 3i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589982177i64, l21, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 4i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_36: {
        if ops::i32_ge_u(l10, 2553i32) != 0 {
            s_i32_0 = ops::i32_le_u(l10, 2555i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_37: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, l15, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_38: {
        if ops::i32_ge_u(l10, 2556i32) != 0 {
            s_i32_0 = ops::i32_le_u(l10, 2558i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_39: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, l15, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_40: {
        if ops::i32_eq(l10, 2560i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l10, 2561i32);
        }
    }
    'blk_41: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 8i32, host)?;
            'blk_42: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = l6;
                    s_i32_2 = l4;
                    s_i32_3 = l5;
                    s_i32_4 = 1i32;
                    'blk_43: {
                        if ops::i32_eq(l10, 2560i32) != 0 {
                            s_i64_5 = 8589980731i64;
                        } else {
                            s_i64_5 = 8589980732i64;
                        }
                    }
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 9i32, host)?;
            'blk_44: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = l6;
                    s_i32_2 = l4;
                    s_i32_3 = l5;
                    s_i32_4 = 2i32;
                    'blk_45: {
                        if ops::i32_eq(l10, 2560i32) != 0 {
                            s_i64_5 = 8589980782i64;
                        } else {
                            s_i64_5 = 8589980783i64;
                        }
                    }
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l15, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l24 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l22, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l23, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, 207i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l24, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2540i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l24, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l15, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 18usize, l0, 207i32, ops::i64_extend_i32_u(s_i32_2), host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 19usize, l0, l15, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 20usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
            s_i32_0 = l0;
            'blk_46: {
                if ops::i32_eq(l10, 2560i32) != 0 {
                    s_i32_1 = 2525i32;
                } else {
                    s_i32_1 = 2526i32;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l23, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l24, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 18usize, l0, 203i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_47: {
        if ops::i32_eq(l10, 2563i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_48: {
                if ops::i32_eq(l10, 2570i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l10, 2571i32);
                }
            }
        }
    }
    'blk_49: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 22usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, l13, l15, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_50: {
        if ops::i32_eq(l10, 2609i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 4i32, 8589982151i64, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_51: {
        if ops::i32_eq(l10, 2614i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 23usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, l15, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_52: {
        if ops::i32_eq(l10, 2615i32) != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 24usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, l14, l15, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_5b572b22a427(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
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
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i32_12: i32 = 0i32;
    let mut s_i32_13: i32 = 0i32;
    let mut s_i32_14: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 15i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 20u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 24u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 28u32)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 16i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, l15, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 17i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l15, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 18i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 2i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 19i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2449i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 20i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, 1i32, s_i32_3, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l17 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2450i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l4, l5, l6, l7, l8, l16, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l17, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l18 = l17;
            l19 = l16;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 8i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, l18)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            l21 = l20;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 20i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l22, 16u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l22, host)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            l24 = s_i32_0;
            l25 = l23;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l24)?;
            ops::i32_store(vm, 0, l27, 4u32, l25)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l28, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 21i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2451i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 22i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2452i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 23i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2453i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            'blk_10: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 24i32, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2455i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 25i32, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 26i32, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 1i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, s_i32_12, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 27i32, host)?;
    vm.deduct_1(host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 1i64, host)?;
            s_i32_13 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 2i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 15usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, s_i32_12, s_i32_13, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 28i32, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
            s_i32_14 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l14, 0i64, host)?;
            s_i32_11 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, 1i32, s_i32_14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 16usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, s_i32_11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 29i32, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 17usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 30i32, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, l1, l2, l3, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l29, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, 22i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l30, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l31 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 20usize, l31, s_i32_1, host)?;
            l32 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l29, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 21usize, l0, l32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 31i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, l1, l2, l3, l33, host)?;
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l33, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, 22i32, host)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l34, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l35 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 20usize, l35, s_i32_1, host)?;
            l36 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2548i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l33, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 21usize, l0, l36, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_5b572b22a427(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 32i32, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 22usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l11, 33i32, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 38i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_25: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 24usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, l14, l15, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 39i32, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_12 = ops::i32_load(vm, 0, l10, 36u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 25usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, l15, s_i32_12, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 40i32, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 26usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_45752a0688c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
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
    l3 = l1;
    l4 = 1i64;
    l5 = 0i64;
    l6 = 0i32;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l7 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l4, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, l4, l5, l6, l2, l7, host)?;
            l8 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
            l3 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
            l4 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
            l5 = s_i64_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 24u32)?;
            l6 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_4: {
        if l6 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l9 = s_i32_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l10 = s_i32_3;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l11 = s_i32_4;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l12 = s_i32_6;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l7, host)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l13 = s_i32_8;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l14 = s_i32_9;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l15 = s_i32_10;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, 0i32, l9, s_i32_2, l10, l11, s_i32_5, l12, s_i32_7, l13, l14, l15, host)?;
    l16 = s_i32_0;
    l17 = l16;
    l18 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_4a9f3ea0864c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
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
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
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
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l2, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l5)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 2205i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    l6 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l6, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                    l7 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 0u32)?;
                    l8 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 0u32)?;
                    l9 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l10 = s_i32_1;
                    ops::i32_store(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, l10, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                    l3 = s_i64_0;
                } else {
                    l5 = 1i32;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l3, host)?;
    l11 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l11, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 11usize, l0, s_i64_1, 2241i32, host)?;
    l12 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 26i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l13, 16u32, 8029462248218124127i64)?;
    ops::i32_store8(vm, 0, l13, 24u32, 110i32)?;
    ops::i32_store8(vm, 0, l13, 25u32, 95i32)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l13, s_i32_1, host)?;
    l14 = s_i32_0;
    l15 = 0i32;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    l16 = s_i32_0;
    l17 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
    l18 = s_i32_0;
    ops::i32_store8(vm, 0, l18, 0u32, l15)?;
    ops::i32_store(vm, 0, l18, 4u32, l16)?;
    ops::i32_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l19, host)?;
    l20 = s_i32_0;
    l21 = 0i32;
    l22 = 0i32;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
    l24 = s_i32_0;
    ops::i32_store8(vm, 0, l24, 0u32, l22)?;
    ops::i32_store(vm, 0, l24, 4u32, l23)?;
    l25 = l24;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l26 = s_i32_0;
    l27 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l4, host)?;
    l28 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    l30 = l29;
    l31 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 28i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l21)?;
    ops::i32_store(vm, 0, l32, 4u32, l25)?;
    ops::i32_store(vm, 0, l32, 8u32, l26)?;
    ops::i32_store(vm, 0, l32, 12u32, l27)?;
    ops::i32_store(vm, 0, l32, 16u32, l28)?;
    ops::i32_store(vm, 0, l32, 20u32, l30)?;
    ops::i32_store(vm, 0, l32, 24u32, l31)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l34 = s_i32_0;
    l35 = 0i32;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l35)) != 0 {
                break 'blk_5;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l12, host)?;
            l12 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_7: {
                if ops::i64_ge_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            'blk_8: {
                if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l12, 1i64, host)?;
                    l12 = s_i64_0;
                    l35 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l12, host)?;
                    l36 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l36, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l34, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l36, 8u32)?;
                    l12 = s_i64_0;
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l37 = s_i32_3;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l38 = s_i32_4;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 17usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l39 = s_i32_6;
    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l40 = s_i32_7;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l41 = s_i32_8;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l42 = s_i32_9;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    l43 = l33;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
    l44 = s_i32_10;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l44, 16u32, l43)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, 15i32, 0i32, s_i32_2, l37, l38, s_i32_5, l39, l40, l41, l42, l44, host)?;
    l45 = s_i32_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l46 = s_i32_3;
    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l47 = s_i32_4;
    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l48 = s_i32_6;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l34, host)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l49 = s_i32_8;
    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l50 = s_i32_9;
    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l51 = s_i32_10;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, 16i32, 0i32, s_i32_2, l46, l47, l19, l48, s_i32_7, l49, l50, l51, host)?;
    l52 = s_i32_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l53 = s_i32_3;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l54 = s_i32_4;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 17usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l55 = s_i32_6;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    l56 = l45;
    l57 = l52;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
    l58 = s_i32_7;
    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
    ops::i32_store(vm, 0, l58, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l58, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l58, 16u32, l56)?;
    ops::i32_store(vm, 0, l58, 20u32, l57)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l59 = s_i32_8;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l60 = s_i32_9;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l61 = s_i32_10;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, 17i32, 0i32, s_i32_2, l53, l54, s_i32_5, l55, l58, l59, l60, l61, host)?;
    l62 = s_i32_0;
    l63 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    l65 = l64;
    return Ok(l65);
    }

}
