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

//! Generated native Rust WebAssembly substitute chunk `85899_79292_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_9b191e5adcb6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l5 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l5, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l2, s_i32_2, s_i32_3, host)?;
            'blk_3: {
                if ops::i32_or(s_i32_0, ops::i32_eqz(s_i32_1)) != 0 {
                    l6 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_2, host)?;
                            l6 = ops::i32_add(1i32, s_i32_1);
                        }
                    }
                    s_i32_3 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_4 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_5 = ops::i32_load(vm, 0, l1, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 0i32, l6, s_i32_3, s_i32_4, s_i32_5, host)?;
                    l7 = s_i32_0;
                    'blk_5: {
                        if l7 != 0 {
                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l7, l3, l4, host)?;
                        }
                    }
                }
            }
            return Ok(());
        }
    }
    'blk_6: {
        if ops::i32_eq(l5, 16i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
            l9 = s_i32_0;
            l10 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l10, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 0u32)?;
                    'blk_9: {
                        if ops::i32_or(ops::i32_eq(s_i32_0, 11i32), ops::i32_eq(s_i32_1, 12i32)) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l11, 16u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l12, l3, l4, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_1 = ops::i32_load(vm, 0, l11, 8u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l11, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l12, s_i32_1, s_i32_2, host)?;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, l11, l12, l3, l4, host);
                            vm.exit_call();
                            __call_res?;
                        }
                    }
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            return Ok(());
        }
    }
    'blk_10: {
        if ops::i32_or(ops::i32_eq(l5, 4i32), ops::i32_eq(l5, 6i32)) != 0 {
            'blk_11: {
                if ops::i32_eq(l5, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
                }
            }
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
            l9 = s_i32_0;
            l10 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_12;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l10, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
                    vm.exit_call();
                    __call_res?;
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            return Ok(());
        }
    }
    'blk_14: {
        if ops::i32_eq(l5, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
            l9 = s_i32_0;
            l10 = 0i32;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_15;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l10, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
                    vm.exit_call();
                    __call_res?;
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            return Ok(());
        }
    }
    'blk_17: {
        if ops::i32_or(ops::i32_eq(l5, 7i32), ops::i32_or(ops::i32_eq(l5, 28i32), ops::i32_eq(l5, 29i32))) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_18: {
        if ops::i32_eq(l5, 25i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_19: {
        if ops::i32_eq(l5, 8i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_20: {
        if ops::i32_eq(l5, 26i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_21: {
        if ops::i32_eq(l5, 17i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_22: {
        if ops::i32_eq(l5, 27i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_9b191e5adcb6(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_ee5b9a1e2cca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 36u32)?;
    l4 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l4, 2i32) != 0 {
            return Ok(());
        }
    }
    'blk_2: {
        if ops::i32_eq(l4, 1i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    ops::i32_store(vm, 0, l1, 36u32, 1i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 24u32)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, s_i32_1, s_i32_2, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, l0)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    ops::i32_store(vm, 0, l5, 4u32, s_i32_1)?;
    ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l3)?;
    ops::i32_store(vm, 0, l5, 20u32, -1i32)?;
    ops::i32_store(vm, 0, l5, 24u32, l2)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    ops::i32_store(vm, 0, l5, 28u32, s_i32_1)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    ops::i32_store(vm, 0, l5, 32u32, s_i32_1)?;
    ops::i32_store(vm, 0, l5, 36u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 40u32, 1i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 24u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, 0i32, host)?;
    l6 = s_i32_0;
    'blk_3: {
        if ops::i32_ne(l6, 1i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 28u32)?;
            'blk_4: {
                if ops::i32_ne(l6, s_i32_1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l1, 32u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l2, 36i32, s_i32_2, host)?;
        }
    }
    ops::i32_store(vm, 0, l1, 36u32, 2i32)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_c3c437981c4e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 0i32, host)?;
    l0 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 35i32, s_i32_2, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, 4i32, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 15i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 11i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 1i32, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 36i32, s_i32_2, host)?;
    l1 = -1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, 2228432i32, host)?;
            l1 = s_i32_0;
            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 35i32, s_i32_2, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 33i32, l1, host)?;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_3;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_5;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l5, l7, host)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l3, s_i32_1, l0, l1, host)?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    'blk_7: {
        if ops::i32_ge_s(l1, 0i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 32i32, l1, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 36i32, s_i32_2, host)?;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l0, host)?;
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 10usize, s_i32_0, l8, s_i32_2, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_380dce2c394a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
    l0 = s_i32_0;
    l1 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1, l0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l2, 20u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l3, host)?;
            l4 = s_i32_0;
            l5 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l5, l4) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l5, host)?;
                    l6 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 36u32)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, l6, 0i32, 0i32, 0i32, host)?;
                    l5 = ops::i32_add(l5, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l1 = ops::i32_add(l1, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_4bfa1c97c0fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, 4i32, 1885697139i64, 0i64, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, 4i32, 1852399981i64, 0i64, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 4i32, host)?;
    'blk_1: {
        if ops::i32_ge_s(s_i32_0, 0i32) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 4i32, host)?;
    'blk_2: {
        if ops::i32_ge_s(s_i32_0, 0i32) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l2 = ops::i32_sub(s_i32_0, 1i32);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, 8i32, 3i32, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l2, 0i32, 0i32, l0, 4i32, 1i32, l4, host)?;
    l5 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l5, 32u32)?;
    'blk_3: {
        if ops::i32_and(l5, ops::i32_ne(s_i32_1, l3)) != 0 {
            l5 = 0i32;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, 4i32, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 2228432i32, host)?;
    l7 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 16i32, s_i32_2, host)?;
        }
    }
    'blk_5: {
        if l5 != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l7, 2228432i32, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l7, 2228432i32, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l7, 2228432i32, host)?;
            l11 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l7, 16i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 16i32, l8, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 33i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l7, 4i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, 40i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 33i32, l11, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l7, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, 40i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, 54i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 32i32, l11, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, 54i32, 2i32, 4i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 32i32, l11, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, 54i32, 2i32, 8i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l7, 1i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, 54i32, 2i32, 12i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 32i32, l9, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l5, 36u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 16i32, s_i32_2, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 33i32, l10, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l7, 8i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 32i32, l10, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, 40i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, 54i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l7, 12i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l7, 32i32, l10, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, 40i32, 2i32, 4i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, 54i32, 2i32, 0i32, host)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l7, 0i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l7, host)?;
    l12 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 14usize, l6, l12, s_i32_2, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_4209eb44329a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    ops::i32_store(vm, 0, 12i32, 0u32, s_i32_1)?;
    return Ok(0i32);
    }

}
