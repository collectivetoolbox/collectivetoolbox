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

}
