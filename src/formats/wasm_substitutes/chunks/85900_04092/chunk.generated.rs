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

//! Generated native Rust WebAssembly substitute chunk `85900_04092`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_742e194c2677(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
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
                    let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
                    let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
                    let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
                    let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
                            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
                    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                    'blk_31: {
                        if ops::i32_and(s_i32_0, ops::i32_or(ops::i32_eq(s_i32_1, 1116354i32), ops::i32_eq(s_i32_2, 1114711i32))) != 0 {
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
                            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
                    let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
                    let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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
            let __call_res = Self::f_742e194c2677(vm, dispatch, g_map, c_map, host);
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

}
