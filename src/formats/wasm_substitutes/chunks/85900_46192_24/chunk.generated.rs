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

//! Generated native Rust WebAssembly substitute chunk `85900_46192_24`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_29c082eb1782(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 23i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
                    l5 = s_i32_0;
                    l6 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l7 = s_i32_0;
                    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
                    ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l7, 16u32, l6)?;
                    s_i32_0 = l7;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                    s_i32_0 = l8;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 24i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                    l9 = s_i32_0;
                    l10 = l9;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 2i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
                            l11 = s_i32_0;
                            l12 = l11;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                            l13 = s_i32_0;
                            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                            ops::i32_store(vm, 0, l13, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l13, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l13, 16u32, l12)?;
                            s_i32_0 = l13;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l14 = s_i32_0;
                            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                            s_i32_0 = l14;
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, 22i32) != 0 {
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
                            l15 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                            l16 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                            l17 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                            l18 = s_i32_0;
                            l19 = 0i32;
                            'blk_6: {
                                'blk_7: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l19, l18) != 0 {
                                        break 'blk_6;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
                                    l20 = s_i32_0;
                                    'blk_8: {
                                        vm.enter_call()?;
                                        let __call_res = Self::f_29c082eb1782(vm, dispatch, g_map, c_map, l20, host);
                                        vm.exit_call();
                                        s_i32_1 = __call_res?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l15, s_i32_1, host)?;
                                    }
                                    l19 = ops::i32_add(l19, 1i32);
                                    continue 'blk_7;
                                    break 'blk_7;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l15, host)?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_9: {
                                if ops::i32_eq(s_i32_0, 20i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 2i64, host)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                                    l22 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                                    l23 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                                    l24 = s_i32_0;
                                    l25 = 0i32;
                                    'blk_10: {
                                        'blk_11: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l25, l24) != 0 {
                                                break 'blk_10;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
                                            l26 = s_i32_0;
                                            'blk_12: {
                                                vm.enter_call()?;
                                                let __call_res = Self::f_29c082eb1782(vm, dispatch, g_map, c_map, l26, host);
                                                vm.exit_call();
                                                s_i32_1 = __call_res?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l21, s_i32_1, host)?;
                                            }
                                            l25 = ops::i32_add(l25, 1i32);
                                            continue 'blk_11;
                                            break 'blk_11;
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l21, host)?;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                    'blk_13: {
                                        if ops::i32_eq(s_i32_0, 21i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 2i64, host)?;
                                            l27 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                                            l28 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                                            l29 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                                            l30 = s_i32_0;
                                            l31 = 0i32;
                                            'blk_14: {
                                                'blk_15: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l31, l30) != 0 {
                                                        break 'blk_14;
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
                                                    l32 = s_i32_0;
                                                    'blk_16: {
                                                        vm.enter_call()?;
                                                        let __call_res = Self::f_29c082eb1782(vm, dispatch, g_map, c_map, l32, host);
                                                        vm.exit_call();
                                                        s_i32_1 = __call_res?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l27, s_i32_1, host)?;
                                                    }
                                                    l31 = ops::i32_add(l31, 1i32);
                                                    continue 'blk_15;
                                                    break 'blk_15;
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l27, host)?;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l33 = s_i32_0;
                                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                            s_i32_0 = l33;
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
    l34 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_94ae7db814db(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
            l6 = s_i32_0;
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
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l10, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
                    }
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l0, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l15 = s_i32_0;
            l16 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l16, l15) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l14, ops::i32_mul(l16, 4i32)), 0u32)?;
                    l17 = s_i32_0;
                    'blk_8: {
                        s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
                    }
                    l16 = ops::i32_add(l16, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l0, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l19 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l19, 12u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l0, host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
            l22 = s_i32_0;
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
                        s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                        l27 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                        'blk_14: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                l28 = s_i32_0;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l28, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
                            } else {
                            }
                        }
                    }
                    l25 = ops::i32_add(l25, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l3, host)?;
    l29 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l29);
    }

    #[inline(never)]
    pub fn f_764dd12a70f7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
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
                s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
                        l8 = s_i32_0;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l8);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_41a421d049ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    l6 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 4i32)), 0u32)?;
            l10 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l11 = l10;
                        l12 = l2;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l13 = s_i32_1;
                        vm.memory_copy(0, 0, l13, l11, 8i32, host)?;
                        ops::i32_store8(vm, 0, l13, 4u32, l12)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l13, host)?;
                        l5 = 1i32;
                    } else {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l10, host)?;
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_5: {
        if ops::i32_eqz(l5) != 0 {
            l14 = l1;
            l15 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, l14)?;
            ops::i32_store8(vm, 0, l16, 4u32, l15)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l16, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
    l17 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_f28554c1cc1e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i64 = 0i64;
    let mut l189: i64 = 0i64;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i64 = 0i64;
    let mut l193: i64 = 0i64;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i64 = 0i64;
    let mut l197: i64 = 0i64;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i64 = 0i64;
    let mut l207: i64 = 0i64;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i64 = 0i64;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i64 = 0i64;
    let mut l233: i64 = 0i64;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i64 = 0i64;
    let mut l245: i64 = 0i64;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i64 = 0i64;
    let mut l249: i64 = 0i64;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i64 = 0i64;
    let mut l253: i64 = 0i64;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i64 = 0i64;
    let mut l257: i64 = 0i64;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i64 = 0i64;
    let mut l261: i64 = 0i64;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i64 = 0i64;
    let mut l269: i64 = 0i64;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i64 = 0i64;
    let mut l273: i64 = 0i64;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i64 = 0i64;
    let mut l277: i64 = 0i64;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i64 = 0i64;
    let mut l281: i64 = 0i64;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i64 = 0i64;
    let mut l285: i64 = 0i64;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i64 = 0i64;
    let mut l289: i64 = 0i64;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i64 = 0i64;
    let mut l293: i64 = 0i64;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i64 = 0i64;
    let mut l297: i64 = 0i64;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i64 = 0i64;
    let mut l301: i64 = 0i64;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
    let mut l304: i64 = 0i64;
    let mut l305: i64 = 0i64;
    let mut l306: i32 = 0i32;
    let mut l307: i32 = 0i32;
    let mut l308: i64 = 0i64;
    let mut l309: i64 = 0i64;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i64 = 0i64;
    let mut l313: i64 = 0i64;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i64 = 0i64;
    let mut l317: i64 = 0i64;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i64 = 0i64;
    let mut l322: i64 = 0i64;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i64 = 0i64;
    let mut l326: i64 = 0i64;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i64 = 0i64;
    let mut l330: i64 = 0i64;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i64 = 0i64;
    let mut l334: i64 = 0i64;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i64 = 0i64;
    let mut l338: i64 = 0i64;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i64 = 0i64;
    let mut l342: i64 = 0i64;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i64 = 0i64;
    let mut l346: i64 = 0i64;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i64 = 0i64;
    let mut l350: i64 = 0i64;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i64 = 0i64;
    let mut l354: i64 = 0i64;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i64 = 0i64;
    let mut l358: i64 = 0i64;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i64 = 0i64;
    let mut l362: i64 = 0i64;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i64 = 0i64;
    let mut l366: i64 = 0i64;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i64 = 0i64;
    let mut l370: i64 = 0i64;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i64 = 0i64;
    let mut l374: i64 = 0i64;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i64 = 0i64;
    let mut l378: i64 = 0i64;
    let mut l379: i32 = 0i32;
    let mut l380: i32 = 0i32;
    let mut l381: i64 = 0i64;
    let mut l382: i64 = 0i64;
    let mut l383: i32 = 0i32;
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
    let mut l394: i32 = 0i32;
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
    let mut l409: i32 = 0i32;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l0, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l2;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l6)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            l14 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 16u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l15, host)?;
            l16 = s_i32_0;
            l17 = l2;
            l18 = 1i32;
            l19 = 73i64;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            l23 = 110i64;
            l24 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            l27 = 102i64;
            l28 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            l31 = 105i64;
            l32 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            l35 = 110i64;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            l39 = 105i64;
            l40 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i64_store(vm, 0, l41, 0u32, l39)?;
            ops::i64_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            l43 = 116i64;
            l44 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i64_store(vm, 0, l45, 0u32, l43)?;
            ops::i64_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            l47 = 101i64;
            l48 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i64_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            l50 = l49;
            l51 = 45i64;
            l52 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i64_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            l54 = l53;
            l55 = 115i64;
            l56 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i64_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            l58 = l57;
            l59 = 105i64;
            l60 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            l63 = 122i64;
            l64 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i64_store(vm, 0, l65, 0u32, l63)?;
            ops::i64_store(vm, 0, l65, 8u32, l64)?;
            l66 = l65;
            l67 = 101i64;
            l68 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i64_store(vm, 0, l69, 0u32, l67)?;
            ops::i64_store(vm, 0, l69, 8u32, l68)?;
            l70 = l69;
            l71 = 32i64;
            l72 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i64_store(vm, 0, l73, 0u32, l71)?;
            ops::i64_store(vm, 0, l73, 8u32, l72)?;
            l74 = l73;
            l75 = 117i64;
            l76 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i64_store(vm, 0, l77, 0u32, l75)?;
            ops::i64_store(vm, 0, l77, 8u32, l76)?;
            l78 = l77;
            l79 = 110i64;
            l80 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i64_store(vm, 0, l81, 0u32, l79)?;
            ops::i64_store(vm, 0, l81, 8u32, l80)?;
            l82 = l81;
            l83 = 103i64;
            l84 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i64_store(vm, 0, l85, 0u32, l83)?;
            ops::i64_store(vm, 0, l85, 8u32, l84)?;
            l86 = l85;
            l87 = 117i64;
            l88 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i64_store(vm, 0, l89, 0u32, l87)?;
            ops::i64_store(vm, 0, l89, 8u32, l88)?;
            l90 = l89;
            l91 = 97i64;
            l92 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i64_store(vm, 0, l93, 0u32, l91)?;
            ops::i64_store(vm, 0, l93, 8u32, l92)?;
            l94 = l93;
            l95 = 114i64;
            l96 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i64_store(vm, 0, l97, 0u32, l95)?;
            ops::i64_store(vm, 0, l97, 8u32, l96)?;
            l98 = l97;
            l99 = 100i64;
            l100 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l101 = s_i32_0;
            ops::i64_store(vm, 0, l101, 0u32, l99)?;
            ops::i64_store(vm, 0, l101, 8u32, l100)?;
            l102 = l101;
            l103 = 101i64;
            l104 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l105 = s_i32_0;
            ops::i64_store(vm, 0, l105, 0u32, l103)?;
            ops::i64_store(vm, 0, l105, 8u32, l104)?;
            l106 = l105;
            l107 = 100i64;
            l108 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l109 = s_i32_0;
            ops::i64_store(vm, 0, l109, 0u32, l107)?;
            ops::i64_store(vm, 0, l109, 8u32, l108)?;
            l110 = l109;
            l111 = 32i64;
            l112 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l113 = s_i32_0;
            ops::i64_store(vm, 0, l113, 0u32, l111)?;
            ops::i64_store(vm, 0, l113, 8u32, l112)?;
            l114 = l113;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 112i32, host)?;
            l115 = s_i32_0;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l115, 16u32, l22)?;
            ops::i32_store(vm, 0, l115, 20u32, l26)?;
            ops::i32_store(vm, 0, l115, 24u32, l30)?;
            ops::i32_store(vm, 0, l115, 28u32, l34)?;
            ops::i32_store(vm, 0, l115, 32u32, l38)?;
            ops::i32_store(vm, 0, l115, 36u32, l42)?;
            ops::i32_store(vm, 0, l115, 40u32, l46)?;
            ops::i32_store(vm, 0, l115, 44u32, l50)?;
            ops::i32_store(vm, 0, l115, 48u32, l54)?;
            ops::i32_store(vm, 0, l115, 52u32, l58)?;
            ops::i32_store(vm, 0, l115, 56u32, l62)?;
            ops::i32_store(vm, 0, l115, 60u32, l66)?;
            ops::i32_store(vm, 0, l115, 64u32, l70)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l115, 68u32, l74)?;
            ops::i32_store(vm, 0, l115, 72u32, l78)?;
            ops::i32_store(vm, 0, l115, 76u32, l82)?;
            ops::i32_store(vm, 0, l115, 80u32, l86)?;
            ops::i32_store(vm, 0, l115, 84u32, l90)?;
            ops::i32_store(vm, 0, l115, 88u32, l94)?;
            ops::i32_store(vm, 0, l115, 92u32, l98)?;
            ops::i32_store(vm, 0, l115, 96u32, l102)?;
            ops::i32_store(vm, 0, l115, 100u32, l106)?;
            ops::i32_store(vm, 0, l115, 104u32, l110)?;
            ops::i32_store(vm, 0, l115, 108u32, l114)?;
            l116 = 114i64;
            l117 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l118 = s_i32_1;
            ops::i64_store(vm, 0, l118, 0u32, l116)?;
            ops::i64_store(vm, 0, l118, 8u32, l117)?;
            l119 = l118;
            l120 = 101i64;
            l121 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l122 = s_i32_1;
            ops::i64_store(vm, 0, l122, 0u32, l120)?;
            ops::i64_store(vm, 0, l122, 8u32, l121)?;
            l123 = l122;
            l124 = 99i64;
            l125 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l126 = s_i32_1;
            ops::i64_store(vm, 0, l126, 0u32, l124)?;
            ops::i64_store(vm, 0, l126, 8u32, l125)?;
            l127 = l126;
            l128 = 117i64;
            l129 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l130 = s_i32_1;
            ops::i64_store(vm, 0, l130, 0u32, l128)?;
            ops::i64_store(vm, 0, l130, 8u32, l129)?;
            l131 = l130;
            l132 = 114i64;
            l133 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l134 = s_i32_1;
            ops::i64_store(vm, 0, l134, 0u32, l132)?;
            ops::i64_store(vm, 0, l134, 8u32, l133)?;
            l135 = l134;
            l136 = 115i64;
            l137 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l138 = s_i32_1;
            ops::i64_store(vm, 0, l138, 0u32, l136)?;
            ops::i64_store(vm, 0, l138, 8u32, l137)?;
            l139 = l138;
            l140 = 105i64;
            l141 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l142 = s_i32_1;
            ops::i64_store(vm, 0, l142, 0u32, l140)?;
            ops::i64_store(vm, 0, l142, 8u32, l141)?;
            l143 = l142;
            l144 = 118i64;
            l145 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l146 = s_i32_1;
            ops::i64_store(vm, 0, l146, 0u32, l144)?;
            ops::i64_store(vm, 0, l146, 8u32, l145)?;
            l147 = l146;
            l148 = 101i64;
            l149 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l150 = s_i32_1;
            ops::i64_store(vm, 0, l150, 0u32, l148)?;
            ops::i64_store(vm, 0, l150, 8u32, l149)?;
            l151 = l150;
            l152 = 32i64;
            l153 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l154 = s_i32_1;
            ops::i64_store(vm, 0, l154, 0u32, l152)?;
            ops::i64_store(vm, 0, l154, 8u32, l153)?;
            l155 = l154;
            l156 = 116i64;
            l157 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l158 = s_i32_1;
            ops::i64_store(vm, 0, l158, 0u32, l156)?;
            ops::i64_store(vm, 0, l158, 8u32, l157)?;
            l159 = l158;
            l160 = 121i64;
            l161 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l162 = s_i32_1;
            ops::i64_store(vm, 0, l162, 0u32, l160)?;
            ops::i64_store(vm, 0, l162, 8u32, l161)?;
            l163 = l162;
            l164 = 112i64;
            l165 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l166 = s_i32_1;
            ops::i64_store(vm, 0, l166, 0u32, l164)?;
            ops::i64_store(vm, 0, l166, 8u32, l165)?;
            l167 = l166;
            l168 = 101i64;
            l169 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l170 = s_i32_1;
            ops::i64_store(vm, 0, l170, 0u32, l168)?;
            ops::i64_store(vm, 0, l170, 8u32, l169)?;
            l171 = l170;
            l172 = 32i64;
            l173 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l174 = s_i32_1;
            ops::i64_store(vm, 0, l174, 0u32, l172)?;
            ops::i64_store(vm, 0, l174, 8u32, l173)?;
            vm.deduct_1(host)?;
            l175 = l174;
            l176 = 99i64;
            l177 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l178 = s_i32_1;
            ops::i64_store(vm, 0, l178, 0u32, l176)?;
            ops::i64_store(vm, 0, l178, 8u32, l177)?;
            l179 = l178;
            l180 = 121i64;
            l181 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l182 = s_i32_1;
            ops::i64_store(vm, 0, l182, 0u32, l180)?;
            ops::i64_store(vm, 0, l182, 8u32, l181)?;
            l183 = l182;
            l184 = 99i64;
            l185 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l186 = s_i32_1;
            ops::i64_store(vm, 0, l186, 0u32, l184)?;
            ops::i64_store(vm, 0, l186, 8u32, l185)?;
            l187 = l186;
            l188 = 108i64;
            l189 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l190 = s_i32_1;
            ops::i64_store(vm, 0, l190, 0u32, l188)?;
            ops::i64_store(vm, 0, l190, 8u32, l189)?;
            l191 = l190;
            l192 = 101i64;
            l193 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l194 = s_i32_1;
            ops::i64_store(vm, 0, l194, 0u32, l192)?;
            ops::i64_store(vm, 0, l194, 8u32, l193)?;
            l195 = l194;
            l196 = 32i64;
            l197 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l198 = s_i32_1;
            ops::i64_store(vm, 0, l198, 0u32, l196)?;
            ops::i64_store(vm, 0, l198, 8u32, l197)?;
            l199 = l198;
            l200 = 39i64;
            l201 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l202 = s_i32_1;
            ops::i64_store(vm, 0, l202, 0u32, l200)?;
            ops::i64_store(vm, 0, l202, 8u32, l201)?;
            l203 = l202;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 104i32, host)?;
            l204 = s_i32_1;
            ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
            ops::i32_store(vm, 0, l204, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l204, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l204, 16u32, l119)?;
            ops::i32_store(vm, 0, l204, 20u32, l123)?;
            ops::i32_store(vm, 0, l204, 24u32, l127)?;
            ops::i32_store(vm, 0, l204, 28u32, l131)?;
            ops::i32_store(vm, 0, l204, 32u32, l135)?;
            ops::i32_store(vm, 0, l204, 36u32, l139)?;
            ops::i32_store(vm, 0, l204, 40u32, l143)?;
            ops::i32_store(vm, 0, l204, 44u32, l147)?;
            ops::i32_store(vm, 0, l204, 48u32, l151)?;
            ops::i32_store(vm, 0, l204, 52u32, l155)?;
            ops::i32_store(vm, 0, l204, 56u32, l159)?;
            ops::i32_store(vm, 0, l204, 60u32, l163)?;
            ops::i32_store(vm, 0, l204, 64u32, l167)?;
            ops::i32_store(vm, 0, l204, 68u32, l171)?;
            ops::i32_store(vm, 0, l204, 72u32, l175)?;
            ops::i32_store(vm, 0, l204, 76u32, l179)?;
            ops::i32_store(vm, 0, l204, 80u32, l183)?;
            ops::i32_store(vm, 0, l204, 84u32, l187)?;
            ops::i32_store(vm, 0, l204, 88u32, l191)?;
            ops::i32_store(vm, 0, l204, 92u32, l195)?;
            ops::i32_store(vm, 0, l204, 96u32, l199)?;
            ops::i32_store(vm, 0, l204, 100u32, l203)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l115, l204, host)?;
            l205 = s_i32_0;
            l206 = 32i64;
            l207 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l208 = s_i32_0;
            ops::i64_store(vm, 0, l208, 0u32, l206)?;
            ops::i64_store(vm, 0, l208, 8u32, l207)?;
            l209 = l208;
            l210 = 45i64;
            l211 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l212 = s_i32_0;
            ops::i64_store(vm, 0, l212, 0u32, l210)?;
            ops::i64_store(vm, 0, l212, 8u32, l211)?;
            l213 = l212;
            l214 = 62i64;
            l215 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l216 = s_i32_0;
            ops::i64_store(vm, 0, l216, 0u32, l214)?;
            ops::i64_store(vm, 0, l216, 8u32, l215)?;
            l217 = l216;
            l218 = 32i64;
            l219 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l220 = s_i32_0;
            ops::i64_store(vm, 0, l220, 0u32, l218)?;
            ops::i64_store(vm, 0, l220, 8u32, l219)?;
            l221 = l220;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
            l222 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
            ops::i32_store(vm, 0, l222, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l222, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l222, 16u32, l209)?;
            ops::i32_store(vm, 0, l222, 20u32, l213)?;
            ops::i32_store(vm, 0, l222, 24u32, l217)?;
            ops::i32_store(vm, 0, l222, 28u32, l221)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l222, l16, host)?;
            l223 = s_i32_0;
            l224 = 39i64;
            l225 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l226 = s_i32_0;
            ops::i64_store(vm, 0, l226, 0u32, l224)?;
            ops::i64_store(vm, 0, l226, 8u32, l225)?;
            l227 = l226;
            l228 = 32i64;
            l229 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l230 = s_i32_0;
            ops::i64_store(vm, 0, l230, 0u32, l228)?;
            ops::i64_store(vm, 0, l230, 8u32, l229)?;
            l231 = l230;
            l232 = 40i64;
            l233 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l234 = s_i32_0;
            ops::i64_store(vm, 0, l234, 0u32, l232)?;
            ops::i64_store(vm, 0, l234, 8u32, l233)?;
            l235 = l234;
            l236 = 119i64;
            l237 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l238 = s_i32_0;
            ops::i64_store(vm, 0, l238, 0u32, l236)?;
            ops::i64_store(vm, 0, l238, 8u32, l237)?;
            l239 = l238;
            l240 = 114i64;
            l241 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l242 = s_i32_0;
            ops::i64_store(vm, 0, l242, 0u32, l240)?;
            ops::i64_store(vm, 0, l242, 8u32, l241)?;
            l243 = l242;
            l244 = 97i64;
            l245 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l246 = s_i32_0;
            ops::i64_store(vm, 0, l246, 0u32, l244)?;
            ops::i64_store(vm, 0, l246, 8u32, l245)?;
            l247 = l246;
            l248 = 112i64;
            l249 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l250 = s_i32_0;
            ops::i64_store(vm, 0, l250, 0u32, l248)?;
            ops::i64_store(vm, 0, l250, 8u32, l249)?;
            l251 = l250;
            l252 = 32i64;
            l253 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l254 = s_i32_0;
            ops::i64_store(vm, 0, l254, 0u32, l252)?;
            ops::i64_store(vm, 0, l254, 8u32, l253)?;
            l255 = l254;
            l256 = 114i64;
            l257 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l258 = s_i32_0;
            ops::i64_store(vm, 0, l258, 0u32, l256)?;
            ops::i64_store(vm, 0, l258, 8u32, l257)?;
            l259 = l258;
            l260 = 101i64;
            l261 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l262 = s_i32_0;
            ops::i64_store(vm, 0, l262, 0u32, l260)?;
            ops::i64_store(vm, 0, l262, 8u32, l261)?;
            l263 = l262;
            l264 = 99i64;
            l265 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l266 = s_i32_0;
            ops::i64_store(vm, 0, l266, 0u32, l264)?;
            ops::i64_store(vm, 0, l266, 8u32, l265)?;
            l267 = l266;
            l268 = 117i64;
            l269 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l270 = s_i32_0;
            ops::i64_store(vm, 0, l270, 0u32, l268)?;
            ops::i64_store(vm, 0, l270, 8u32, l269)?;
            l271 = l270;
            l272 = 114i64;
            l273 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l274 = s_i32_0;
            ops::i64_store(vm, 0, l274, 0u32, l272)?;
            ops::i64_store(vm, 0, l274, 8u32, l273)?;
            l275 = l274;
            l276 = 115i64;
            l277 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l278 = s_i32_0;
            ops::i64_store(vm, 0, l278, 0u32, l276)?;
            ops::i64_store(vm, 0, l278, 8u32, l277)?;
            l279 = l278;
            l280 = 105i64;
            l281 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l282 = s_i32_0;
            ops::i64_store(vm, 0, l282, 0u32, l280)?;
            ops::i64_store(vm, 0, l282, 8u32, l281)?;
            l283 = l282;
            vm.deduct_1(host)?;
            l284 = 118i64;
            l285 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l286 = s_i32_0;
            ops::i64_store(vm, 0, l286, 0u32, l284)?;
            ops::i64_store(vm, 0, l286, 8u32, l285)?;
            l287 = l286;
            l288 = 101i64;
            l289 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l290 = s_i32_0;
            ops::i64_store(vm, 0, l290, 0u32, l288)?;
            ops::i64_store(vm, 0, l290, 8u32, l289)?;
            l291 = l290;
            l292 = 32i64;
            l293 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l294 = s_i32_0;
            ops::i64_store(vm, 0, l294, 0u32, l292)?;
            ops::i64_store(vm, 0, l294, 8u32, l293)?;
            l295 = l294;
            l296 = 114i64;
            l297 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l298 = s_i32_0;
            ops::i64_store(vm, 0, l298, 0u32, l296)?;
            ops::i64_store(vm, 0, l298, 8u32, l297)?;
            l299 = l298;
            l300 = 101i64;
            l301 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l302 = s_i32_0;
            ops::i64_store(vm, 0, l302, 0u32, l300)?;
            ops::i64_store(vm, 0, l302, 8u32, l301)?;
            l303 = l302;
            l304 = 102i64;
            l305 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l306 = s_i32_0;
            ops::i64_store(vm, 0, l306, 0u32, l304)?;
            ops::i64_store(vm, 0, l306, 8u32, l305)?;
            l307 = l306;
            l308 = 101i64;
            l309 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l310 = s_i32_0;
            ops::i64_store(vm, 0, l310, 0u32, l308)?;
            ops::i64_store(vm, 0, l310, 8u32, l309)?;
            l311 = l310;
            l312 = 114i64;
            l313 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l314 = s_i32_0;
            ops::i64_store(vm, 0, l314, 0u32, l312)?;
            ops::i64_store(vm, 0, l314, 8u32, l313)?;
            l315 = l314;
            l316 = 101i64;
            l317 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l318 = s_i32_0;
            ops::i64_store(vm, 0, l318, 0u32, l316)?;
            ops::i64_store(vm, 0, l318, 8u32, l317)?;
            l319 = l318;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 112i32, host)?;
            l320 = s_i32_0;
            ops::i32_store(vm, 0, l320, 0u32, ops::i32_add(l320, 16i32))?;
            ops::i32_store(vm, 0, l320, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l320, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l320, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l320, 16u32, l227)?;
            ops::i32_store(vm, 0, l320, 20u32, l231)?;
            ops::i32_store(vm, 0, l320, 24u32, l235)?;
            ops::i32_store(vm, 0, l320, 28u32, l239)?;
            ops::i32_store(vm, 0, l320, 32u32, l243)?;
            ops::i32_store(vm, 0, l320, 36u32, l247)?;
            ops::i32_store(vm, 0, l320, 40u32, l251)?;
            ops::i32_store(vm, 0, l320, 44u32, l255)?;
            ops::i32_store(vm, 0, l320, 48u32, l259)?;
            ops::i32_store(vm, 0, l320, 52u32, l263)?;
            ops::i32_store(vm, 0, l320, 56u32, l267)?;
            ops::i32_store(vm, 0, l320, 60u32, l271)?;
            ops::i32_store(vm, 0, l320, 64u32, l275)?;
            ops::i32_store(vm, 0, l320, 68u32, l279)?;
            ops::i32_store(vm, 0, l320, 72u32, l283)?;
            ops::i32_store(vm, 0, l320, 76u32, l287)?;
            ops::i32_store(vm, 0, l320, 80u32, l291)?;
            ops::i32_store(vm, 0, l320, 84u32, l295)?;
            ops::i32_store(vm, 0, l320, 88u32, l299)?;
            ops::i32_store(vm, 0, l320, 92u32, l303)?;
            ops::i32_store(vm, 0, l320, 96u32, l307)?;
            ops::i32_store(vm, 0, l320, 100u32, l311)?;
            ops::i32_store(vm, 0, l320, 104u32, l315)?;
            ops::i32_store(vm, 0, l320, 108u32, l319)?;
            l321 = 110i64;
            l322 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l323 = s_i32_1;
            ops::i64_store(vm, 0, l323, 0u32, l321)?;
            ops::i64_store(vm, 0, l323, 8u32, l322)?;
            l324 = l323;
            l325 = 99i64;
            l326 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l327 = s_i32_1;
            ops::i64_store(vm, 0, l327, 0u32, l325)?;
            ops::i64_store(vm, 0, l327, 8u32, l326)?;
            l328 = l327;
            l329 = 101i64;
            vm.deduct_1(host)?;
            l330 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l331 = s_i32_1;
            ops::i64_store(vm, 0, l331, 0u32, l329)?;
            ops::i64_store(vm, 0, l331, 8u32, l330)?;
            l332 = l331;
            l333 = 115i64;
            l334 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l335 = s_i32_1;
            ops::i64_store(vm, 0, l335, 0u32, l333)?;
            ops::i64_store(vm, 0, l335, 8u32, l334)?;
            l336 = l335;
            l337 = 32i64;
            l338 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l339 = s_i32_1;
            ops::i64_store(vm, 0, l339, 0u32, l337)?;
            ops::i64_store(vm, 0, l339, 8u32, l338)?;
            l340 = l339;
            l341 = 105i64;
            l342 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l343 = s_i32_1;
            ops::i64_store(vm, 0, l343, 0u32, l341)?;
            ops::i64_store(vm, 0, l343, 8u32, l342)?;
            l344 = l343;
            l345 = 110i64;
            l346 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l347 = s_i32_1;
            ops::i64_store(vm, 0, l347, 0u32, l345)?;
            ops::i64_store(vm, 0, l347, 8u32, l346)?;
            l348 = l347;
            l349 = 32i64;
            l350 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l351 = s_i32_1;
            ops::i64_store(vm, 0, l351, 0u32, l349)?;
            ops::i64_store(vm, 0, l351, 8u32, l350)?;
            l352 = l351;
            l353 = 39i64;
            l354 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l355 = s_i32_1;
            ops::i64_store(vm, 0, l355, 0u32, l353)?;
            ops::i64_store(vm, 0, l355, 8u32, l354)?;
            l356 = l355;
            l357 = 108i64;
            l358 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l359 = s_i32_1;
            ops::i64_store(vm, 0, l359, 0u32, l357)?;
            ops::i64_store(vm, 0, l359, 8u32, l358)?;
            l360 = l359;
            l361 = 47i64;
            l362 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l363 = s_i32_1;
            ops::i64_store(vm, 0, l363, 0u32, l361)?;
            ops::i64_store(vm, 0, l363, 8u32, l362)?;
            l364 = l363;
            l365 = 46i64;
            l366 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l367 = s_i32_1;
            ops::i64_store(vm, 0, l367, 0u32, l365)?;
            ops::i64_store(vm, 0, l367, 8u32, l366)?;
            l368 = l367;
            l369 = 46i64;
            l370 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l371 = s_i32_1;
            ops::i64_store(vm, 0, l371, 0u32, l369)?;
            ops::i64_store(vm, 0, l371, 8u32, l370)?;
            l372 = l371;
            l373 = 46i64;
            l374 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l375 = s_i32_1;
            ops::i64_store(vm, 0, l375, 0u32, l373)?;
            ops::i64_store(vm, 0, l375, 8u32, l374)?;
            l376 = l375;
            l377 = 39i64;
            l378 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l379 = s_i32_1;
            ops::i64_store(vm, 0, l379, 0u32, l377)?;
            ops::i64_store(vm, 0, l379, 8u32, l378)?;
            l380 = l379;
            l381 = 41i64;
            l382 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l383 = s_i32_1;
            ops::i64_store(vm, 0, l383, 0u32, l381)?;
            ops::i64_store(vm, 0, l383, 8u32, l382)?;
            l384 = l383;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 80i32, host)?;
            l385 = s_i32_1;
            ops::i32_store(vm, 0, l385, 0u32, ops::i32_add(l385, 16i32))?;
            ops::i32_store(vm, 0, l385, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l385, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l385, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l385, 16u32, l324)?;
            ops::i32_store(vm, 0, l385, 20u32, l328)?;
            ops::i32_store(vm, 0, l385, 24u32, l332)?;
            ops::i32_store(vm, 0, l385, 28u32, l336)?;
            ops::i32_store(vm, 0, l385, 32u32, l340)?;
            ops::i32_store(vm, 0, l385, 36u32, l344)?;
            ops::i32_store(vm, 0, l385, 40u32, l348)?;
            ops::i32_store(vm, 0, l385, 44u32, l352)?;
            ops::i32_store(vm, 0, l385, 48u32, l356)?;
            ops::i32_store(vm, 0, l385, 52u32, l360)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l385, 56u32, l364)?;
            ops::i32_store(vm, 0, l385, 60u32, l368)?;
            ops::i32_store(vm, 0, l385, 64u32, l372)?;
            ops::i32_store(vm, 0, l385, 68u32, l376)?;
            ops::i32_store(vm, 0, l385, 72u32, l380)?;
            ops::i32_store(vm, 0, l385, 76u32, l384)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l320, l385, host)?;
            l386 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l387 = s_i32_0;
            ops::i32_store(vm, 0, l387, 0u32, ops::i32_add(l387, 16i32))?;
            ops::i32_store(vm, 0, l387, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l387, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l387, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l387, 16u32, l205)?;
            ops::i32_store(vm, 0, l387, 20u32, l223)?;
            ops::i32_store(vm, 0, l387, 24u32, l386)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l387, host)?;
            l388 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l389 = s_i32_0;
            ops::i32_store8(vm, 0, l389, 0u32, l18)?;
            ops::i32_store(vm, 0, l389, 4u32, l388)?;
            l390 = l389;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l391 = s_i32_0;
            ops::i32_store(vm, 0, l391, 0u32, l17)?;
            ops::i32_store(vm, 0, l391, 4u32, l390)?;
            l392 = l391;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l392);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l2, l0, 1i32, host)?;
    l393 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    l394 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l395 = s_i32_1;
    ops::i32_store(vm, 0, l395, 0u32, ops::i32_add(l395, 16i32))?;
    ops::i32_store(vm, 0, l395, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l395, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l395, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l395, 16u32, l394)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l395, host)?;
    l396 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l0, l1, host)?;
    l397 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l397, 0u32)?;
    l398 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l397, 4u32)?;
    l399 = s_i32_0;
    l400 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l400, l399) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l398, ops::i32_mul(l400, 4i32)), 0u32)?;
            l401 = s_i32_0;
            'blk_5: {
                vm.enter_call()?;
                let __call_res = Self::f_f28554c1cc1e(vm, dispatch, g_map, c_map, l401, l1, l393, l396, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l402 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l402, 0u32)?;
                l393 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l402, 4u32)?;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l403 = l402;
                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                        return Ok(l403);
                    } else {
                    }
                }
            }
            l400 = ops::i32_add(l400, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l393, l0, 2i32, host)?;
    l404 = s_i32_0;
    l405 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l406 = s_i32_0;
    ops::i32_store(vm, 0, l406, 0u32, ops::i32_add(l406, 16i32))?;
    ops::i32_store(vm, 0, l406, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l406, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l406, 12u32, 1i32)?;
    l407 = l406;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l408 = s_i32_0;
    ops::i32_store8(vm, 0, l408, 0u32, l405)?;
    ops::i32_store(vm, 0, l408, 4u32, l407)?;
    l409 = l408;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l410 = s_i32_0;
    ops::i32_store(vm, 0, l410, 0u32, l404)?;
    ops::i32_store(vm, 0, l410, 4u32, l409)?;
    l411 = l410;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l411);
    }

    #[inline(never)]
    pub fn f_5f89603fe310(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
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
                s_i32_1 = ops::i32_load(vm, 0, l7, 0u32)?;
                l8 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                l9 = s_i32_1;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                l10 = s_i32_1;
                ops::i32_store(vm, 0, l10, 0u32, l8)?;
                ops::i32_store(vm, 0, l10, 4u32, l9)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l10, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l13 = s_i32_0;
    l14 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l14, l13) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
            l15 = s_i32_0;
            'blk_6: {
                s_i32_1 = ops::i32_load(vm, 0, l15, 0u32)?;
                l16 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                l17 = s_i32_1;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                l18 = s_i32_1;
                ops::i32_store(vm, 0, l18, 0u32, l16)?;
                ops::i32_store(vm, 0, l18, 4u32, l17)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l18, host)?;
            }
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    l21 = s_i32_0;
    l22 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l22, l21) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l20, ops::i32_mul(l22, 4i32)), 0u32)?;
            l23 = s_i32_0;
            'blk_9: {
                s_i32_1 = ops::i32_load(vm, 0, l23, 0u32)?;
                l24 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                l25 = s_i32_1;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                l26 = s_i32_1;
                ops::i32_store(vm, 0, l26, 0u32, l24)?;
                ops::i32_store(vm, 0, l26, 4u32, l25)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l26, host)?;
            }
            l22 = ops::i32_add(l22, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l29 = s_i32_0;
    l30 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l30, l29) != 0 {
                break 'blk_10;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
            l31 = s_i32_0;
            'blk_12: {
                s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
                l32 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l31, 4u32)?;
                l33 = s_i32_1;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                l34 = s_i32_1;
                ops::i32_store(vm, 0, l34, 0u32, l32)?;
                ops::i32_store(vm, 0, l34, 4u32, l33)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l34, host)?;
            }
            l30 = ops::i32_add(l30, 1i32);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    l35 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
    l39 = s_i32_0;
    l40 = 0i32;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l40, l39) != 0 {
                break 'blk_13;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l38, ops::i32_mul(l40, 4i32)), 0u32)?;
            l41 = s_i32_0;
            'blk_15: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l35, l41, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 0i32, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l42 = s_i32_3;
                        ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                        ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l41, l0, l35, l42, host)?;
                        l43 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                        l35 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                        l44 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                        'blk_17: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                                l45 = s_i32_0;
                                l46 = 1i32;
                                l47 = l45;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                l48 = s_i32_0;
                                ops::i32_store(vm, 0, l48, 0u32, l46)?;
                                ops::i32_store(vm, 0, l48, 4u32, l47)?;
                                l49 = l48;
                                vm.set_mapped_i32(g_map, 0usize, l1)?;
                                return Ok(l49);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l40 = ops::i32_add(l40, 1i32);
            continue 'blk_14;
            break 'blk_14;
        }
    }
    l50 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l51 = s_i32_0;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    l52 = l51;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l53 = s_i32_0;
    ops::i32_store(vm, 0, l53, 0u32, l50)?;
    ops::i32_store(vm, 0, l53, 4u32, l52)?;
    l54 = l53;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_88f3cf050fdc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i64 = 0i64;
    let mut l189: i64 = 0i64;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i64 = 0i64;
    let mut l193: i64 = 0i64;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i64 = 0i64;
    let mut l197: i64 = 0i64;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i64 = 0i64;
    let mut l213: i64 = 0i64;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i64 = 0i64;
    let mut l221: i64 = 0i64;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i64 = 0i64;
    let mut l233: i64 = 0i64;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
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
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l0, host)?;
    l8 = s_i32_0;
    l9 = 1i32;
    l10 = 39i64;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    l14 = 112i64;
    l15 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    l18 = 117i64;
    l19 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    l22 = 98i64;
    l23 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    l25 = l24;
    l26 = 32i64;
    l27 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    l29 = l28;
    l30 = 100i64;
    l31 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i64_store(vm, 0, l32, 0u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    l33 = l32;
    l34 = 99i64;
    l35 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l36 = s_i32_0;
    ops::i64_store(vm, 0, l36, 0u32, l34)?;
    ops::i64_store(vm, 0, l36, 8u32, l35)?;
    l37 = l36;
    l38 = 47i64;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 48i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l42, 16u32, l13)?;
    ops::i32_store(vm, 0, l42, 20u32, l17)?;
    ops::i32_store(vm, 0, l42, 24u32, l21)?;
    ops::i32_store(vm, 0, l42, 28u32, l25)?;
    ops::i32_store(vm, 0, l42, 32u32, l29)?;
    ops::i32_store(vm, 0, l42, 36u32, l33)?;
    ops::i32_store(vm, 0, l42, 40u32, l37)?;
    ops::i32_store(vm, 0, l42, 44u32, l41)?;
    l43 = l42;
    l44 = l8;
    l45 = 39i64;
    l46 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    l48 = l47;
    l49 = 32i64;
    l50 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l51 = s_i32_0;
    ops::i64_store(vm, 0, l51, 0u32, l49)?;
    ops::i64_store(vm, 0, l51, 8u32, l50)?;
    l52 = l51;
    l53 = 97i64;
    l54 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l55 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    l56 = l55;
    l57 = 116i64;
    l58 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    l60 = l59;
    l61 = 32i64;
    l62 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l63 = s_i32_0;
    ops::i64_store(vm, 0, l63, 0u32, l61)?;
    ops::i64_store(vm, 0, l63, 8u32, l62)?;
    l64 = l63;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
    ops::i32_store(vm, 0, l65, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l65, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l65, 16u32, l48)?;
    ops::i32_store(vm, 0, l65, 20u32, l52)?;
    ops::i32_store(vm, 0, l65, 24u32, l56)?;
    ops::i32_store(vm, 0, l65, 28u32, l60)?;
    ops::i32_store(vm, 0, l65, 32u32, l64)?;
    l66 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    l67 = s_i32_0;
    l68 = 32i64;
    l69 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i64_store(vm, 0, l70, 0u32, l68)?;
    ops::i64_store(vm, 0, l70, 8u32, l69)?;
    l71 = l70;
    l72 = 109i64;
    l73 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i64_store(vm, 0, l74, 0u32, l72)?;
    ops::i64_store(vm, 0, l74, 8u32, l73)?;
    l75 = l74;
    l76 = 117i64;
    l77 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i64_store(vm, 0, l78, 0u32, l76)?;
    ops::i64_store(vm, 0, l78, 8u32, l77)?;
    l79 = l78;
    l80 = 115i64;
    l81 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l82 = s_i32_0;
    ops::i64_store(vm, 0, l82, 0u32, l80)?;
    ops::i64_store(vm, 0, l82, 8u32, l81)?;
    l83 = l82;
    l84 = 116i64;
    l85 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l86 = s_i32_0;
    ops::i64_store(vm, 0, l86, 0u32, l84)?;
    ops::i64_store(vm, 0, l86, 8u32, l85)?;
    l87 = l86;
    l88 = 32i64;
    l89 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l90 = s_i32_0;
    ops::i64_store(vm, 0, l90, 0u32, l88)?;
    ops::i64_store(vm, 0, l90, 8u32, l89)?;
    l91 = l90;
    l92 = 114i64;
    l93 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i64_store(vm, 0, l94, 0u32, l92)?;
    ops::i64_store(vm, 0, l94, 8u32, l93)?;
    l95 = l94;
    l96 = 101i64;
    l97 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l98 = s_i32_0;
    ops::i64_store(vm, 0, l98, 0u32, l96)?;
    ops::i64_store(vm, 0, l98, 8u32, l97)?;
    l99 = l98;
    l100 = 102i64;
    l101 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l102 = s_i32_0;
    ops::i64_store(vm, 0, l102, 0u32, l100)?;
    ops::i64_store(vm, 0, l102, 8u32, l101)?;
    l103 = l102;
    l104 = 101i64;
    l105 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l106 = s_i32_0;
    ops::i64_store(vm, 0, l106, 0u32, l104)?;
    ops::i64_store(vm, 0, l106, 8u32, l105)?;
    l107 = l106;
    l108 = 114i64;
    l109 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i64_store(vm, 0, l110, 0u32, l108)?;
    ops::i64_store(vm, 0, l110, 8u32, l109)?;
    l111 = l110;
    l112 = 101i64;
    l113 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l114 = s_i32_0;
    ops::i64_store(vm, 0, l114, 0u32, l112)?;
    ops::i64_store(vm, 0, l114, 8u32, l113)?;
    l115 = l114;
    l116 = 110i64;
    vm.deduct_1(host)?;
    l117 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l118 = s_i32_0;
    ops::i64_store(vm, 0, l118, 0u32, l116)?;
    ops::i64_store(vm, 0, l118, 8u32, l117)?;
    l119 = l118;
    l120 = 99i64;
    l121 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l122 = s_i32_0;
    ops::i64_store(vm, 0, l122, 0u32, l120)?;
    ops::i64_store(vm, 0, l122, 8u32, l121)?;
    l123 = l122;
    l124 = 101i64;
    l125 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l126 = s_i32_0;
    ops::i64_store(vm, 0, l126, 0u32, l124)?;
    ops::i64_store(vm, 0, l126, 8u32, l125)?;
    l127 = l126;
    l128 = 32i64;
    l129 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i64_store(vm, 0, l130, 0u32, l128)?;
    ops::i64_store(vm, 0, l130, 8u32, l129)?;
    l131 = l130;
    l132 = 97i64;
    l133 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l134 = s_i32_0;
    ops::i64_store(vm, 0, l134, 0u32, l132)?;
    ops::i64_store(vm, 0, l134, 8u32, l133)?;
    l135 = l134;
    l136 = 32i64;
    l137 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l138 = s_i32_0;
    ops::i64_store(vm, 0, l138, 0u32, l136)?;
    ops::i64_store(vm, 0, l138, 8u32, l137)?;
    l139 = l138;
    l140 = 67i64;
    l141 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l142 = s_i32_0;
    ops::i64_store(vm, 0, l142, 0u32, l140)?;
    ops::i64_store(vm, 0, l142, 8u32, l141)?;
    l143 = l142;
    l144 = 111i64;
    l145 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l146 = s_i32_0;
    ops::i64_store(vm, 0, l146, 0u32, l144)?;
    ops::i64_store(vm, 0, l146, 8u32, l145)?;
    l147 = l146;
    l148 = 114i64;
    l149 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l150 = s_i32_0;
    ops::i64_store(vm, 0, l150, 0u32, l148)?;
    ops::i64_store(vm, 0, l150, 8u32, l149)?;
    l151 = l150;
    l152 = 101i64;
    l153 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l154 = s_i32_0;
    ops::i64_store(vm, 0, l154, 0u32, l152)?;
    ops::i64_store(vm, 0, l154, 8u32, l153)?;
    l155 = l154;
    l156 = 32i64;
    l157 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l158 = s_i32_0;
    ops::i64_store(vm, 0, l158, 0u32, l156)?;
    ops::i64_store(vm, 0, l158, 8u32, l157)?;
    l159 = l158;
    l160 = 83i64;
    l161 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l162 = s_i32_0;
    ops::i64_store(vm, 0, l162, 0u32, l160)?;
    ops::i64_store(vm, 0, l162, 8u32, l161)?;
    l163 = l162;
    l164 = 104i64;
    l165 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l166 = s_i32_0;
    ops::i64_store(vm, 0, l166, 0u32, l164)?;
    ops::i64_store(vm, 0, l166, 8u32, l165)?;
    l167 = l166;
    l168 = 111i64;
    l169 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l170 = s_i32_0;
    ops::i64_store(vm, 0, l170, 0u32, l168)?;
    ops::i64_store(vm, 0, l170, 8u32, l169)?;
    l171 = l170;
    l172 = 114i64;
    l173 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l174 = s_i32_0;
    ops::i64_store(vm, 0, l174, 0u32, l172)?;
    ops::i64_store(vm, 0, l174, 8u32, l173)?;
    l175 = l174;
    l176 = 116i64;
    l177 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l178 = s_i32_0;
    ops::i64_store(vm, 0, l178, 0u32, l176)?;
    ops::i64_store(vm, 0, l178, 8u32, l177)?;
    l179 = l178;
    l180 = 32i64;
    l181 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l182 = s_i32_0;
    ops::i64_store(vm, 0, l182, 0u32, l180)?;
    ops::i64_store(vm, 0, l182, 8u32, l181)?;
    l183 = l182;
    l184 = 68i64;
    l185 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l186 = s_i32_0;
    ops::i64_store(vm, 0, l186, 0u32, l184)?;
    ops::i64_store(vm, 0, l186, 8u32, l185)?;
    l187 = l186;
    l188 = 99i64;
    l189 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l190 = s_i32_0;
    ops::i64_store(vm, 0, l190, 0u32, l188)?;
    ops::i64_store(vm, 0, l190, 8u32, l189)?;
    l191 = l190;
    l192 = 32i64;
    l193 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l194 = s_i32_0;
    ops::i64_store(vm, 0, l194, 0u32, l192)?;
    ops::i64_store(vm, 0, l194, 8u32, l193)?;
    l195 = l194;
    l196 = 111i64;
    l197 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l198 = s_i32_0;
    ops::i64_store(vm, 0, l198, 0u32, l196)?;
    ops::i64_store(vm, 0, l198, 8u32, l197)?;
    l199 = l198;
    l200 = 114i64;
    l201 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l202 = s_i32_0;
    ops::i64_store(vm, 0, l202, 0u32, l200)?;
    ops::i64_store(vm, 0, l202, 8u32, l201)?;
    l203 = l202;
    l204 = 32i64;
    l205 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l206 = s_i32_0;
    ops::i64_store(vm, 0, l206, 0u32, l204)?;
    ops::i64_store(vm, 0, l206, 8u32, l205)?;
    l207 = l206;
    l208 = 70i64;
    l209 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l210 = s_i32_0;
    ops::i64_store(vm, 0, l210, 0u32, l208)?;
    ops::i64_store(vm, 0, l210, 8u32, l209)?;
    l211 = l210;
    l212 = 111i64;
    l213 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l214 = s_i32_0;
    ops::i64_store(vm, 0, l214, 0u32, l212)?;
    ops::i64_store(vm, 0, l214, 8u32, l213)?;
    l215 = l214;
    l216 = 114i64;
    l217 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l218 = s_i32_0;
    ops::i64_store(vm, 0, l218, 0u32, l216)?;
    ops::i64_store(vm, 0, l218, 8u32, l217)?;
    l219 = l218;
    l220 = 109i64;
    l221 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l222 = s_i32_0;
    ops::i64_store(vm, 0, l222, 0u32, l220)?;
    ops::i64_store(vm, 0, l222, 8u32, l221)?;
    l223 = l222;
    l224 = 97i64;
    l225 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l226 = s_i32_0;
    ops::i64_store(vm, 0, l226, 0u32, l224)?;
    ops::i64_store(vm, 0, l226, 8u32, l225)?;
    l227 = l226;
    l228 = 116i64;
    l229 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l230 = s_i32_0;
    ops::i64_store(vm, 0, l230, 0u32, l228)?;
    ops::i64_store(vm, 0, l230, 8u32, l229)?;
    l231 = l230;
    l232 = 32i64;
    l233 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l234 = s_i32_0;
    ops::i64_store(vm, 0, l234, 0u32, l232)?;
    ops::i64_store(vm, 0, l234, 8u32, l233)?;
    l235 = l234;
    l236 = 68i64;
    l237 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l238 = s_i32_0;
    ops::i64_store(vm, 0, l238, 0u32, l236)?;
    ops::i64_store(vm, 0, l238, 8u32, l237)?;
    l239 = l238;
    l240 = 99i64;
    l241 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l242 = s_i32_0;
    ops::i64_store(vm, 0, l242, 0u32, l240)?;
    ops::i64_store(vm, 0, l242, 8u32, l241)?;
    l243 = l242;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 192i32, host)?;
    l244 = s_i32_0;
    ops::i32_store(vm, 0, l244, 0u32, ops::i32_add(l244, 16i32))?;
    ops::i32_store(vm, 0, l244, 4u32, 44i32)?;
    ops::i32_store(vm, 0, l244, 8u32, 44i32)?;
    ops::i32_store(vm, 0, l244, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l244, 16u32, l71)?;
    ops::i32_store(vm, 0, l244, 20u32, l75)?;
    ops::i32_store(vm, 0, l244, 24u32, l79)?;
    ops::i32_store(vm, 0, l244, 28u32, l83)?;
    ops::i32_store(vm, 0, l244, 32u32, l87)?;
    ops::i32_store(vm, 0, l244, 36u32, l91)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l244, 40u32, l95)?;
    ops::i32_store(vm, 0, l244, 44u32, l99)?;
    ops::i32_store(vm, 0, l244, 48u32, l103)?;
    ops::i32_store(vm, 0, l244, 52u32, l107)?;
    ops::i32_store(vm, 0, l244, 56u32, l111)?;
    ops::i32_store(vm, 0, l244, 60u32, l115)?;
    ops::i32_store(vm, 0, l244, 64u32, l119)?;
    ops::i32_store(vm, 0, l244, 68u32, l123)?;
    ops::i32_store(vm, 0, l244, 72u32, l127)?;
    ops::i32_store(vm, 0, l244, 76u32, l131)?;
    ops::i32_store(vm, 0, l244, 80u32, l135)?;
    ops::i32_store(vm, 0, l244, 84u32, l139)?;
    ops::i32_store(vm, 0, l244, 88u32, l143)?;
    ops::i32_store(vm, 0, l244, 92u32, l147)?;
    ops::i32_store(vm, 0, l244, 96u32, l151)?;
    ops::i32_store(vm, 0, l244, 100u32, l155)?;
    ops::i32_store(vm, 0, l244, 104u32, l159)?;
    ops::i32_store(vm, 0, l244, 108u32, l163)?;
    ops::i32_store(vm, 0, l244, 112u32, l167)?;
    ops::i32_store(vm, 0, l244, 116u32, l171)?;
    ops::i32_store(vm, 0, l244, 120u32, l175)?;
    ops::i32_store(vm, 0, l244, 124u32, l179)?;
    ops::i32_store(vm, 0, l244, 128u32, l183)?;
    ops::i32_store(vm, 0, l244, 132u32, l187)?;
    ops::i32_store(vm, 0, l244, 136u32, l191)?;
    ops::i32_store(vm, 0, l244, 140u32, l195)?;
    ops::i32_store(vm, 0, l244, 144u32, l199)?;
    ops::i32_store(vm, 0, l244, 148u32, l203)?;
    ops::i32_store(vm, 0, l244, 152u32, l207)?;
    ops::i32_store(vm, 0, l244, 156u32, l211)?;
    ops::i32_store(vm, 0, l244, 160u32, l215)?;
    ops::i32_store(vm, 0, l244, 164u32, l219)?;
    ops::i32_store(vm, 0, l244, 168u32, l223)?;
    ops::i32_store(vm, 0, l244, 172u32, l227)?;
    ops::i32_store(vm, 0, l244, 176u32, l231)?;
    ops::i32_store(vm, 0, l244, 180u32, l235)?;
    ops::i32_store(vm, 0, l244, 184u32, l239)?;
    ops::i32_store(vm, 0, l244, 188u32, l243)?;
    l245 = l244;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
    l246 = s_i32_0;
    ops::i32_store(vm, 0, l246, 0u32, ops::i32_add(l246, 16i32))?;
    ops::i32_store(vm, 0, l246, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l246, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l246, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l246, 16u32, l43)?;
    ops::i32_store(vm, 0, l246, 20u32, l44)?;
    ops::i32_store(vm, 0, l246, 24u32, l66)?;
    ops::i32_store(vm, 0, l246, 28u32, l67)?;
    ops::i32_store(vm, 0, l246, 32u32, l245)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l246, host)?;
    l247 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l248 = s_i32_0;
    ops::i32_store(vm, 0, l248, 0u32, l9)?;
    ops::i32_store(vm, 0, l248, 4u32, l247)?;
    l249 = l248;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l249);
    }

    #[inline(never)]
    pub fn f_5113115d5d93(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l3 = 14i32;
            l4 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_1;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            l7 = 0i64;
            l8 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_1;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l14 = s_i32_1;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, l4)?;
            ops::i32_store(vm, 0, l20, 4u32, l6)?;
            ops::i32_store(vm, 0, l20, 8u32, l10)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            l22 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            l25 = 0i64;
            l26 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_1;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            l29 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l32 = s_i32_1;
            ops::i32_store8(vm, 0, l32, 0u32, l29)?;
            ops::i32_store(vm, 0, l32, 4u32, l31)?;
            l33 = l32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l36 = s_i32_1;
            ops::i32_store(vm, 0, l36, 0u32, l33)?;
            ops::i32_store(vm, 0, l36, 4u32, l35)?;
            l37 = l36;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_1;
            ops::i32_store(vm, 0, l38, 0u32, l22)?;
            ops::i32_store(vm, 0, l38, 4u32, l24)?;
            ops::i32_store(vm, 0, l38, 8u32, l28)?;
            ops::i32_store(vm, 0, l38, 12u32, l37)?;
            l39 = l38;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l40 = s_i32_1;
            ops::i32_store(vm, 0, l40, 0u32, l3)?;
            ops::i32_store(vm, 0, l40, 4u32, l21)?;
            ops::i32_store(vm, 0, l40, 8u32, l39)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l40, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
        }
    }
    l41 = s_i32_0;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l41);
    }

    #[inline(never)]
    pub fn f_7445be26c575_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
        let mut l110: i64 = 0i64;
        let mut l111: i64 = 0i64;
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
        let mut l127: i32 = 0i32;
        let mut l128: i64 = 0i64;
        let mut l129: i64 = 0i64;
        let mut l130: i32 = 0i32;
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
        let mut l144: i32 = 0i32;
        let mut l145: i32 = 0i32;
        let mut l146: i32 = 0i32;
        let mut l147: i32 = 0i32;
        let mut l148: i32 = 0i32;
        let mut l149: i32 = 0i32;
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
        let mut l175: i32 = 0i32;
        let mut l176: i32 = 0i32;
        let mut l177: i32 = 0i32;
        let mut l178: i32 = 0i32;
        let mut l179: i32 = 0i32;
        let mut l180: i32 = 0i32;
        let mut l181: i32 = 0i32;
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
        let mut l195: i32 = 0i32;
        let mut l196: i32 = 0i32;
        let mut l197: i32 = 0i32;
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
        let mut l210: i32 = 0i32;
        let mut l211: i32 = 0i32;
        let mut l212: i32 = 0i32;
        let mut l213: i32 = 0i32;
        let mut l214: i32 = 0i32;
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
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        l4 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
        l5 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
        l6 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
        'blk_1: {
            if ops::i32_eq(s_i32_0, 0i32) != 0 {
                l7 = 1i32;
                l8 = l3;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                l9 = s_i32_0;
                ops::i32_store8(vm, 0, l9, 0u32, l7)?;
                ops::i32_store(vm, 0, l9, 4u32, l8)?;
                s_i32_0 = l9;
            } else {
                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                'blk_2: {
                    if ops::i32_eq(s_i32_0, 1i32) != 0 {
                        l10 = 1i32;
                        l11 = l3;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l12 = s_i32_0;
                        ops::i32_store8(vm, 0, l12, 0u32, l10)?;
                        ops::i32_store(vm, 0, l12, 4u32, l11)?;
                        s_i32_0 = l12;
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                        'blk_3: {
                            if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                l13 = 1i32;
                                l14 = l3;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l15 = s_i32_0;
                                ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                                ops::i32_store(vm, 0, l15, 4u32, l14)?;
                                s_i32_0 = l15;
                            } else {
                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                'blk_4: {
                                    if ops::i32_eq(s_i32_0, 3i32) != 0 {
                                        l16 = 1i32;
                                        l17 = l3;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                        l18 = s_i32_0;
                                        ops::i32_store8(vm, 0, l18, 0u32, l16)?;
                                        ops::i32_store(vm, 0, l18, 4u32, l17)?;
                                        s_i32_0 = l18;
                                    } else {
                                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                        'blk_5: {
                                            if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                                l19 = 1i32;
                                                l20 = l3;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                l21 = s_i32_0;
                                                ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                                                ops::i32_store(vm, 0, l21, 4u32, l20)?;
                                                s_i32_0 = l21;
                                            } else {
                                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                'blk_6: {
                                                    if ops::i32_eq(s_i32_0, 5i32) != 0 {
                                                        l22 = 1i32;
                                                        l23 = l3;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l24 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l24, 0u32, l22)?;
                                                        ops::i32_store(vm, 0, l24, 4u32, l23)?;
                                                        s_i32_0 = l24;
                                                    } else {
                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                        'blk_7: {
                                                            if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                                                l25 = l2;
                                                                l26 = l3;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                l27 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l27, 0u32, l25)?;
                                                                ops::i32_store(vm, 0, l27, 4u32, l26)?;
                                                                s_i32_0 = l27;
                                                            } else {
                                                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                'blk_8: {
                                                                    if ops::i32_eq(s_i32_0, 7i32) != 0 {
                                                                        l28 = l2;
                                                                        l29 = l3;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                        l30 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l30, 0u32, l28)?;
                                                                        ops::i32_store(vm, 0, l30, 4u32, l29)?;
                                                                        s_i32_0 = l30;
                                                                    } else {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                        'blk_9: {
                                                                            if ops::i32_eq(s_i32_0, 8i32) != 0 {
                                                                                l31 = l2;
                                                                                l32 = l3;
                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                l33 = s_i32_0;
                                                                                ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                                                                                ops::i32_store(vm, 0, l33, 4u32, l32)?;
                                                                                s_i32_0 = l33;
                                                                            } else {
                                                                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                'blk_10: {
                                                                                    if ops::i32_eq(s_i32_0, 9i32) != 0 {
                                                                                        l34 = l2;
                                                                                        l35 = l3;
                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                        l36 = s_i32_0;
                                                                                        ops::i32_store8(vm, 0, l36, 0u32, l34)?;
                                                                                        ops::i32_store(vm, 0, l36, 4u32, l35)?;
                                                                                        s_i32_0 = l36;
                                                                                    } else {
                                                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                        'blk_11: {
                                                                                            if ops::i32_eq(s_i32_0, 10i32) != 0 {
                                                                                                l37 = l2;
                                                                                                l38 = l3;
                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                l39 = s_i32_0;
                                                                                                ops::i32_store8(vm, 0, l39, 0u32, l37)?;
                                                                                                ops::i32_store(vm, 0, l39, 4u32, l38)?;
                                                                                                s_i32_0 = l39;
                                                                                            } else {
                                                                                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                'blk_12: {
                                                                                                    if ops::i32_eq(s_i32_0, 11i32) != 0 {
                                                                                                        l40 = l2;
                                                                                                        l41 = l3;
                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                        l42 = s_i32_0;
                                                                                                        ops::i32_store8(vm, 0, l42, 0u32, l40)?;
                                                                                                        ops::i32_store(vm, 0, l42, 4u32, l41)?;
                                                                                                        s_i32_0 = l42;
                                                                                                    } else {
                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                        'blk_13: {
                                                                                                            if ops::i32_eq(s_i32_0, 12i32) != 0 {
                                                                                                                l43 = l2;
                                                                                                                l44 = l3;
                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                l45 = s_i32_0;
                                                                                                                ops::i32_store8(vm, 0, l45, 0u32, l43)?;
                                                                                                                ops::i32_store(vm, 0, l45, 4u32, l44)?;
                                                                                                                s_i32_0 = l45;
                                                                                                            } else {
                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                'blk_14: {
                                                                                                                    if ops::i32_eq(s_i32_0, 15i32) != 0 {
                                                                                                                        l46 = l2;
                                                                                                                        l47 = l3;
                                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                        l48 = s_i32_0;
                                                                                                                        ops::i32_store8(vm, 0, l48, 0u32, l46)?;
                                                                                                                        ops::i32_store(vm, 0, l48, 4u32, l47)?;
                                                                                                                        s_i32_0 = l48;
                                                                                                                    } else {
                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                        'blk_15: {
                                                                                                                            if ops::i32_eq(s_i32_0, 13i32) != 0 {
                                                                                                                                l49 = 0i32;
                                                                                                                                l50 = l3;
                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                l51 = s_i32_0;
                                                                                                                                ops::i32_store8(vm, 0, l51, 0u32, l49)?;
                                                                                                                                ops::i32_store(vm, 0, l51, 4u32, l50)?;
                                                                                                                                s_i32_0 = l51;
                                                                                                                            } else {
                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                                'blk_16: {
                                                                                                                                    if ops::i32_eq(s_i32_0, 14i32) != 0 {
                                                                                                                                        l52 = 0i32;
                                                                                                                                        l53 = l3;
                                                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                        l54 = s_i32_0;
                                                                                                                                        ops::i32_store8(vm, 0, l54, 0u32, l52)?;
                                                                                                                                        ops::i32_store(vm, 0, l54, 4u32, l53)?;
                                                                                                                                        s_i32_0 = l54;
                                                                                                                                    } else {
                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                                        'blk_17: {
                                                                                                                                            if ops::i32_eq(s_i32_0, 16i32) != 0 {
                                                                                                                                                l55 = 0i32;
                                                                                                                                                l56 = l3;
                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                l57 = s_i32_0;
                                                                                                                                                ops::i32_store8(vm, 0, l57, 0u32, l55)?;
                                                                                                                                                ops::i32_store(vm, 0, l57, 4u32, l56)?;
                                                                                                                                                s_i32_0 = l57;
                                                                                                                                            } else {
                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                                                'blk_18: {
                                                                                                                                                    if ops::i32_eq(s_i32_0, 17i32) != 0 {
                                                                                                                                                        l58 = 0i32;
                                                                                                                                                        l59 = l3;
                                                                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                        l60 = s_i32_0;
                                                                                                                                                        ops::i32_store8(vm, 0, l60, 0u32, l58)?;
                                                                                                                                                        ops::i32_store(vm, 0, l60, 4u32, l59)?;
                                                                                                                                                        s_i32_0 = l60;
                                                                                                                                                    } else {
                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                                                        'blk_19: {
                                                                                                                                                            if ops::i32_eq(s_i32_0, 19i32) != 0 {
                                                                                                                                                                l61 = 0i32;
                                                                                                                                                                l62 = l3;
                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                l63 = s_i32_0;
                                                                                                                                                                ops::i32_store8(vm, 0, l63, 0u32, l61)?;
                                                                                                                                                                ops::i32_store(vm, 0, l63, 4u32, l62)?;
                                                                                                                                                                s_i32_0 = l63;
                                                                                                                                                            } else {
                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                                                                'blk_20: {
                                                                                                                                                                    if ops::i32_eq(s_i32_0, 18i32) != 0 {
                                                                                                                                                                        l64 = l3;
                                                                                                                                                                        l65 = l5;
                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l65, 0u32)?;
                                                                                                                                                                        l66 = s_i32_0;
                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l65, 4u32)?;
                                                                                                                                                                        l67 = s_i32_0;
                                                                                                                                                                        l68 = 0i32;
                                                                                                                                                                        'blk_21: {
                                                                                                                                                                            'blk_22: loop {
                                                                                                                                                                                vm.deduct_1(host)?;
                                                                                                                                                                                if ops::i32_ge_u(l68, l67) != 0 {
                                                                                                                                                                                    break 'blk_21;
                                                                                                                                                                                }
                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l66, ops::i32_mul(l68, 4i32)), 0u32)?;
                                                                                                                                                                                l69 = s_i32_0;
                                                                                                                                                                                'blk_23: {
                                                                                                                                                                                    vm.enter_call()?;
                                                                                                                                                                                    let __call_res = Self::f_7445be26c575(vm, dispatch, g_map, c_map, l69, l1, l2, l64, host);
                                                                                                                                                                                    vm.exit_call();
                                                                                                                                                                                    s_i32_0 = __call_res?;
                                                                                                                                                                                    l70 = s_i32_0;
                                                                                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
                                                                                                                                                                                    l64 = s_i32_0;
                                                                                                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                                                                                                                                                                                    'blk_24: {
                                                                                                                                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                                                                                                            l71 = 0i32;
                                                                                                                                                                                            l72 = l64;
                                                                                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                            l73 = s_i32_0;
                                                                                                                                                                                            ops::i32_store8(vm, 0, l73, 0u32, l71)?;
                                                                                                                                                                                            ops::i32_store(vm, 0, l73, 4u32, l72)?;
                                                                                                                                                                                            l74 = l73;
                                                                                                                                                                                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l74));
                                                                                                                                                                                        } else {
                                                                                                                                                                                        }
                                                                                                                                                                                    }
                                                                                                                                                                                }
                                                                                                                                                                                l68 = ops::i32_add(l68, 1i32);
                                                                                                                                                                                continue 'blk_22;
                                                                                                                                                                                break 'blk_22;
                                                                                                                                                                            }
                                                                                                                                                                        }
                                                                                                                                                                        l75 = 1i32;
                                                                                                                                                                        l76 = l64;
                                                                                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                        l77 = s_i32_0;
                                                                                                                                                                        ops::i32_store8(vm, 0, l77, 0u32, l75)?;
                                                                                                                                                                        ops::i32_store(vm, 0, l77, 4u32, l76)?;
                                                                                                                                                                        s_i32_0 = l77;
                                                                                                                                                                    } else {
                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                                                                        'blk_25: {
                                                                                                                                                                            if ops::i32_eq(s_i32_0, 20i32) != 0 {
                                                                                                                                                                                'blk_26: {
                                                                                                                                                                                    if ops::i32_eqz(l2) != 0 {
                                                                                                                                                                                        l78 = 0i32;
                                                                                                                                                                                        l79 = l3;
                                                                                                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                        l80 = s_i32_0;
                                                                                                                                                                                        ops::i32_store8(vm, 0, l80, 0u32, l78)?;
                                                                                                                                                                                        ops::i32_store(vm, 0, l80, 4u32, l79)?;
                                                                                                                                                                                        l81 = l80;
                                                                                                                                                                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l81));
                                                                                                                                                                                    } else {
                                                                                                                                                                                    }
                                                                                                                                                                                }
                                                                                                                                                                                l82 = l3;
                                                                                                                                                                                l83 = l5;
                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l83, 0u32)?;
                                                                                                                                                                                l84 = s_i32_0;
                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
                                                                                                                                                                                l85 = s_i32_0;
                                                                                                                                                                                l86 = 0i32;
                                                                                                                                                                                'blk_27: {
                                                                                                                                                                                    'blk_28: loop {
                                                                                                                                                                                        vm.deduct_1(host)?;
                                                                                                                                                                                        if ops::i32_ge_u(l86, l85) != 0 {
                                                                                                                                                                                            break 'blk_27;
                                                                                                                                                                                        }
                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l84, ops::i32_mul(l86, 4i32)), 0u32)?;
                                                                                                                                                                                        l87 = s_i32_0;
                                                                                                                                                                                        'blk_29: {
                                                                                                                                                                                            vm.enter_call()?;
                                                                                                                                                                                            let __call_res = Self::f_7445be26c575(vm, dispatch, g_map, c_map, l87, l1, l2, l82, host);
                                                                                                                                                                                            vm.exit_call();
                                                                                                                                                                                            s_i32_0 = __call_res?;
                                                                                                                                                                                            l88 = s_i32_0;
                                                                                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
                                                                                                                                                                                            l82 = s_i32_0;
                                                                                                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
                                                                                                                                                                                            'blk_30: {
                                                                                                                                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                                                                                                                    l89 = 0i32;
                                                                                                                                                                                                    l90 = l82;
                                                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                    l91 = s_i32_0;
                                                                                                                                                                                                    ops::i32_store8(vm, 0, l91, 0u32, l89)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l91, 4u32, l90)?;
                                                                                                                                                                                                    l92 = l91;
                                                                                                                                                                                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l92));
                                                                                                                                                                                                } else {
                                                                                                                                                                                                }
                                                                                                                                                                                            }
                                                                                                                                                                                        }
                                                                                                                                                                                        l86 = ops::i32_add(l86, 1i32);
                                                                                                                                                                                        continue 'blk_28;
                                                                                                                                                                                        break 'blk_28;
                                                                                                                                                                                    }
                                                                                                                                                                                }
                                                                                                                                                                                l93 = 1i32;
                                                                                                                                                                                l94 = l82;
                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                l95 = s_i32_0;
                                                                                                                                                                                ops::i32_store8(vm, 0, l95, 0u32, l93)?;
                                                                                                                                                                                ops::i32_store(vm, 0, l95, 4u32, l94)?;
                                                                                                                                                                                s_i32_0 = l95;
                                                                                                                                                                            } else {
                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                                                                                'blk_31: {
                                                                                                                                                                                    if ops::i32_eq(s_i32_0, 21i32) != 0 {
                                                                                                                                                                                        'blk_32: {
                                                                                                                                                                                            if ops::i32_eqz(l2) != 0 {
                                                                                                                                                                                                l96 = 0i32;
                                                                                                                                                                                                l97 = l3;
                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                l98 = s_i32_0;
                                                                                                                                                                                                ops::i32_store8(vm, 0, l98, 0u32, l96)?;
                                                                                                                                                                                                ops::i32_store(vm, 0, l98, 4u32, l97)?;
                                                                                                                                                                                                l99 = l98;
                                                                                                                                                                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l99));
                                                                                                                                                                                            } else {
                                                                                                                                                                                            }
                                                                                                                                                                                        }
                                                                                                                                                                                        l100 = l3;
                                                                                                                                                                                        l101 = l5;
                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l101, 0u32)?;
                                                                                                                                                                                        l102 = s_i32_0;
                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
                                                                                                                                                                                        l103 = s_i32_0;
                                                                                                                                                                                        l104 = 0i32;
                                                                                                                                                                                        'blk_33: {
                                                                                                                                                                                            'blk_34: loop {
                                                                                                                                                                                                vm.deduct_1(host)?;
                                                                                                                                                                                                if ops::i32_ge_u(l104, l103) != 0 {
                                                                                                                                                                                                    break 'blk_33;
                                                                                                                                                                                                }
                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l102, ops::i32_mul(l104, 4i32)), 0u32)?;
                                                                                                                                                                                                l105 = s_i32_0;
                                                                                                                                                                                                'blk_35: {
                                                                                                                                                                                                    l106 = 13i32;
                                                                                                                                                                                                    l107 = 0i32;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l108 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                                                                                                                                                                                                    l109 = l108;
                                                                                                                                                                                                    l110 = 0i64;
                                                                                                                                                                                                    l111 = 0i64;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l112 = s_i32_1;
                                                                                                                                                                                                    ops::i64_store(vm, 0, l112, 0u32, l110)?;
                                                                                                                                                                                                    ops::i64_store(vm, 0, l112, 8u32, l111)?;
                                                                                                                                                                                                    l113 = l112;
                                                                                                                                                                                                    l114 = 0i32;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l115 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                                                                                                                                                                                                    l116 = l115;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                    l117 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store8(vm, 0, l117, 0u32, l114)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l117, 4u32, l116)?;
                                                                                                                                                                                                    l118 = l117;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l119 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                                                                                                                                                                                                    l120 = l119;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                    l121 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l121, 0u32, l118)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l121, 4u32, l120)?;
                                                                                                                                                                                                    l122 = l121;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l123 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l123, 0u32, l107)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l123, 4u32, l109)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l123, 8u32, l113)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l123, 12u32, l122)?;
                                                                                                                                                                                                    l124 = l123;
                                                                                                                                                                                                    l125 = 0i32;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l126 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                                                                                                                                                                                                    l127 = l126;
                                                                                                                                                                                                    l128 = 0i64;
                                                                                                                                                                                                    l129 = 0i64;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l130 = s_i32_1;
                                                                                                                                                                                                    ops::i64_store(vm, 0, l130, 0u32, l128)?;
                                                                                                                                                                                                    ops::i64_store(vm, 0, l130, 8u32, l129)?;
                                                                                                                                                                                                    l131 = l130;
                                                                                                                                                                                                    l132 = 0i32;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l133 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                                                                                                                                                                                                    l134 = l133;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                    l135 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store8(vm, 0, l135, 0u32, l132)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l135, 4u32, l134)?;
                                                                                                                                                                                                    l136 = l135;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l137 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                                                                                                                                                                                                    l138 = l137;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                    l139 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l139, 0u32, l136)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l139, 4u32, l138)?;
                                                                                                                                                                                                    l140 = l139;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l141 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l141, 0u32, l125)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l141, 4u32, l127)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l141, 8u32, l131)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l141, 12u32, l140)?;
                                                                                                                                                                                                    l142 = l141;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                                                                                                                                                                    l143 = s_i32_1;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l143, 0u32, l106)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l143, 4u32, l124)?;
                                                                                                                                                                                                    vm.deduct_1(host)?;
                                                                                                                                                                                                    ops::i32_store(vm, 0, l143, 8u32, l142)?;
                                                                                                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l143, host)?;
                                                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l105, s_i32_1, host)?;
                                                                                                                                                                                                    'blk_36: {
                                                                                                                                                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                                                                                                                            vm.enter_call()?;
                                                                                                                                                                                                            let __call_res = Self::f_7445be26c575(vm, dispatch, g_map, c_map, l105, l1, l2, l100, host);
                                                                                                                                                                                                            vm.exit_call();
                                                                                                                                                                                                            s_i32_0 = __call_res?;
                                                                                                                                                                                                            l144 = s_i32_0;
                                                                                                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l144, 4u32)?;
                                                                                                                                                                                                            l100 = s_i32_0;
                                                                                                                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l144, 0u32)?;
                                                                                                                                                                                                            'blk_37: {
                                                                                                                                                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                                                                                                                                    l145 = 0i32;
                                                                                                                                                                                                                    l146 = l100;
                                                                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                    l147 = s_i32_0;
                                                                                                                                                                                                                    ops::i32_store8(vm, 0, l147, 0u32, l145)?;
                                                                                                                                                                                                                    ops::i32_store(vm, 0, l147, 4u32, l146)?;
                                                                                                                                                                                                                    l148 = l147;
                                                                                                                                                                                                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l148));
                                                                                                                                                                                                                } else {
                                                                                                                                                                                                                }
                                                                                                                                                                                                            }
                                                                                                                                                                                                        } else {
                                                                                                                                                                                                        }
                                                                                                                                                                                                    }
                                                                                                                                                                                                }
                                                                                                                                                                                                l104 = ops::i32_add(l104, 1i32);
                                                                                                                                                                                                continue 'blk_34;
                                                                                                                                                                                                break 'blk_34;
                                                                                                                                                                                            }
                                                                                                                                                                                        }
                                                                                                                                                                                        l149 = 1i32;
                                                                                                                                                                                        l150 = l100;
                                                                                                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                        l151 = s_i32_0;
                                                                                                                                                                                        ops::i32_store8(vm, 0, l151, 0u32, l149)?;
                                                                                                                                                                                        ops::i32_store(vm, 0, l151, 4u32, l150)?;
                                                                                                                                                                                        s_i32_0 = l151;
                                                                                                                                                                                    } else {
                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                                                                                        'blk_38: {
                                                                                                                                                                                            if ops::i32_eq(s_i32_0, 22i32) != 0 {
                                                                                                                                                                                                l152 = l3;
                                                                                                                                                                                                l153 = l5;
                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l153, 0u32)?;
                                                                                                                                                                                                l154 = s_i32_0;
                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l153, 4u32)?;
                                                                                                                                                                                                l155 = s_i32_0;
                                                                                                                                                                                                l156 = 0i32;
                                                                                                                                                                                                'blk_39: {
                                                                                                                                                                                                    'blk_40: loop {
                                                                                                                                                                                                        vm.deduct_1(host)?;
                                                                                                                                                                                                        if ops::i32_ge_u(l156, l155) != 0 {
                                                                                                                                                                                                            break 'blk_39;
                                                                                                                                                                                                        }
                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l154, ops::i32_mul(l156, 4i32)), 0u32)?;
                                                                                                                                                                                                        l157 = s_i32_0;
                                                                                                                                                                                                        'blk_41: {
                                                                                                                                                                                                            vm.enter_call()?;
                                                                                                                                                                                                            let __call_res = Self::f_7445be26c575(vm, dispatch, g_map, c_map, l157, l1, l2, l152, host);
                                                                                                                                                                                                            vm.exit_call();
                                                                                                                                                                                                            s_i32_0 = __call_res?;
                                                                                                                                                                                                            l158 = s_i32_0;
                                                                                                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l158, 4u32)?;
                                                                                                                                                                                                            l152 = s_i32_0;
                                                                                                                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l158, 0u32)?;
                                                                                                                                                                                                            'blk_42: {
                                                                                                                                                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                                                                                                                                    l159 = 0i32;
                                                                                                                                                                                                                    l160 = l152;
                                                                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                    l161 = s_i32_0;
                                                                                                                                                                                                                    ops::i32_store8(vm, 0, l161, 0u32, l159)?;
                                                                                                                                                                                                                    ops::i32_store(vm, 0, l161, 4u32, l160)?;
                                                                                                                                                                                                                    l162 = l161;
                                                                                                                                                                                                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l162));
                                                                                                                                                                                                                } else {
                                                                                                                                                                                                                }
                                                                                                                                                                                                            }
                                                                                                                                                                                                        }
                                                                                                                                                                                                        l156 = ops::i32_add(l156, 1i32);
                                                                                                                                                                                                        continue 'blk_40;
                                                                                                                                                                                                        break 'blk_40;
                                                                                                                                                                                                    }
                                                                                                                                                                                                }
                                                                                                                                                                                                l163 = 1i32;
                                                                                                                                                                                                l164 = l152;
                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                l165 = s_i32_0;
                                                                                                                                                                                                ops::i32_store8(vm, 0, l165, 0u32, l163)?;
                                                                                                                                                                                                ops::i32_store(vm, 0, l165, 4u32, l164)?;
                                                                                                                                                                                                s_i32_0 = l165;
                                                                                                                                                                                            } else {
                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                                                                                                                                                                                                'blk_43: {
                                                                                                                                                                                                    if ops::i32_eq(s_i32_0, 23i32) != 0 {
                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                                                                                                                                                                                                        l166 = s_i32_0;
                                                                                                                                                                                                        l167 = l166;
                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l167, 0u32)?;
                                                                                                                                                                                                        'blk_44: {
                                                                                                                                                                                                            if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l167, 12u32)?;
                                                                                                                                                                                                                l168 = s_i32_0;
                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l168, host)?;
                                                                                                                                                                                                                'blk_45: {
                                                                                                                                                                                                                    if s_i32_0 != 0 {
                                                                                                                                                                                                                        l169 = 1i32;
                                                                                                                                                                                                                        l170 = l3;
                                                                                                                                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                        l171 = s_i32_0;
                                                                                                                                                                                                                        ops::i32_store8(vm, 0, l171, 0u32, l169)?;
                                                                                                                                                                                                                        ops::i32_store(vm, 0, l171, 4u32, l170)?;
                                                                                                                                                                                                                        l172 = l171;
                                                                                                                                                                                                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l172));
                                                                                                                                                                                                                    } else {
                                                                                                                                                                                                                    }
                                                                                                                                                                                                                }
                                                                                                                                                                                                                l174 = l168;
                                                                                                                                                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                                                                                                                                                                                                l175 = s_i32_1;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l175, 4u32, 1i32)?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l175, 8u32, 1i32)?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l175, 16u32, l174)?;
                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l175, host)?;
                                                                                                                                                                                                                l173 = s_i32_0;
                                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l168, host)?;
                                                                                                                                                                                                                l176 = s_i32_0;
                                                                                                                                                                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l176, 0u32)?;
                                                                                                                                                                                                                'blk_46: {
                                                                                                                                                                                                                    if s_i32_0 != 0 {
                                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l176, 4u32)?;
                                                                                                                                                                                                                        l177 = s_i32_0;
                                                                                                                                                                                                                        'blk_47: {
                                                                                                                                                                                                                            if ops::i32_eqz(l2) != 0 {
                                                                                                                                                                                                                                l178 = 0i32;
                                                                                                                                                                                                                                l179 = l173;
                                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                                l180 = s_i32_0;
                                                                                                                                                                                                                                ops::i32_store8(vm, 0, l180, 0u32, l178)?;
                                                                                                                                                                                                                                ops::i32_store(vm, 0, l180, 4u32, l179)?;
                                                                                                                                                                                                                                l181 = l180;
                                                                                                                                                                                                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l181));
                                                                                                                                                                                                                            } else {
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l177, 8u32)?;
                                                                                                                                                                                                                        l182 = s_i32_0;
                                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l182, 0u32)?;
                                                                                                                                                                                                                        l183 = s_i32_0;
                                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l182, 4u32)?;
                                                                                                                                                                                                                        l184 = s_i32_0;
                                                                                                                                                                                                                        l185 = 0i32;
                                                                                                                                                                                                                        'blk_48: {
                                                                                                                                                                                                                            'blk_49: loop {
                                                                                                                                                                                                                                vm.deduct_1(host)?;
                                                                                                                                                                                                                                if ops::i32_ge_u(l185, l184) != 0 {
                                                                                                                                                                                                                                    break 'blk_48;
                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l183, ops::i32_mul(l185, 4i32)), 0u32)?;
                                                                                                                                                                                                                                l186 = s_i32_0;
                                                                                                                                                                                                                                'blk_50: {
                                                                                                                                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l186, 4u32)?;
                                                                                                                                                                                                                                    vm.enter_call()?;
                                                                                                                                                                                                                                    let __call_res = Self::f_7445be26c575(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l173, host);
                                                                                                                                                                                                                                    vm.exit_call();
                                                                                                                                                                                                                                    s_i32_0 = __call_res?;
                                                                                                                                                                                                                                    l187 = s_i32_0;
                                                                                                                                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l187, 4u32)?;
                                                                                                                                                                                                                                    l173 = s_i32_0;
                                                                                                                                                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l187, 0u32)?;
                                                                                                                                                                                                                                    'blk_51: {
                                                                                                                                                                                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                                                                                                                                                            l188 = 0i32;
                                                                                                                                                                                                                                            l189 = l173;
                                                                                                                                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                                            l190 = s_i32_0;
                                                                                                                                                                                                                                            ops::i32_store8(vm, 0, l190, 0u32, l188)?;
                                                                                                                                                                                                                                            ops::i32_store(vm, 0, l190, 4u32, l189)?;
                                                                                                                                                                                                                                            l191 = l190;
                                                                                                                                                                                                                                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l191));
                                                                                                                                                                                                                                        } else {
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                l185 = ops::i32_add(l185, 1i32);
                                                                                                                                                                                                                                continue 'blk_49;
                                                                                                                                                                                                                                break 'blk_49;
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                        l192 = 1i32;
                                                                                                                                                                                                                        l193 = l173;
                                                                                                                                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                        l194 = s_i32_0;
                                                                                                                                                                                                                        ops::i32_store8(vm, 0, l194, 0u32, l192)?;
                                                                                                                                                                                                                        ops::i32_store(vm, 0, l194, 4u32, l193)?;
                                                                                                                                                                                                                        s_i32_0 = l194;
                                                                                                                                                                                                                    } else {
                                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                                                                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l168, host)?;
                                                                                                                                                                                                                        l195 = s_i32_0;
                                                                                                                                                                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l195, 0u32)?;
                                                                                                                                                                                                                        'blk_52: {
                                                                                                                                                                                                                            if s_i32_0 != 0 {
                                                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l195, 4u32)?;
                                                                                                                                                                                                                                l196 = s_i32_0;
                                                                                                                                                                                                                                l197 = l196;
                                                                                                                                                                                                                                l198 = l1;
                                                                                                                                                                                                                                l199 = l2;
                                                                                                                                                                                                                                l200 = l173;
                                                                                                                                                                                                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                                                let __t0 = l197;
                                                                                                                                                                                                                                let __t1 = l198;
                                                                                                                                                                                                                                let __t2 = l199;
                                                                                                                                                                                                                                let __t3 = l200;
                                                                                                                                                                                                                                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3);
                                                                                                                                                                                                                            } else {
                                                                                                                                                                                                                                l201 = 0i32;
                                                                                                                                                                                                                                l202 = l173;
                                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                                l203 = s_i32_0;
                                                                                                                                                                                                                                ops::i32_store8(vm, 0, l203, 0u32, l201)?;
                                                                                                                                                                                                                                ops::i32_store(vm, 0, l203, 4u32, l202)?;
                                                                                                                                                                                                                                s_i32_0 = l203;
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                    }
                                                                                                                                                                                                                }
                                                                                                                                                                                                            } else {
                                                                                                                                                                                                                l204 = 0i32;
                                                                                                                                                                                                                l205 = l3;
                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                l206 = s_i32_0;
                                                                                                                                                                                                                ops::i32_store8(vm, 0, l206, 0u32, l204)?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l206, 4u32, l205)?;
                                                                                                                                                                                                                s_i32_0 = l206;
                                                                                                                                                                                                            }
                                                                                                                                                                                                        }
                                                                                                                                                                                                    } else {
                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                                                                                                                                                                                                        l207 = s_i32_0;
                                                                                                                                                                                                        'blk_53: {
                                                                                                                                                                                                            if ops::i32_eqz(l2) != 0 {
                                                                                                                                                                                                                l208 = 0i32;
                                                                                                                                                                                                                l209 = l3;
                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                l210 = s_i32_0;
                                                                                                                                                                                                                ops::i32_store8(vm, 0, l210, 0u32, l208)?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l210, 4u32, l209)?;
                                                                                                                                                                                                                l211 = l210;
                                                                                                                                                                                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l211));
                                                                                                                                                                                                            } else {
                                                                                                                                                                                                            }
                                                                                                                                                                                                        }
                                                                                                                                                                                                        l212 = l207;
                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l212, 0u32)?;
                                                                                                                                                                                                        'blk_54: {
                                                                                                                                                                                                            if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l212, 12u32)?;
                                                                                                                                                                                                                l213 = s_i32_0;
                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l213, host)?;
                                                                                                                                                                                                                'blk_55: {
                                                                                                                                                                                                                    if s_i32_0 != 0 {
                                                                                                                                                                                                                        l214 = 1i32;
                                                                                                                                                                                                                        l215 = l3;
                                                                                                                                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                        l216 = s_i32_0;
                                                                                                                                                                                                                        ops::i32_store8(vm, 0, l216, 0u32, l214)?;
                                                                                                                                                                                                                        ops::i32_store(vm, 0, l216, 4u32, l215)?;
                                                                                                                                                                                                                        l217 = l216;
                                                                                                                                                                                                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l217));
                                                                                                                                                                                                                    } else {
                                                                                                                                                                                                                    }
                                                                                                                                                                                                                }
                                                                                                                                                                                                                l218 = l213;
                                                                                                                                                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                                                                                                                                                                                                l219 = s_i32_1;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l219, 0u32, ops::i32_add(l219, 16i32))?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l219, 4u32, 1i32)?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l219, 8u32, 1i32)?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l219, 12u32, 1i32)?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l219, 16u32, l218)?;
                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l219, host)?;
                                                                                                                                                                                                                l220 = s_i32_0;
                                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l213, host)?;
                                                                                                                                                                                                                l221 = s_i32_0;
                                                                                                                                                                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l221, 0u32)?;
                                                                                                                                                                                                                'blk_56: {
                                                                                                                                                                                                                    if s_i32_0 != 0 {
                                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l221, 4u32)?;
                                                                                                                                                                                                                        l222 = s_i32_0;
                                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l222, 12u32)?;
                                                                                                                                                                                                                        l223 = s_i32_0;
                                                                                                                                                                                                                        l224 = l1;
                                                                                                                                                                                                                        l225 = l2;
                                                                                                                                                                                                                        l226 = l220;
                                                                                                                                                                                                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                                        let __t4 = l223;
                                                                                                                                                                                                                        let __t5 = l224;
                                                                                                                                                                                                                        let __t6 = l225;
                                                                                                                                                                                                                        let __t7 = l226;
                                                                                                                                                                                                                        l0 = __t4;
                                                                                                                                                                                                                        l1 = __t5;
                                                                                                                                                                                                                        l2 = __t6;
                                                                                                                                                                                                                        l3 = __t7;
                                                                                                                                                                                                                        continue 'self_tail;
                                                                                                                                                                                                                    } else {
                                                                                                                                                                                                                        s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
                                                                                                                                                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l213, host)?;
                                                                                                                                                                                                                        l227 = s_i32_0;
                                                                                                                                                                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l227, 0u32)?;
                                                                                                                                                                                                                        'blk_57: {
                                                                                                                                                                                                                            if s_i32_0 != 0 {
                                                                                                                                                                                                                                s_i32_0 = ops::i32_load(vm, 0, l227, 4u32)?;
                                                                                                                                                                                                                                l228 = s_i32_0;
                                                                                                                                                                                                                                l229 = l228;
                                                                                                                                                                                                                                l230 = l1;
                                                                                                                                                                                                                                l231 = l2;
                                                                                                                                                                                                                                l232 = l220;
                                                                                                                                                                                                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                                                                                                                                                                                                let __t8 = l229;
                                                                                                                                                                                                                                let __t9 = l230;
                                                                                                                                                                                                                                let __t10 = l231;
                                                                                                                                                                                                                                let __t11 = l232;
                                                                                                                                                                                                                                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 11usize, __t8, __t9, __t10, __t11);
                                                                                                                                                                                                                            } else {
                                                                                                                                                                                                                                l233 = 0i32;
                                                                                                                                                                                                                                l234 = l220;
                                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                                l235 = s_i32_0;
                                                                                                                                                                                                                                ops::i32_store8(vm, 0, l235, 0u32, l233)?;
                                                                                                                                                                                                                                ops::i32_store(vm, 0, l235, 4u32, l234)?;
                                                                                                                                                                                                                                s_i32_0 = l235;
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                    }
                                                                                                                                                                                                                }
                                                                                                                                                                                                            } else {
                                                                                                                                                                                                                l236 = 0i32;
                                                                                                                                                                                                                l237 = l3;
                                                                                                                                                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                                                                                                                                                                l238 = s_i32_0;
                                                                                                                                                                                                                ops::i32_store8(vm, 0, l238, 0u32, l236)?;
                                                                                                                                                                                                                ops::i32_store(vm, 0, l238, 4u32, l237)?;
                                                                                                                                                                                                                s_i32_0 = l238;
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
                            }
                        }
                    }
                }
            }
        }
        l239 = s_i32_0;
        vm.set_mapped_i32(g_map, 0usize, l4)?;
        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l239));
    }
    }

    #[inline(never)]
    pub fn f_7445be26c575(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7445be26c575_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_63b364dc07c1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l3;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 4i32)), 0u32)?;
            l10 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l10, l1, l2, l5, host)?;
                l11 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                l5 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l12 = 0i32;
                        l13 = l5;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l14 = s_i32_0;
                        ops::i32_store8(vm, 0, l14, 0u32, l12)?;
                        ops::i32_store(vm, 0, l14, 4u32, l13)?;
                        l15 = l14;
                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                        return Ok(l15);
                    } else {
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l16 = 1i32;
    l17 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l18 = s_i32_0;
    ops::i32_store8(vm, 0, l18, 0u32, l16)?;
    ops::i32_store(vm, 0, l18, 4u32, l17)?;
    l19 = l18;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_df32ee1cbd67(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l3;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 4i32)), 0u32)?;
            l10 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                l11 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                        l12 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l12, l1, l2, l5, host)?;
                        l13 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                        l5 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                        'blk_5: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l14 = 0i32;
                                l15 = l5;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                l16 = s_i32_0;
                                ops::i32_store8(vm, 0, l16, 0u32, l14)?;
                                ops::i32_store(vm, 0, l16, 4u32, l15)?;
                                l17 = l16;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l17);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l18 = 1i32;
    l19 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l20 = s_i32_0;
    ops::i32_store8(vm, 0, l20, 0u32, l18)?;
    ops::i32_store(vm, 0, l20, 4u32, l19)?;
    l21 = l20;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_e9e410df0d19(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_3;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_e4971aa9c4c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 3i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                    'blk_5: {
                                        if ops::i32_eq(s_i32_0, 5i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                            'blk_6: {
                                                if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                                    'blk_7: {
                                                        if ops::i32_eq(s_i32_0, 7i32) != 0 {
                                                            s_i32_0 = 1i32;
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
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_9df1aaa14273(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 3i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 5i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 7i32) != 0 {
                                    s_i32_0 = 1i32;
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
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_73774d420475(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l24: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l2 = 8i32;
            l3 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_1;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 0i64;
            l7 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            l10 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_1;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            l14 = l13;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l17 = s_i32_1;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store(vm, 0, l17, 4u32, l16)?;
            l18 = l17;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, l3)?;
            ops::i32_store(vm, 0, l19, 4u32, l5)?;
            ops::i32_store(vm, 0, l19, 8u32, l9)?;
            ops::i32_store(vm, 0, l19, 12u32, l18)?;
            l20 = l19;
            l21 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            l24 = 0i64;
            l25 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_1;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            l28 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_1;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l31 = s_i32_1;
            ops::i32_store8(vm, 0, l31, 0u32, l28)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            l32 = l31;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            l34 = l33;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l35 = s_i32_1;
            ops::i32_store(vm, 0, l35, 0u32, l32)?;
            ops::i32_store(vm, 0, l35, 4u32, l34)?;
            l36 = l35;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_1;
            ops::i32_store(vm, 0, l37, 0u32, l21)?;
            ops::i32_store(vm, 0, l37, 4u32, l23)?;
            ops::i32_store(vm, 0, l37, 8u32, l27)?;
            ops::i32_store(vm, 0, l37, 12u32, l36)?;
            l38 = l37;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l39 = s_i32_1;
            ops::i32_store(vm, 0, l39, 0u32, l2)?;
            ops::i32_store(vm, 0, l39, 4u32, l20)?;
            ops::i32_store(vm, 0, l39, 8u32, l38)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l39, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i32_1, host)?;
        }
    }
    l40 = s_i32_0;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l40);
    }

    #[inline(never)]
    pub fn f_c40cb50efd39(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l24: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l2 = 9i32;
            l3 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_1;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 0i64;
            l7 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            l10 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_1;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            l14 = l13;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l17 = s_i32_1;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store(vm, 0, l17, 4u32, l16)?;
            l18 = l17;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, l3)?;
            ops::i32_store(vm, 0, l19, 4u32, l5)?;
            ops::i32_store(vm, 0, l19, 8u32, l9)?;
            ops::i32_store(vm, 0, l19, 12u32, l18)?;
            l20 = l19;
            l21 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            l24 = 0i64;
            l25 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_1;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            l28 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_1;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l31 = s_i32_1;
            ops::i32_store8(vm, 0, l31, 0u32, l28)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            l32 = l31;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            l34 = l33;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l35 = s_i32_1;
            ops::i32_store(vm, 0, l35, 0u32, l32)?;
            ops::i32_store(vm, 0, l35, 4u32, l34)?;
            l36 = l35;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_1;
            ops::i32_store(vm, 0, l37, 0u32, l21)?;
            ops::i32_store(vm, 0, l37, 4u32, l23)?;
            ops::i32_store(vm, 0, l37, 8u32, l27)?;
            ops::i32_store(vm, 0, l37, 12u32, l36)?;
            l38 = l37;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l39 = s_i32_1;
            ops::i32_store(vm, 0, l39, 0u32, l2)?;
            ops::i32_store(vm, 0, l39, 4u32, l20)?;
            ops::i32_store(vm, 0, l39, 8u32, l38)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l39, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i32_1, host)?;
        }
    }
    l40 = s_i32_0;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l40);
    }

    #[inline(never)]
    pub fn f_50b04022db4b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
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
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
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
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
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
    let mut l144: i32 = 0i32;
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
    let mut l169: i64 = 0i64;
    let mut l170: i64 = 0i64;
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
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i64 = 0i64;
    let mut l208: i64 = 0i64;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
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
    let mut l226: i64 = 0i64;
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
    let mut l245: i64 = 0i64;
    let mut l246: i64 = 0i64;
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
    let mut l263: i64 = 0i64;
    let mut l264: i64 = 0i64;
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
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i64 = 0i64;
    let mut l284: i64 = 0i64;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i64 = 0i64;
    let mut l302: i64 = 0i64;
    let mut l303: i32 = 0i32;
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
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    l4 = 18i32;
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    l7 = l6;
    l8 = 0i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    l18 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, l16)?;
    ops::i32_store(vm, 0, l19, 4u32, l18)?;
    l20 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, l5)?;
    ops::i32_store(vm, 0, l21, 4u32, l7)?;
    ops::i32_store(vm, 0, l21, 8u32, l11)?;
    ops::i32_store(vm, 0, l21, 12u32, l20)?;
    l22 = l21;
    l23 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    l25 = l24;
    l26 = 0i64;
    l27 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    l29 = l28;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l34)?;
    ops::i32_store(vm, 0, l37, 4u32, l36)?;
    l38 = l37;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, l23)?;
    ops::i32_store(vm, 0, l39, 4u32, l25)?;
    ops::i32_store(vm, 0, l39, 8u32, l29)?;
    ops::i32_store(vm, 0, l39, 12u32, l38)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, l4)?;
    ops::i32_store(vm, 0, l41, 4u32, l22)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l41, 8u32, l40)?;
    l42 = 10i32;
    l43 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l44 = s_i32_1;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    l45 = l44;
    l46 = 0i64;
    l47 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l48 = s_i32_1;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    l49 = l48;
    l50 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l51 = s_i32_1;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    l52 = l51;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l53 = s_i32_1;
    ops::i32_store8(vm, 0, l53, 0u32, l50)?;
    ops::i32_store(vm, 0, l53, 4u32, l52)?;
    l54 = l53;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l55 = s_i32_1;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    l56 = l55;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l57 = s_i32_1;
    ops::i32_store(vm, 0, l57, 0u32, l54)?;
    ops::i32_store(vm, 0, l57, 4u32, l56)?;
    l58 = l57;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l59 = s_i32_1;
    ops::i32_store(vm, 0, l59, 0u32, l43)?;
    ops::i32_store(vm, 0, l59, 4u32, l45)?;
    ops::i32_store(vm, 0, l59, 8u32, l49)?;
    ops::i32_store(vm, 0, l59, 12u32, l58)?;
    l60 = l59;
    l61 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l62 = s_i32_1;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    l63 = l62;
    l64 = 0i64;
    l65 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l66 = s_i32_1;
    ops::i64_store(vm, 0, l66, 0u32, l64)?;
    ops::i64_store(vm, 0, l66, 8u32, l65)?;
    l67 = l66;
    l68 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l69 = s_i32_1;
    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
    l70 = l69;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l71 = s_i32_1;
    ops::i32_store8(vm, 0, l71, 0u32, l68)?;
    ops::i32_store(vm, 0, l71, 4u32, l70)?;
    l72 = l71;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l73 = s_i32_1;
    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
    l74 = l73;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l75 = s_i32_1;
    ops::i32_store(vm, 0, l75, 0u32, l72)?;
    ops::i32_store(vm, 0, l75, 4u32, l74)?;
    l76 = l75;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l77 = s_i32_1;
    ops::i32_store(vm, 0, l77, 0u32, l61)?;
    ops::i32_store(vm, 0, l77, 4u32, l63)?;
    ops::i32_store(vm, 0, l77, 8u32, l67)?;
    ops::i32_store(vm, 0, l77, 12u32, l76)?;
    l78 = l77;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l79 = s_i32_1;
    ops::i32_store(vm, 0, l79, 0u32, l42)?;
    ops::i32_store(vm, 0, l79, 4u32, l60)?;
    ops::i32_store(vm, 0, l79, 8u32, l78)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l79, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l41, s_i32_1, host)?;
    l80 = s_i32_0;
    l81 = 11i32;
    l82 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l83 = s_i32_0;
    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
    l84 = l83;
    l85 = 0i64;
    l86 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l87 = s_i32_0;
    ops::i64_store(vm, 0, l87, 0u32, l85)?;
    ops::i64_store(vm, 0, l87, 8u32, l86)?;
    l88 = l87;
    l89 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
    l91 = l90;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l92 = s_i32_0;
    ops::i32_store8(vm, 0, l92, 0u32, l89)?;
    ops::i32_store(vm, 0, l92, 4u32, l91)?;
    l93 = l92;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
    l95 = l94;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l96 = s_i32_0;
    ops::i32_store(vm, 0, l96, 0u32, l93)?;
    ops::i32_store(vm, 0, l96, 4u32, l95)?;
    l97 = l96;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l98 = s_i32_0;
    ops::i32_store(vm, 0, l98, 0u32, l82)?;
    ops::i32_store(vm, 0, l98, 4u32, l84)?;
    ops::i32_store(vm, 0, l98, 8u32, l88)?;
    ops::i32_store(vm, 0, l98, 12u32, l97)?;
    l99 = l98;
    l100 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l101 = s_i32_0;
    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
    l102 = l101;
    l103 = 0i64;
    l104 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l105 = s_i32_0;
    ops::i64_store(vm, 0, l105, 0u32, l103)?;
    ops::i64_store(vm, 0, l105, 8u32, l104)?;
    l106 = l105;
    l107 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l108 = s_i32_0;
    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
    l109 = l108;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l110 = s_i32_0;
    ops::i32_store8(vm, 0, l110, 0u32, l107)?;
    ops::i32_store(vm, 0, l110, 4u32, l109)?;
    l111 = l110;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
    l113 = l112;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l114 = s_i32_0;
    ops::i32_store(vm, 0, l114, 0u32, l111)?;
    ops::i32_store(vm, 0, l114, 4u32, l113)?;
    l115 = l114;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l116 = s_i32_0;
    ops::i32_store(vm, 0, l116, 0u32, l100)?;
    ops::i32_store(vm, 0, l116, 4u32, l102)?;
    ops::i32_store(vm, 0, l116, 8u32, l106)?;
    ops::i32_store(vm, 0, l116, 12u32, l115)?;
    l117 = l116;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, l81)?;
    ops::i32_store(vm, 0, l118, 4u32, l99)?;
    ops::i32_store(vm, 0, l118, 8u32, l117)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l118, host)?;
    l119 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l80, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l119, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l119, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l80, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    vm.deduct_1(host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l120 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l120));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l121 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
    'blk_6: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            l122 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l122;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                    l123 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 4i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                            'blk_9: {
                                if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                                    'blk_10: {
                                        if ops::i32_eq(s_i32_0, 8i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                                            'blk_11: {
                                                if ops::i32_eq(s_i32_0, 9i32) != 0 {
                                                    s_i32_0 = 1i32;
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
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                    'blk_12: {
                        if ops::i32_eq(s_i32_0, 3i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                            l124 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                            'blk_13: {
                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                                    'blk_14: {
                                        if ops::i32_eq(s_i32_0, 5i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                                            'blk_15: {
                                                if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                                                    'blk_16: {
                                                        if ops::i32_eq(s_i32_0, 7i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                                                            'blk_17: {
                                                                if ops::i32_eq(s_i32_0, 8i32) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                                                                    'blk_18: {
                                                                        if ops::i32_eq(s_i32_0, 9i32) != 0 {
                                                                            s_i32_0 = 1i32;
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
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                            'blk_19: {
                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                    l125 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                                    'blk_20: {
                                        if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                                            'blk_21: {
                                                if ops::i32_eq(s_i32_0, 8i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                                                    'blk_22: {
                                                        if ops::i32_eq(s_i32_0, 9i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                                    'blk_23: {
                                        if ops::i32_eq(s_i32_0, 5i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                            l126 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l126, 0u32)?;
                                            'blk_24: {
                                                if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l126, 0u32)?;
                                                    'blk_25: {
                                                        if ops::i32_eq(s_i32_0, 7i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l126, 0u32)?;
                                                            'blk_26: {
                                                                if ops::i32_eq(s_i32_0, 8i32) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l126, 0u32)?;
                                                                    'blk_27: {
                                                                        if ops::i32_eq(s_i32_0, 9i32) != 0 {
                                                                            s_i32_0 = 1i32;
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
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                                            'blk_28: {
                                                if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                                    l127 = 8i32;
                                                    l128 = 0i32;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l129 = s_i32_1;
                                                    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                                                    ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                                                    l130 = l129;
                                                    l131 = 0i64;
                                                    l132 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l133 = s_i32_1;
                                                    ops::i64_store(vm, 0, l133, 0u32, l131)?;
                                                    ops::i64_store(vm, 0, l133, 8u32, l132)?;
                                                    l134 = l133;
                                                    l135 = 0i32;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l136 = s_i32_1;
                                                    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                                                    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                                                    l137 = l136;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l138 = s_i32_1;
                                                    ops::i32_store8(vm, 0, l138, 0u32, l135)?;
                                                    ops::i32_store(vm, 0, l138, 4u32, l137)?;
                                                    l139 = l138;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l140 = s_i32_1;
                                                    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
                                                    ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
                                                    l141 = l140;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l142 = s_i32_1;
                                                    ops::i32_store(vm, 0, l142, 0u32, l139)?;
                                                    ops::i32_store(vm, 0, l142, 4u32, l141)?;
                                                    l143 = l142;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l144 = s_i32_1;
                                                    ops::i32_store(vm, 0, l144, 0u32, l128)?;
                                                    ops::i32_store(vm, 0, l144, 4u32, l130)?;
                                                    ops::i32_store(vm, 0, l144, 8u32, l134)?;
                                                    ops::i32_store(vm, 0, l144, 12u32, l143)?;
                                                    l145 = l144;
                                                    l146 = 0i32;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l147 = s_i32_1;
                                                    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                                                    ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                                                    l148 = l147;
                                                    l149 = 0i64;
                                                    l150 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l151 = s_i32_1;
                                                    ops::i64_store(vm, 0, l151, 0u32, l149)?;
                                                    ops::i64_store(vm, 0, l151, 8u32, l150)?;
                                                    l152 = l151;
                                                    l153 = 0i32;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l154 = s_i32_1;
                                                    ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                                                    ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                                                    l155 = l154;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l156 = s_i32_1;
                                                    ops::i32_store8(vm, 0, l156, 0u32, l153)?;
                                                    ops::i32_store(vm, 0, l156, 4u32, l155)?;
                                                    l157 = l156;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l158 = s_i32_1;
                                                    ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                                                    ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                                                    l159 = l158;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l160 = s_i32_1;
                                                    ops::i32_store(vm, 0, l160, 0u32, l157)?;
                                                    ops::i32_store(vm, 0, l160, 4u32, l159)?;
                                                    l161 = l160;
                                                    vm.deduct_1(host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l162 = s_i32_1;
                                                    ops::i32_store(vm, 0, l162, 0u32, l146)?;
                                                    ops::i32_store(vm, 0, l162, 4u32, l148)?;
                                                    ops::i32_store(vm, 0, l162, 8u32, l152)?;
                                                    ops::i32_store(vm, 0, l162, 12u32, l161)?;
                                                    l163 = l162;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l164 = s_i32_1;
                                                    ops::i32_store(vm, 0, l164, 0u32, l127)?;
                                                    ops::i32_store(vm, 0, l164, 4u32, l145)?;
                                                    ops::i32_store(vm, 0, l164, 8u32, l163)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l164, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
                                                    'blk_29: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l165 = 9i32;
                                                            l166 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l167 = s_i32_1;
                                                            ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                                                            ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                                                            l168 = l167;
                                                            l169 = 0i64;
                                                            l170 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l171 = s_i32_1;
                                                            ops::i64_store(vm, 0, l171, 0u32, l169)?;
                                                            ops::i64_store(vm, 0, l171, 8u32, l170)?;
                                                            l172 = l171;
                                                            l173 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l174 = s_i32_1;
                                                            ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                                                            ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                                                            l175 = l174;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                            l176 = s_i32_1;
                                                            ops::i32_store8(vm, 0, l176, 0u32, l173)?;
                                                            ops::i32_store(vm, 0, l176, 4u32, l175)?;
                                                            l177 = l176;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l178 = s_i32_1;
                                                            ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                                                            ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                                                            l179 = l178;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                            l180 = s_i32_1;
                                                            ops::i32_store(vm, 0, l180, 0u32, l177)?;
                                                            ops::i32_store(vm, 0, l180, 4u32, l179)?;
                                                            l181 = l180;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l182 = s_i32_1;
                                                            ops::i32_store(vm, 0, l182, 0u32, l166)?;
                                                            ops::i32_store(vm, 0, l182, 4u32, l168)?;
                                                            ops::i32_store(vm, 0, l182, 8u32, l172)?;
                                                            ops::i32_store(vm, 0, l182, 12u32, l181)?;
                                                            l183 = l182;
                                                            l184 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l185 = s_i32_1;
                                                            ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
                                                            ops::i32_store(vm, 0, l185, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l185, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
                                                            l186 = l185;
                                                            l187 = 0i64;
                                                            l188 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l189 = s_i32_1;
                                                            ops::i64_store(vm, 0, l189, 0u32, l187)?;
                                                            ops::i64_store(vm, 0, l189, 8u32, l188)?;
                                                            l190 = l189;
                                                            l191 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l192 = s_i32_1;
                                                            ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                                                            ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                                                            l193 = l192;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                            l194 = s_i32_1;
                                                            ops::i32_store8(vm, 0, l194, 0u32, l191)?;
                                                            ops::i32_store(vm, 0, l194, 4u32, l193)?;
                                                            l195 = l194;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l196 = s_i32_1;
                                                            ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
                                                            ops::i32_store(vm, 0, l196, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l196, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
                                                            l197 = l196;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                            l198 = s_i32_1;
                                                            ops::i32_store(vm, 0, l198, 0u32, l195)?;
                                                            ops::i32_store(vm, 0, l198, 4u32, l197)?;
                                                            l199 = l198;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l200 = s_i32_1;
                                                            ops::i32_store(vm, 0, l200, 0u32, l184)?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store(vm, 0, l200, 4u32, l186)?;
                                                            ops::i32_store(vm, 0, l200, 8u32, l190)?;
                                                            ops::i32_store(vm, 0, l200, 12u32, l199)?;
                                                            l201 = l200;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l202 = s_i32_1;
                                                            ops::i32_store(vm, 0, l202, 0u32, l165)?;
                                                            ops::i32_store(vm, 0, l202, 4u32, l183)?;
                                                            ops::i32_store(vm, 0, l202, 8u32, l201)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l202, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
                                                        }
                                                    }
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                                                    'blk_30: {
                                                        if ops::i32_eq(s_i32_0, 7i32) != 0 {
                                                            l203 = 8i32;
                                                            l204 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l205 = s_i32_1;
                                                            ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
                                                            ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
                                                            l206 = l205;
                                                            l207 = 0i64;
                                                            l208 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l209 = s_i32_1;
                                                            ops::i64_store(vm, 0, l209, 0u32, l207)?;
                                                            ops::i64_store(vm, 0, l209, 8u32, l208)?;
                                                            l210 = l209;
                                                            l211 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l212 = s_i32_1;
                                                            ops::i32_store(vm, 0, l212, 0u32, ops::i32_add(l212, 16i32))?;
                                                            ops::i32_store(vm, 0, l212, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l212, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l212, 12u32, 1i32)?;
                                                            l213 = l212;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                            l214 = s_i32_1;
                                                            ops::i32_store8(vm, 0, l214, 0u32, l211)?;
                                                            ops::i32_store(vm, 0, l214, 4u32, l213)?;
                                                            l215 = l214;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l216 = s_i32_1;
                                                            ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
                                                            ops::i32_store(vm, 0, l216, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l216, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
                                                            l217 = l216;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                            l218 = s_i32_1;
                                                            ops::i32_store(vm, 0, l218, 0u32, l215)?;
                                                            ops::i32_store(vm, 0, l218, 4u32, l217)?;
                                                            l219 = l218;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l220 = s_i32_1;
                                                            ops::i32_store(vm, 0, l220, 0u32, l204)?;
                                                            ops::i32_store(vm, 0, l220, 4u32, l206)?;
                                                            ops::i32_store(vm, 0, l220, 8u32, l210)?;
                                                            ops::i32_store(vm, 0, l220, 12u32, l219)?;
                                                            l221 = l220;
                                                            l222 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l223 = s_i32_1;
                                                            ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
                                                            ops::i32_store(vm, 0, l223, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l223, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
                                                            l224 = l223;
                                                            l225 = 0i64;
                                                            l226 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l227 = s_i32_1;
                                                            ops::i64_store(vm, 0, l227, 0u32, l225)?;
                                                            ops::i64_store(vm, 0, l227, 8u32, l226)?;
                                                            l228 = l227;
                                                            l229 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l230 = s_i32_1;
                                                            ops::i32_store(vm, 0, l230, 0u32, ops::i32_add(l230, 16i32))?;
                                                            ops::i32_store(vm, 0, l230, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l230, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l230, 12u32, 1i32)?;
                                                            l231 = l230;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                            l232 = s_i32_1;
                                                            ops::i32_store8(vm, 0, l232, 0u32, l229)?;
                                                            ops::i32_store(vm, 0, l232, 4u32, l231)?;
                                                            l233 = l232;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l234 = s_i32_1;
                                                            ops::i32_store(vm, 0, l234, 0u32, ops::i32_add(l234, 16i32))?;
                                                            ops::i32_store(vm, 0, l234, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l234, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l234, 12u32, 1i32)?;
                                                            l235 = l234;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                            l236 = s_i32_1;
                                                            ops::i32_store(vm, 0, l236, 0u32, l233)?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store(vm, 0, l236, 4u32, l235)?;
                                                            l237 = l236;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l238 = s_i32_1;
                                                            ops::i32_store(vm, 0, l238, 0u32, l222)?;
                                                            ops::i32_store(vm, 0, l238, 4u32, l224)?;
                                                            ops::i32_store(vm, 0, l238, 8u32, l228)?;
                                                            ops::i32_store(vm, 0, l238, 12u32, l237)?;
                                                            l239 = l238;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l240 = s_i32_1;
                                                            ops::i32_store(vm, 0, l240, 0u32, l203)?;
                                                            ops::i32_store(vm, 0, l240, 4u32, l221)?;
                                                            ops::i32_store(vm, 0, l240, 8u32, l239)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l240, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
                                                            'blk_31: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l241 = 9i32;
                                                                    l242 = 0i32;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l243 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
                                                                    ops::i32_store(vm, 0, l243, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l243, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
                                                                    l244 = l243;
                                                                    l245 = 0i64;
                                                                    l246 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l247 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l247, 0u32, l245)?;
                                                                    ops::i64_store(vm, 0, l247, 8u32, l246)?;
                                                                    l248 = l247;
                                                                    l249 = 0i32;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l250 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l250, 0u32, ops::i32_add(l250, 16i32))?;
                                                                    ops::i32_store(vm, 0, l250, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l250, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l250, 12u32, 1i32)?;
                                                                    l251 = l250;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l252 = s_i32_1;
                                                                    ops::i32_store8(vm, 0, l252, 0u32, l249)?;
                                                                    ops::i32_store(vm, 0, l252, 4u32, l251)?;
                                                                    l253 = l252;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l254 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l254, 0u32, ops::i32_add(l254, 16i32))?;
                                                                    ops::i32_store(vm, 0, l254, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l254, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l254, 12u32, 1i32)?;
                                                                    l255 = l254;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l256 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l256, 0u32, l253)?;
                                                                    ops::i32_store(vm, 0, l256, 4u32, l255)?;
                                                                    l257 = l256;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l258 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l258, 0u32, l242)?;
                                                                    ops::i32_store(vm, 0, l258, 4u32, l244)?;
                                                                    ops::i32_store(vm, 0, l258, 8u32, l248)?;
                                                                    ops::i32_store(vm, 0, l258, 12u32, l257)?;
                                                                    l259 = l258;
                                                                    l260 = 0i32;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l261 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l261, 0u32, ops::i32_add(l261, 16i32))?;
                                                                    ops::i32_store(vm, 0, l261, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l261, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l261, 12u32, 1i32)?;
                                                                    l262 = l261;
                                                                    l263 = 0i64;
                                                                    l264 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l265 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l265, 0u32, l263)?;
                                                                    ops::i64_store(vm, 0, l265, 8u32, l264)?;
                                                                    l266 = l265;
                                                                    l267 = 0i32;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l268 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
                                                                    ops::i32_store(vm, 0, l268, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l268, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
                                                                    l269 = l268;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l270 = s_i32_1;
                                                                    ops::i32_store8(vm, 0, l270, 0u32, l267)?;
                                                                    ops::i32_store(vm, 0, l270, 4u32, l269)?;
                                                                    l271 = l270;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l272 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l272, 0u32, ops::i32_add(l272, 16i32))?;
                                                                    ops::i32_store(vm, 0, l272, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l272, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l272, 12u32, 1i32)?;
                                                                    l273 = l272;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l274 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l274, 0u32, l271)?;
                                                                    ops::i32_store(vm, 0, l274, 4u32, l273)?;
                                                                    l275 = l274;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    vm.deduct_1(host)?;
                                                                    l276 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l276, 0u32, l260)?;
                                                                    ops::i32_store(vm, 0, l276, 4u32, l262)?;
                                                                    ops::i32_store(vm, 0, l276, 8u32, l266)?;
                                                                    ops::i32_store(vm, 0, l276, 12u32, l275)?;
                                                                    l277 = l276;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l278 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l278, 0u32, l241)?;
                                                                    ops::i32_store(vm, 0, l278, 4u32, l259)?;
                                                                    ops::i32_store(vm, 0, l278, 8u32, l277)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l278, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                                                            'blk_32: {
                                                                if ops::i32_eq(s_i32_0, 8i32) != 0 {
                                                                    l279 = 9i32;
                                                                    l280 = 0i32;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l281 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l281, 0u32, ops::i32_add(l281, 16i32))?;
                                                                    ops::i32_store(vm, 0, l281, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l281, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l281, 12u32, 1i32)?;
                                                                    l282 = l281;
                                                                    l283 = 0i64;
                                                                    l284 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l285 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l285, 0u32, l283)?;
                                                                    ops::i64_store(vm, 0, l285, 8u32, l284)?;
                                                                    l286 = l285;
                                                                    l287 = 0i32;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l288 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l288, 0u32, ops::i32_add(l288, 16i32))?;
                                                                    ops::i32_store(vm, 0, l288, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l288, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l288, 12u32, 1i32)?;
                                                                    l289 = l288;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l290 = s_i32_1;
                                                                    ops::i32_store8(vm, 0, l290, 0u32, l287)?;
                                                                    ops::i32_store(vm, 0, l290, 4u32, l289)?;
                                                                    l291 = l290;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l292 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l292, 0u32, ops::i32_add(l292, 16i32))?;
                                                                    ops::i32_store(vm, 0, l292, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l292, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l292, 12u32, 1i32)?;
                                                                    l293 = l292;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l294 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l294, 0u32, l291)?;
                                                                    ops::i32_store(vm, 0, l294, 4u32, l293)?;
                                                                    l295 = l294;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l296 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l296, 0u32, l280)?;
                                                                    ops::i32_store(vm, 0, l296, 4u32, l282)?;
                                                                    ops::i32_store(vm, 0, l296, 8u32, l286)?;
                                                                    ops::i32_store(vm, 0, l296, 12u32, l295)?;
                                                                    l297 = l296;
                                                                    l298 = 0i32;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l299 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l299, 0u32, ops::i32_add(l299, 16i32))?;
                                                                    ops::i32_store(vm, 0, l299, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l299, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l299, 12u32, 1i32)?;
                                                                    l300 = l299;
                                                                    l301 = 0i64;
                                                                    l302 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l303 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l303, 0u32, l301)?;
                                                                    ops::i64_store(vm, 0, l303, 8u32, l302)?;
                                                                    l304 = l303;
                                                                    l305 = 0i32;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l306 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l306, 0u32, ops::i32_add(l306, 16i32))?;
                                                                    ops::i32_store(vm, 0, l306, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l306, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l306, 12u32, 1i32)?;
                                                                    l307 = l306;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l308 = s_i32_1;
                                                                    ops::i32_store8(vm, 0, l308, 0u32, l305)?;
                                                                    ops::i32_store(vm, 0, l308, 4u32, l307)?;
                                                                    l309 = l308;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l310 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l310, 0u32, ops::i32_add(l310, 16i32))?;
                                                                    ops::i32_store(vm, 0, l310, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l310, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l310, 12u32, 1i32)?;
                                                                    l311 = l310;
                                                                    vm.deduct_1(host)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l312 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l312, 0u32, l309)?;
                                                                    ops::i32_store(vm, 0, l312, 4u32, l311)?;
                                                                    l313 = l312;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l314 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l314, 0u32, l298)?;
                                                                    ops::i32_store(vm, 0, l314, 4u32, l300)?;
                                                                    ops::i32_store(vm, 0, l314, 8u32, l304)?;
                                                                    ops::i32_store(vm, 0, l314, 12u32, l313)?;
                                                                    l315 = l314;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l316 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l316, 0u32, l279)?;
                                                                    ops::i32_store(vm, 0, l316, 4u32, l297)?;
                                                                    ops::i32_store(vm, 0, l316, 8u32, l315)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l316, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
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
    l317 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l317));
    }

    #[inline(never)]
    pub fn f_50b04022db4b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_50b04022db4b_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bc492eebb0b9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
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
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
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
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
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
    let mut l194: i64 = 0i64;
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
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
    let mut l210: i32 = 0i32;
    let mut l211: i64 = 0i64;
    let mut l212: i64 = 0i64;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i64 = 0i64;
    let mut l216: i64 = 0i64;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
    let mut l220: i64 = 0i64;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i64 = 0i64;
    let mut l224: i64 = 0i64;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i64 = 0i64;
    let mut l228: i64 = 0i64;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i64 = 0i64;
    let mut l232: i64 = 0i64;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i64 = 0i64;
    let mut l236: i64 = 0i64;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i64 = 0i64;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i64 = 0i64;
    let mut l244: i64 = 0i64;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i64 = 0i64;
    let mut l248: i64 = 0i64;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i64 = 0i64;
    let mut l253: i64 = 0i64;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i64 = 0i64;
    let mut l257: i64 = 0i64;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i64 = 0i64;
    let mut l261: i64 = 0i64;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i64 = 0i64;
    let mut l269: i64 = 0i64;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i64 = 0i64;
    let mut l273: i64 = 0i64;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i64 = 0i64;
    let mut l282: i64 = 0i64;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i64 = 0i64;
    let mut l300: i64 = 0i64;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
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
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i64 = 0i64;
    let mut l317: i64 = 0i64;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i64 = 0i64;
    let mut l321: i64 = 0i64;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i64 = 0i64;
    let mut l325: i64 = 0i64;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i64 = 0i64;
    let mut l329: i64 = 0i64;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i64 = 0i64;
    let mut l333: i64 = 0i64;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i64 = 0i64;
    let mut l337: i64 = 0i64;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i64 = 0i64;
    let mut l341: i64 = 0i64;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i64 = 0i64;
    let mut l346: i64 = 0i64;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i64 = 0i64;
    let mut l350: i64 = 0i64;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i64 = 0i64;
    let mut l354: i64 = 0i64;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i64 = 0i64;
    let mut l358: i64 = 0i64;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i64 = 0i64;
    let mut l362: i64 = 0i64;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i64 = 0i64;
    let mut l366: i64 = 0i64;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i64 = 0i64;
    let mut l375: i64 = 0i64;
    let mut l376: i32 = 0i32;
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
    let mut l391: i32 = 0i32;
    let mut l392: i64 = 0i64;
    let mut l393: i64 = 0i64;
    let mut l394: i32 = 0i32;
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
    let mut l410: i64 = 0i64;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i64 = 0i64;
    let mut l414: i64 = 0i64;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i64 = 0i64;
    let mut l418: i64 = 0i64;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i64 = 0i64;
    let mut l422: i64 = 0i64;
    let mut l423: i32 = 0i32;
    let mut l424: i32 = 0i32;
    let mut l425: i64 = 0i64;
    let mut l426: i64 = 0i64;
    let mut l427: i32 = 0i32;
    let mut l428: i32 = 0i32;
    let mut l429: i64 = 0i64;
    let mut l430: i64 = 0i64;
    let mut l431: i32 = 0i32;
    let mut l432: i32 = 0i32;
    let mut l433: i64 = 0i64;
    let mut l434: i64 = 0i64;
    let mut l435: i32 = 0i32;
    let mut l436: i32 = 0i32;
    let mut l437: i64 = 0i64;
    let mut l438: i64 = 0i64;
    let mut l439: i32 = 0i32;
    let mut l440: i32 = 0i32;
    let mut l441: i64 = 0i64;
    let mut l442: i64 = 0i64;
    let mut l443: i32 = 0i32;
    let mut l444: i32 = 0i32;
    let mut l445: i64 = 0i64;
    let mut l446: i64 = 0i64;
    let mut l447: i32 = 0i32;
    let mut l448: i32 = 0i32;
    let mut l449: i32 = 0i32;
    let mut l450: i64 = 0i64;
    let mut l451: i64 = 0i64;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i64 = 0i64;
    let mut l455: i64 = 0i64;
    let mut l456: i32 = 0i32;
    let mut l457: i32 = 0i32;
    let mut l458: i64 = 0i64;
    let mut l459: i64 = 0i64;
    let mut l460: i32 = 0i32;
    let mut l461: i32 = 0i32;
    let mut l462: i64 = 0i64;
    let mut l463: i64 = 0i64;
    let mut l464: i32 = 0i32;
    let mut l465: i32 = 0i32;
    let mut l466: i64 = 0i64;
    let mut l467: i64 = 0i64;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i32 = 0i32;
    let mut l471: i32 = 0i32;
    let mut l472: i32 = 0i32;
    let mut l473: i32 = 0i32;
    let mut l474: i32 = 0i32;
    let mut l475: i64 = 0i64;
    let mut l476: i64 = 0i64;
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
    let mut l487: i32 = 0i32;
    let mut l488: i32 = 0i32;
    let mut l489: i32 = 0i32;
    let mut l490: i32 = 0i32;
    let mut l491: i32 = 0i32;
    let mut l492: i32 = 0i32;
    let mut l493: i64 = 0i64;
    let mut l494: i64 = 0i64;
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
    let mut l509: i32 = 0i32;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i32 = 0i32;
    let mut l513: i32 = 0i32;
    let mut l514: i32 = 0i32;
    let mut l515: i32 = 0i32;
    let mut l516: i32 = 0i32;
    let mut l517: i32 = 0i32;
    let mut l518: i32 = 0i32;
    let mut l519: i32 = 0i32;
    let mut l520: i64 = 0i64;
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
    let mut l538: i64 = 0i64;
    let mut l539: i64 = 0i64;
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
    let mut l552: i32 = 0i32;
    let mut l553: i32 = 0i32;
    let mut l554: i32 = 0i32;
    let mut l555: i32 = 0i32;
    let mut l556: i32 = 0i32;
    let mut l557: i32 = 0i32;
    let mut l558: i32 = 0i32;
    let mut l559: i32 = 0i32;
    let mut l560: i32 = 0i32;
    let mut l561: i32 = 0i32;
    let mut l562: i32 = 0i32;
    let mut l563: i32 = 0i32;
    let mut l564: i32 = 0i32;
    let mut l565: i32 = 0i32;
    let mut l566: i32 = 0i32;
    let mut l567: i64 = 0i64;
    let mut l568: i64 = 0i64;
    let mut l569: i32 = 0i32;
    let mut l570: i32 = 0i32;
    let mut l571: i32 = 0i32;
    let mut l572: i32 = 0i32;
    let mut l573: i32 = 0i32;
    let mut l574: i32 = 0i32;
    let mut l575: i32 = 0i32;
    let mut l576: i32 = 0i32;
    let mut l577: i32 = 0i32;
    let mut l578: i32 = 0i32;
    let mut l579: i32 = 0i32;
    let mut l580: i32 = 0i32;
    let mut l581: i32 = 0i32;
    let mut l582: i32 = 0i32;
    let mut l583: i32 = 0i32;
    let mut l584: i32 = 0i32;
    let mut l585: i64 = 0i64;
    let mut l586: i64 = 0i64;
    let mut l587: i32 = 0i32;
    let mut l588: i32 = 0i32;
    let mut l589: i32 = 0i32;
    let mut l590: i32 = 0i32;
    let mut l591: i32 = 0i32;
    let mut l592: i32 = 0i32;
    let mut l593: i32 = 0i32;
    let mut l594: i32 = 0i32;
    let mut l595: i32 = 0i32;
    let mut l596: i32 = 0i32;
    let mut l597: i32 = 0i32;
    let mut l598: i32 = 0i32;
    let mut l599: i32 = 0i32;
    let mut l600: i32 = 0i32;
    let mut l601: i32 = 0i32;
    let mut l602: i32 = 0i32;
    let mut l603: i32 = 0i32;
    let mut l604: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 23i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
                    'blk_3: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = l0;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                            l7 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
                            l8 = s_i32_0;
                            l9 = 115i64;
                            l10 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l11 = s_i32_1;
                            ops::i64_store(vm, 0, l11, 0u32, l9)?;
                            ops::i64_store(vm, 0, l11, 8u32, l10)?;
                            l12 = l11;
                            l13 = 116i64;
                            l14 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l15 = s_i32_1;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            l16 = l15;
                            l17 = 100i64;
                            l18 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_1;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            l20 = l19;
                            l21 = 47i64;
                            l22 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l23 = s_i32_1;
                            ops::i64_store(vm, 0, l23, 0u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            l24 = l23;
                            l25 = 105i64;
                            l26 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l27 = s_i32_1;
                            ops::i64_store(vm, 0, l27, 0u32, l25)?;
                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                            l28 = l27;
                            l29 = 49i64;
                            l30 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l31 = s_i32_1;
                            ops::i64_store(vm, 0, l31, 0u32, l29)?;
                            ops::i64_store(vm, 0, l31, 8u32, l30)?;
                            l32 = l31;
                            l33 = 50i64;
                            l34 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l35 = s_i32_1;
                            ops::i64_store(vm, 0, l35, 0u32, l33)?;
                            ops::i64_store(vm, 0, l35, 8u32, l34)?;
                            l36 = l35;
                            l37 = 56i64;
                            l38 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l39 = s_i32_1;
                            ops::i64_store(vm, 0, l39, 0u32, l37)?;
                            ops::i64_store(vm, 0, l39, 8u32, l38)?;
                            l40 = l39;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                            l41 = s_i32_1;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 8i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 8i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l41, 16u32, l12)?;
                            ops::i32_store(vm, 0, l41, 20u32, l16)?;
                            ops::i32_store(vm, 0, l41, 24u32, l20)?;
                            ops::i32_store(vm, 0, l41, 28u32, l24)?;
                            ops::i32_store(vm, 0, l41, 32u32, l28)?;
                            ops::i32_store(vm, 0, l41, 36u32, l32)?;
                            ops::i32_store(vm, 0, l41, 40u32, l36)?;
                            ops::i32_store(vm, 0, l41, 44u32, l40)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l41, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    l42 = 105i64;
                                    l43 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l44 = s_i32_1;
                                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                    l45 = l44;
                                    l46 = 49i64;
                                    l47 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l48 = s_i32_1;
                                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                                    l49 = l48;
                                    l50 = 50i64;
                                    l51 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l52 = s_i32_1;
                                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                                    l53 = l52;
                                    l54 = 56i64;
                                    l55 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l56 = s_i32_1;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                                    l57 = l56;
                                    l58 = 86i64;
                                    l59 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l60 = s_i32_1;
                                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                                    l61 = l60;
                                    l62 = 97i64;
                                    l63 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l64 = s_i32_1;
                                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                    l65 = l64;
                                    l66 = 108i64;
                                    l67 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l68 = s_i32_1;
                                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                                    l69 = l68;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l70 = s_i32_1;
                                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                                    ops::i32_store(vm, 0, l70, 4u32, 7i32)?;
                                    ops::i32_store(vm, 0, l70, 8u32, 7i32)?;
                                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l70, 16u32, l45)?;
                                    ops::i32_store(vm, 0, l70, 20u32, l49)?;
                                    ops::i32_store(vm, 0, l70, 24u32, l53)?;
                                    ops::i32_store(vm, 0, l70, 28u32, l57)?;
                                    ops::i32_store(vm, 0, l70, 32u32, l61)?;
                                    ops::i32_store(vm, 0, l70, 36u32, l65)?;
                                    ops::i32_store(vm, 0, l70, 40u32, l69)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, l70, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    l71 = 6i32;
                                    l72 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                                    l74 = l73;
                                    l75 = 0i64;
                                    l76 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l77 = s_i32_0;
                                    ops::i64_store(vm, 0, l77, 0u32, l75)?;
                                    ops::i64_store(vm, 0, l77, 8u32, l76)?;
                                    l78 = l77;
                                    l79 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l80 = s_i32_0;
                                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                                    l81 = l80;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store8(vm, 0, l82, 0u32, l79)?;
                                    ops::i32_store(vm, 0, l82, 4u32, l81)?;
                                    l83 = l82;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l84 = s_i32_0;
                                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                                    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                                    l85 = l84;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l86 = s_i32_0;
                                    ops::i32_store(vm, 0, l86, 0u32, l83)?;
                                    ops::i32_store(vm, 0, l86, 4u32, l85)?;
                                    l87 = l86;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l88 = s_i32_0;
                                    ops::i32_store(vm, 0, l88, 0u32, l72)?;
                                    ops::i32_store(vm, 0, l88, 4u32, l74)?;
                                    ops::i32_store(vm, 0, l88, 8u32, l78)?;
                                    ops::i32_store(vm, 0, l88, 12u32, l87)?;
                                    l89 = l88;
                                    l90 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l91 = s_i32_0;
                                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                    l92 = l91;
                                    l93 = 0i64;
                                    l94 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l95 = s_i32_0;
                                    ops::i64_store(vm, 0, l95, 0u32, l93)?;
                                    ops::i64_store(vm, 0, l95, 8u32, l94)?;
                                    l96 = l95;
                                    l97 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l98 = s_i32_0;
                                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                                    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                                    l99 = l98;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l100 = s_i32_0;
                                    ops::i32_store8(vm, 0, l100, 0u32, l97)?;
                                    ops::i32_store(vm, 0, l100, 4u32, l99)?;
                                    l101 = l100;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                    l103 = l102;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l104 = s_i32_0;
                                    ops::i32_store(vm, 0, l104, 0u32, l101)?;
                                    ops::i32_store(vm, 0, l104, 4u32, l103)?;
                                    l105 = l104;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l106 = s_i32_0;
                                    ops::i32_store(vm, 0, l106, 0u32, l90)?;
                                    ops::i32_store(vm, 0, l106, 4u32, l92)?;
                                    ops::i32_store(vm, 0, l106, 8u32, l96)?;
                                    ops::i32_store(vm, 0, l106, 12u32, l105)?;
                                    l107 = l106;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store(vm, 0, l108, 0u32, l71)?;
                                    ops::i32_store(vm, 0, l108, 4u32, l89)?;
                                    ops::i32_store(vm, 0, l108, 8u32, l107)?;
                                    l109 = l108;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    let __t0 = l109;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
                                } else {
                                    l110 = 115i64;
                                    l111 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l112 = s_i32_1;
                                    ops::i64_store(vm, 0, l112, 0u32, l110)?;
                                    ops::i64_store(vm, 0, l112, 8u32, l111)?;
                                    l113 = l112;
                                    l114 = 116i64;
                                    l115 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l116 = s_i32_1;
                                    ops::i64_store(vm, 0, l116, 0u32, l114)?;
                                    ops::i64_store(vm, 0, l116, 8u32, l115)?;
                                    l117 = l116;
                                    l118 = 100i64;
                                    l119 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l120 = s_i32_1;
                                    ops::i64_store(vm, 0, l120, 0u32, l118)?;
                                    ops::i64_store(vm, 0, l120, 8u32, l119)?;
                                    l121 = l120;
                                    l122 = 47i64;
                                    l123 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    vm.deduct_1(host)?;
                                    l124 = s_i32_1;
                                    ops::i64_store(vm, 0, l124, 0u32, l122)?;
                                    ops::i64_store(vm, 0, l124, 8u32, l123)?;
                                    l125 = l124;
                                    l126 = 117i64;
                                    l127 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l128 = s_i32_1;
                                    ops::i64_store(vm, 0, l128, 0u32, l126)?;
                                    ops::i64_store(vm, 0, l128, 8u32, l127)?;
                                    l129 = l128;
                                    l130 = 49i64;
                                    l131 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l132 = s_i32_1;
                                    ops::i64_store(vm, 0, l132, 0u32, l130)?;
                                    ops::i64_store(vm, 0, l132, 8u32, l131)?;
                                    l133 = l132;
                                    l134 = 50i64;
                                    l135 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l136 = s_i32_1;
                                    ops::i64_store(vm, 0, l136, 0u32, l134)?;
                                    ops::i64_store(vm, 0, l136, 8u32, l135)?;
                                    l137 = l136;
                                    l138 = 56i64;
                                    l139 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l140 = s_i32_1;
                                    ops::i64_store(vm, 0, l140, 0u32, l138)?;
                                    ops::i64_store(vm, 0, l140, 8u32, l139)?;
                                    l141 = l140;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                                    l142 = s_i32_1;
                                    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                                    ops::i32_store(vm, 0, l142, 4u32, 8i32)?;
                                    ops::i32_store(vm, 0, l142, 8u32, 8i32)?;
                                    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l142, 16u32, l113)?;
                                    ops::i32_store(vm, 0, l142, 20u32, l117)?;
                                    ops::i32_store(vm, 0, l142, 24u32, l121)?;
                                    ops::i32_store(vm, 0, l142, 28u32, l125)?;
                                    ops::i32_store(vm, 0, l142, 32u32, l129)?;
                                    ops::i32_store(vm, 0, l142, 36u32, l133)?;
                                    ops::i32_store(vm, 0, l142, 40u32, l137)?;
                                    ops::i32_store(vm, 0, l142, 44u32, l141)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l142, host)?;
                                    'blk_6: {
                                        if s_i32_0 != 0 {
                                            l143 = 117i64;
                                            l144 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l145 = s_i32_1;
                                            ops::i64_store(vm, 0, l145, 0u32, l143)?;
                                            ops::i64_store(vm, 0, l145, 8u32, l144)?;
                                            l146 = l145;
                                            l147 = 49i64;
                                            l148 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l149 = s_i32_1;
                                            ops::i64_store(vm, 0, l149, 0u32, l147)?;
                                            ops::i64_store(vm, 0, l149, 8u32, l148)?;
                                            l150 = l149;
                                            l151 = 50i64;
                                            l152 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l153 = s_i32_1;
                                            ops::i64_store(vm, 0, l153, 0u32, l151)?;
                                            ops::i64_store(vm, 0, l153, 8u32, l152)?;
                                            l154 = l153;
                                            l155 = 56i64;
                                            l156 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l157 = s_i32_1;
                                            ops::i64_store(vm, 0, l157, 0u32, l155)?;
                                            ops::i64_store(vm, 0, l157, 8u32, l156)?;
                                            l158 = l157;
                                            l159 = 86i64;
                                            l160 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l161 = s_i32_1;
                                            ops::i64_store(vm, 0, l161, 0u32, l159)?;
                                            ops::i64_store(vm, 0, l161, 8u32, l160)?;
                                            l162 = l161;
                                            l163 = 97i64;
                                            l164 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l165 = s_i32_1;
                                            ops::i64_store(vm, 0, l165, 0u32, l163)?;
                                            ops::i64_store(vm, 0, l165, 8u32, l164)?;
                                            l166 = l165;
                                            l167 = 108i64;
                                            l168 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l169 = s_i32_1;
                                            ops::i64_store(vm, 0, l169, 0u32, l167)?;
                                            ops::i64_store(vm, 0, l169, 8u32, l168)?;
                                            l170 = l169;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                            l171 = s_i32_1;
                                            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                                            ops::i32_store(vm, 0, l171, 4u32, 7i32)?;
                                            ops::i32_store(vm, 0, l171, 8u32, 7i32)?;
                                            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l171, 16u32, l146)?;
                                            ops::i32_store(vm, 0, l171, 20u32, l150)?;
                                            ops::i32_store(vm, 0, l171, 24u32, l154)?;
                                            ops::i32_store(vm, 0, l171, 28u32, l158)?;
                                            ops::i32_store(vm, 0, l171, 32u32, l162)?;
                                            ops::i32_store(vm, 0, l171, 36u32, l166)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l171, 40u32, l170)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, l171, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            l172 = 7i32;
                                            l173 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l174 = s_i32_0;
                                            ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                                            ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                                            l175 = l174;
                                            l176 = 0i64;
                                            l177 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l178 = s_i32_0;
                                            ops::i64_store(vm, 0, l178, 0u32, l176)?;
                                            ops::i64_store(vm, 0, l178, 8u32, l177)?;
                                            l179 = l178;
                                            l180 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l181 = s_i32_0;
                                            ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
                                            ops::i32_store(vm, 0, l181, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l181, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
                                            l182 = l181;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l183 = s_i32_0;
                                            ops::i32_store8(vm, 0, l183, 0u32, l180)?;
                                            ops::i32_store(vm, 0, l183, 4u32, l182)?;
                                            l184 = l183;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l185 = s_i32_0;
                                            ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
                                            ops::i32_store(vm, 0, l185, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l185, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
                                            l186 = l185;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l187 = s_i32_0;
                                            ops::i32_store(vm, 0, l187, 0u32, l184)?;
                                            ops::i32_store(vm, 0, l187, 4u32, l186)?;
                                            l188 = l187;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l189 = s_i32_0;
                                            ops::i32_store(vm, 0, l189, 0u32, l173)?;
                                            ops::i32_store(vm, 0, l189, 4u32, l175)?;
                                            ops::i32_store(vm, 0, l189, 8u32, l179)?;
                                            ops::i32_store(vm, 0, l189, 12u32, l188)?;
                                            l190 = l189;
                                            l191 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l192 = s_i32_0;
                                            ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                                            ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                                            l193 = l192;
                                            l194 = 0i64;
                                            vm.deduct_1(host)?;
                                            l195 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l196 = s_i32_0;
                                            ops::i64_store(vm, 0, l196, 0u32, l194)?;
                                            ops::i64_store(vm, 0, l196, 8u32, l195)?;
                                            l197 = l196;
                                            l198 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l199 = s_i32_0;
                                            ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
                                            ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
                                            l200 = l199;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l201 = s_i32_0;
                                            ops::i32_store8(vm, 0, l201, 0u32, l198)?;
                                            ops::i32_store(vm, 0, l201, 4u32, l200)?;
                                            l202 = l201;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l203 = s_i32_0;
                                            ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
                                            ops::i32_store(vm, 0, l203, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l203, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
                                            l204 = l203;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l205 = s_i32_0;
                                            ops::i32_store(vm, 0, l205, 0u32, l202)?;
                                            ops::i32_store(vm, 0, l205, 4u32, l204)?;
                                            l206 = l205;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l207 = s_i32_0;
                                            ops::i32_store(vm, 0, l207, 0u32, l191)?;
                                            ops::i32_store(vm, 0, l207, 4u32, l193)?;
                                            ops::i32_store(vm, 0, l207, 8u32, l197)?;
                                            ops::i32_store(vm, 0, l207, 12u32, l206)?;
                                            l208 = l207;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                            l209 = s_i32_0;
                                            ops::i32_store(vm, 0, l209, 0u32, l172)?;
                                            ops::i32_store(vm, 0, l209, 4u32, l190)?;
                                            ops::i32_store(vm, 0, l209, 8u32, l208)?;
                                            l210 = l209;
                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                            let __t1 = l210;
                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
                                        } else {
                                            l211 = 115i64;
                                            l212 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l213 = s_i32_1;
                                            ops::i64_store(vm, 0, l213, 0u32, l211)?;
                                            ops::i64_store(vm, 0, l213, 8u32, l212)?;
                                            l214 = l213;
                                            l215 = 116i64;
                                            l216 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l217 = s_i32_1;
                                            ops::i64_store(vm, 0, l217, 0u32, l215)?;
                                            ops::i64_store(vm, 0, l217, 8u32, l216)?;
                                            l218 = l217;
                                            l219 = 100i64;
                                            l220 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l221 = s_i32_1;
                                            ops::i64_store(vm, 0, l221, 0u32, l219)?;
                                            ops::i64_store(vm, 0, l221, 8u32, l220)?;
                                            l222 = l221;
                                            l223 = 47i64;
                                            l224 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l225 = s_i32_1;
                                            ops::i64_store(vm, 0, l225, 0u32, l223)?;
                                            ops::i64_store(vm, 0, l225, 8u32, l224)?;
                                            l226 = l225;
                                            l227 = 98i64;
                                            l228 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l229 = s_i32_1;
                                            ops::i64_store(vm, 0, l229, 0u32, l227)?;
                                            ops::i64_store(vm, 0, l229, 8u32, l228)?;
                                            l230 = l229;
                                            l231 = 105i64;
                                            l232 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l233 = s_i32_1;
                                            ops::i64_store(vm, 0, l233, 0u32, l231)?;
                                            ops::i64_store(vm, 0, l233, 8u32, l232)?;
                                            l234 = l233;
                                            l235 = 103i64;
                                            l236 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l237 = s_i32_1;
                                            ops::i64_store(vm, 0, l237, 0u32, l235)?;
                                            ops::i64_store(vm, 0, l237, 8u32, l236)?;
                                            l238 = l237;
                                            l239 = 105i64;
                                            l240 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l241 = s_i32_1;
                                            ops::i64_store(vm, 0, l241, 0u32, l239)?;
                                            ops::i64_store(vm, 0, l241, 8u32, l240)?;
                                            l242 = l241;
                                            l243 = 110i64;
                                            l244 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l245 = s_i32_1;
                                            ops::i64_store(vm, 0, l245, 0u32, l243)?;
                                            ops::i64_store(vm, 0, l245, 8u32, l244)?;
                                            l246 = l245;
                                            l247 = 116i64;
                                            l248 = 0i64;
                                            vm.deduct_1(host)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l249 = s_i32_1;
                                            ops::i64_store(vm, 0, l249, 0u32, l247)?;
                                            ops::i64_store(vm, 0, l249, 8u32, l248)?;
                                            l250 = l249;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
                                            l251 = s_i32_1;
                                            ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
                                            ops::i32_store(vm, 0, l251, 4u32, 10i32)?;
                                            ops::i32_store(vm, 0, l251, 8u32, 10i32)?;
                                            ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l251, 16u32, l214)?;
                                            ops::i32_store(vm, 0, l251, 20u32, l218)?;
                                            ops::i32_store(vm, 0, l251, 24u32, l222)?;
                                            ops::i32_store(vm, 0, l251, 28u32, l226)?;
                                            ops::i32_store(vm, 0, l251, 32u32, l230)?;
                                            ops::i32_store(vm, 0, l251, 36u32, l234)?;
                                            ops::i32_store(vm, 0, l251, 40u32, l238)?;
                                            ops::i32_store(vm, 0, l251, 44u32, l242)?;
                                            ops::i32_store(vm, 0, l251, 48u32, l246)?;
                                            ops::i32_store(vm, 0, l251, 52u32, l250)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l251, host)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    l252 = 98i64;
                                                    l253 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l254 = s_i32_1;
                                                    ops::i64_store(vm, 0, l254, 0u32, l252)?;
                                                    ops::i64_store(vm, 0, l254, 8u32, l253)?;
                                                    l255 = l254;
                                                    l256 = 105i64;
                                                    l257 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l258 = s_i32_1;
                                                    ops::i64_store(vm, 0, l258, 0u32, l256)?;
                                                    ops::i64_store(vm, 0, l258, 8u32, l257)?;
                                                    l259 = l258;
                                                    l260 = 103i64;
                                                    l261 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l262 = s_i32_1;
                                                    ops::i64_store(vm, 0, l262, 0u32, l260)?;
                                                    ops::i64_store(vm, 0, l262, 8u32, l261)?;
                                                    l263 = l262;
                                                    l264 = 73i64;
                                                    l265 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l266 = s_i32_1;
                                                    ops::i64_store(vm, 0, l266, 0u32, l264)?;
                                                    ops::i64_store(vm, 0, l266, 8u32, l265)?;
                                                    l267 = l266;
                                                    l268 = 110i64;
                                                    l269 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l270 = s_i32_1;
                                                    ops::i64_store(vm, 0, l270, 0u32, l268)?;
                                                    ops::i64_store(vm, 0, l270, 8u32, l269)?;
                                                    l271 = l270;
                                                    l272 = 116i64;
                                                    l273 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l274 = s_i32_1;
                                                    ops::i64_store(vm, 0, l274, 0u32, l272)?;
                                                    ops::i64_store(vm, 0, l274, 8u32, l273)?;
                                                    l275 = l274;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                                                    l276 = s_i32_1;
                                                    ops::i32_store(vm, 0, l276, 0u32, ops::i32_add(l276, 16i32))?;
                                                    ops::i32_store(vm, 0, l276, 4u32, 6i32)?;
                                                    ops::i32_store(vm, 0, l276, 8u32, 6i32)?;
                                                    ops::i32_store(vm, 0, l276, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l276, 16u32, l255)?;
                                                    ops::i32_store(vm, 0, l276, 20u32, l259)?;
                                                    ops::i32_store(vm, 0, l276, 24u32, l263)?;
                                                    ops::i32_store(vm, 0, l276, 28u32, l267)?;
                                                    ops::i32_store(vm, 0, l276, 32u32, l271)?;
                                                    ops::i32_store(vm, 0, l276, 36u32, l275)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, l276, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_9: {
                                                if s_i32_0 != 0 {
                                                    l277 = 8i32;
                                                    l278 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l279 = s_i32_0;
                                                    ops::i32_store(vm, 0, l279, 0u32, ops::i32_add(l279, 16i32))?;
                                                    ops::i32_store(vm, 0, l279, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l279, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l279, 12u32, 1i32)?;
                                                    l280 = l279;
                                                    l281 = 0i64;
                                                    l282 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l283 = s_i32_0;
                                                    ops::i64_store(vm, 0, l283, 0u32, l281)?;
                                                    ops::i64_store(vm, 0, l283, 8u32, l282)?;
                                                    l284 = l283;
                                                    l285 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l286 = s_i32_0;
                                                    ops::i32_store(vm, 0, l286, 0u32, ops::i32_add(l286, 16i32))?;
                                                    ops::i32_store(vm, 0, l286, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l286, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l286, 12u32, 1i32)?;
                                                    l287 = l286;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l288 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l288, 0u32, l285)?;
                                                    vm.deduct_1(host)?;
                                                    ops::i32_store(vm, 0, l288, 4u32, l287)?;
                                                    l289 = l288;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l290 = s_i32_0;
                                                    ops::i32_store(vm, 0, l290, 0u32, ops::i32_add(l290, 16i32))?;
                                                    ops::i32_store(vm, 0, l290, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l290, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l290, 12u32, 1i32)?;
                                                    l291 = l290;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l292 = s_i32_0;
                                                    ops::i32_store(vm, 0, l292, 0u32, l289)?;
                                                    ops::i32_store(vm, 0, l292, 4u32, l291)?;
                                                    l293 = l292;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l294 = s_i32_0;
                                                    ops::i32_store(vm, 0, l294, 0u32, l278)?;
                                                    ops::i32_store(vm, 0, l294, 4u32, l280)?;
                                                    ops::i32_store(vm, 0, l294, 8u32, l284)?;
                                                    ops::i32_store(vm, 0, l294, 12u32, l293)?;
                                                    l295 = l294;
                                                    l296 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l297 = s_i32_0;
                                                    ops::i32_store(vm, 0, l297, 0u32, ops::i32_add(l297, 16i32))?;
                                                    ops::i32_store(vm, 0, l297, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l297, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l297, 12u32, 1i32)?;
                                                    l298 = l297;
                                                    l299 = 0i64;
                                                    l300 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l301 = s_i32_0;
                                                    ops::i64_store(vm, 0, l301, 0u32, l299)?;
                                                    ops::i64_store(vm, 0, l301, 8u32, l300)?;
                                                    l302 = l301;
                                                    l303 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l304 = s_i32_0;
                                                    ops::i32_store(vm, 0, l304, 0u32, ops::i32_add(l304, 16i32))?;
                                                    ops::i32_store(vm, 0, l304, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l304, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l304, 12u32, 1i32)?;
                                                    l305 = l304;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l306 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l306, 0u32, l303)?;
                                                    ops::i32_store(vm, 0, l306, 4u32, l305)?;
                                                    l307 = l306;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l308 = s_i32_0;
                                                    ops::i32_store(vm, 0, l308, 0u32, ops::i32_add(l308, 16i32))?;
                                                    ops::i32_store(vm, 0, l308, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l308, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l308, 12u32, 1i32)?;
                                                    l309 = l308;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l310 = s_i32_0;
                                                    ops::i32_store(vm, 0, l310, 0u32, l307)?;
                                                    ops::i32_store(vm, 0, l310, 4u32, l309)?;
                                                    l311 = l310;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l312 = s_i32_0;
                                                    ops::i32_store(vm, 0, l312, 0u32, l296)?;
                                                    ops::i32_store(vm, 0, l312, 4u32, l298)?;
                                                    ops::i32_store(vm, 0, l312, 8u32, l302)?;
                                                    ops::i32_store(vm, 0, l312, 12u32, l311)?;
                                                    l313 = l312;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                    l314 = s_i32_0;
                                                    ops::i32_store(vm, 0, l314, 0u32, l277)?;
                                                    ops::i32_store(vm, 0, l314, 4u32, l295)?;
                                                    ops::i32_store(vm, 0, l314, 8u32, l313)?;
                                                    l315 = l314;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    let __t2 = l315;
                                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t2);
                                                } else {
                                                    l316 = 115i64;
                                                    l317 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l318 = s_i32_1;
                                                    ops::i64_store(vm, 0, l318, 0u32, l316)?;
                                                    ops::i64_store(vm, 0, l318, 8u32, l317)?;
                                                    l319 = l318;
                                                    l320 = 116i64;
                                                    l321 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l322 = s_i32_1;
                                                    ops::i64_store(vm, 0, l322, 0u32, l320)?;
                                                    ops::i64_store(vm, 0, l322, 8u32, l321)?;
                                                    l323 = l322;
                                                    l324 = 100i64;
                                                    l325 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l326 = s_i32_1;
                                                    ops::i64_store(vm, 0, l326, 0u32, l324)?;
                                                    ops::i64_store(vm, 0, l326, 8u32, l325)?;
                                                    l327 = l326;
                                                    l328 = 47i64;
                                                    l329 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l330 = s_i32_1;
                                                    ops::i64_store(vm, 0, l330, 0u32, l328)?;
                                                    ops::i64_store(vm, 0, l330, 8u32, l329)?;
                                                    l331 = l330;
                                                    l332 = 114i64;
                                                    l333 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    vm.deduct_1(host)?;
                                                    l334 = s_i32_1;
                                                    ops::i64_store(vm, 0, l334, 0u32, l332)?;
                                                    ops::i64_store(vm, 0, l334, 8u32, l333)?;
                                                    l335 = l334;
                                                    l336 = 97i64;
                                                    l337 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l338 = s_i32_1;
                                                    ops::i64_store(vm, 0, l338, 0u32, l336)?;
                                                    ops::i64_store(vm, 0, l338, 8u32, l337)?;
                                                    l339 = l338;
                                                    l340 = 116i64;
                                                    l341 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l342 = s_i32_1;
                                                    ops::i64_store(vm, 0, l342, 0u32, l340)?;
                                                    ops::i64_store(vm, 0, l342, 8u32, l341)?;
                                                    l343 = l342;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                                    l344 = s_i32_1;
                                                    ops::i32_store(vm, 0, l344, 0u32, ops::i32_add(l344, 16i32))?;
                                                    ops::i32_store(vm, 0, l344, 4u32, 7i32)?;
                                                    ops::i32_store(vm, 0, l344, 8u32, 7i32)?;
                                                    ops::i32_store(vm, 0, l344, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l344, 16u32, l319)?;
                                                    ops::i32_store(vm, 0, l344, 20u32, l323)?;
                                                    ops::i32_store(vm, 0, l344, 24u32, l327)?;
                                                    ops::i32_store(vm, 0, l344, 28u32, l331)?;
                                                    ops::i32_store(vm, 0, l344, 32u32, l335)?;
                                                    ops::i32_store(vm, 0, l344, 36u32, l339)?;
                                                    ops::i32_store(vm, 0, l344, 40u32, l343)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l344, host)?;
                                                    'blk_10: {
                                                        if s_i32_0 != 0 {
                                                            l345 = 114i64;
                                                            l346 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l347 = s_i32_1;
                                                            ops::i64_store(vm, 0, l347, 0u32, l345)?;
                                                            ops::i64_store(vm, 0, l347, 8u32, l346)?;
                                                            l348 = l347;
                                                            l349 = 97i64;
                                                            l350 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l351 = s_i32_1;
                                                            ops::i64_store(vm, 0, l351, 0u32, l349)?;
                                                            ops::i64_store(vm, 0, l351, 8u32, l350)?;
                                                            l352 = l351;
                                                            l353 = 116i64;
                                                            l354 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l355 = s_i32_1;
                                                            ops::i64_store(vm, 0, l355, 0u32, l353)?;
                                                            ops::i64_store(vm, 0, l355, 8u32, l354)?;
                                                            l356 = l355;
                                                            l357 = 86i64;
                                                            l358 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l359 = s_i32_1;
                                                            ops::i64_store(vm, 0, l359, 0u32, l357)?;
                                                            ops::i64_store(vm, 0, l359, 8u32, l358)?;
                                                            l360 = l359;
                                                            l361 = 97i64;
                                                            l362 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l363 = s_i32_1;
                                                            ops::i64_store(vm, 0, l363, 0u32, l361)?;
                                                            ops::i64_store(vm, 0, l363, 8u32, l362)?;
                                                            l364 = l363;
                                                            l365 = 108i64;
                                                            l366 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l367 = s_i32_1;
                                                            ops::i64_store(vm, 0, l367, 0u32, l365)?;
                                                            ops::i64_store(vm, 0, l367, 8u32, l366)?;
                                                            l368 = l367;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                                                            l369 = s_i32_1;
                                                            ops::i32_store(vm, 0, l369, 0u32, ops::i32_add(l369, 16i32))?;
                                                            ops::i32_store(vm, 0, l369, 4u32, 6i32)?;
                                                            ops::i32_store(vm, 0, l369, 8u32, 6i32)?;
                                                            ops::i32_store(vm, 0, l369, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l369, 16u32, l348)?;
                                                            ops::i32_store(vm, 0, l369, 20u32, l352)?;
                                                            ops::i32_store(vm, 0, l369, 24u32, l356)?;
                                                            ops::i32_store(vm, 0, l369, 28u32, l360)?;
                                                            ops::i32_store(vm, 0, l369, 32u32, l364)?;
                                                            ops::i32_store(vm, 0, l369, 36u32, l368)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, l369, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_11: {
                                                        if s_i32_0 != 0 {
                                                            l370 = 9i32;
                                                            l371 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l372 = s_i32_0;
                                                            ops::i32_store(vm, 0, l372, 0u32, ops::i32_add(l372, 16i32))?;
                                                            ops::i32_store(vm, 0, l372, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l372, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l372, 12u32, 1i32)?;
                                                            l373 = l372;
                                                            l374 = 0i64;
                                                            l375 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l376 = s_i32_0;
                                                            ops::i64_store(vm, 0, l376, 0u32, l374)?;
                                                            ops::i64_store(vm, 0, l376, 8u32, l375)?;
                                                            l377 = l376;
                                                            l378 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l379 = s_i32_0;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store(vm, 0, l379, 0u32, ops::i32_add(l379, 16i32))?;
                                                            ops::i32_store(vm, 0, l379, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l379, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l379, 12u32, 1i32)?;
                                                            l380 = l379;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l381 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l381, 0u32, l378)?;
                                                            ops::i32_store(vm, 0, l381, 4u32, l380)?;
                                                            l382 = l381;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l383 = s_i32_0;
                                                            ops::i32_store(vm, 0, l383, 0u32, ops::i32_add(l383, 16i32))?;
                                                            ops::i32_store(vm, 0, l383, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l383, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l383, 12u32, 1i32)?;
                                                            l384 = l383;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l385 = s_i32_0;
                                                            ops::i32_store(vm, 0, l385, 0u32, l382)?;
                                                            ops::i32_store(vm, 0, l385, 4u32, l384)?;
                                                            l386 = l385;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l387 = s_i32_0;
                                                            ops::i32_store(vm, 0, l387, 0u32, l371)?;
                                                            ops::i32_store(vm, 0, l387, 4u32, l373)?;
                                                            ops::i32_store(vm, 0, l387, 8u32, l377)?;
                                                            ops::i32_store(vm, 0, l387, 12u32, l386)?;
                                                            l388 = l387;
                                                            l389 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l390 = s_i32_0;
                                                            ops::i32_store(vm, 0, l390, 0u32, ops::i32_add(l390, 16i32))?;
                                                            ops::i32_store(vm, 0, l390, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l390, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l390, 12u32, 1i32)?;
                                                            l391 = l390;
                                                            l392 = 0i64;
                                                            l393 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l394 = s_i32_0;
                                                            ops::i64_store(vm, 0, l394, 0u32, l392)?;
                                                            ops::i64_store(vm, 0, l394, 8u32, l393)?;
                                                            l395 = l394;
                                                            l396 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l397 = s_i32_0;
                                                            ops::i32_store(vm, 0, l397, 0u32, ops::i32_add(l397, 16i32))?;
                                                            ops::i32_store(vm, 0, l397, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l397, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l397, 12u32, 1i32)?;
                                                            l398 = l397;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l399 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l399, 0u32, l396)?;
                                                            ops::i32_store(vm, 0, l399, 4u32, l398)?;
                                                            l400 = l399;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l401 = s_i32_0;
                                                            ops::i32_store(vm, 0, l401, 0u32, ops::i32_add(l401, 16i32))?;
                                                            ops::i32_store(vm, 0, l401, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l401, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l401, 12u32, 1i32)?;
                                                            l402 = l401;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l403 = s_i32_0;
                                                            ops::i32_store(vm, 0, l403, 0u32, l400)?;
                                                            ops::i32_store(vm, 0, l403, 4u32, l402)?;
                                                            l404 = l403;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l405 = s_i32_0;
                                                            ops::i32_store(vm, 0, l405, 0u32, l389)?;
                                                            ops::i32_store(vm, 0, l405, 4u32, l391)?;
                                                            ops::i32_store(vm, 0, l405, 8u32, l395)?;
                                                            ops::i32_store(vm, 0, l405, 12u32, l404)?;
                                                            l406 = l405;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l407 = s_i32_0;
                                                            ops::i32_store(vm, 0, l407, 0u32, l370)?;
                                                            ops::i32_store(vm, 0, l407, 4u32, l388)?;
                                                            ops::i32_store(vm, 0, l407, 8u32, l406)?;
                                                            l408 = l407;
                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                            let __t3 = l408;
                                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t3);
                                                        } else {
                                                            l409 = 115i64;
                                                            l410 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l411 = s_i32_1;
                                                            ops::i64_store(vm, 0, l411, 0u32, l409)?;
                                                            ops::i64_store(vm, 0, l411, 8u32, l410)?;
                                                            l412 = l411;
                                                            l413 = 116i64;
                                                            l414 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l415 = s_i32_1;
                                                            ops::i64_store(vm, 0, l415, 0u32, l413)?;
                                                            ops::i64_store(vm, 0, l415, 8u32, l414)?;
                                                            l416 = l415;
                                                            l417 = 100i64;
                                                            l418 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l419 = s_i32_1;
                                                            ops::i64_store(vm, 0, l419, 0u32, l417)?;
                                                            ops::i64_store(vm, 0, l419, 8u32, l418)?;
                                                            l420 = l419;
                                                            vm.deduct_1(host)?;
                                                            l421 = 47i64;
                                                            l422 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l423 = s_i32_1;
                                                            ops::i64_store(vm, 0, l423, 0u32, l421)?;
                                                            ops::i64_store(vm, 0, l423, 8u32, l422)?;
                                                            l424 = l423;
                                                            l425 = 100i64;
                                                            l426 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l427 = s_i32_1;
                                                            ops::i64_store(vm, 0, l427, 0u32, l425)?;
                                                            ops::i64_store(vm, 0, l427, 8u32, l426)?;
                                                            l428 = l427;
                                                            l429 = 99i64;
                                                            l430 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l431 = s_i32_1;
                                                            ops::i64_store(vm, 0, l431, 0u32, l429)?;
                                                            ops::i64_store(vm, 0, l431, 8u32, l430)?;
                                                            l432 = l431;
                                                            l433 = 95i64;
                                                            l434 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l435 = s_i32_1;
                                                            ops::i64_store(vm, 0, l435, 0u32, l433)?;
                                                            ops::i64_store(vm, 0, l435, 8u32, l434)?;
                                                            l436 = l435;
                                                            l437 = 118i64;
                                                            l438 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l439 = s_i32_1;
                                                            ops::i64_store(vm, 0, l439, 0u32, l437)?;
                                                            ops::i64_store(vm, 0, l439, 8u32, l438)?;
                                                            l440 = l439;
                                                            l441 = 97i64;
                                                            l442 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l443 = s_i32_1;
                                                            ops::i64_store(vm, 0, l443, 0u32, l441)?;
                                                            ops::i64_store(vm, 0, l443, 8u32, l442)?;
                                                            l444 = l443;
                                                            l445 = 108i64;
                                                            l446 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l447 = s_i32_1;
                                                            ops::i64_store(vm, 0, l447, 0u32, l445)?;
                                                            ops::i64_store(vm, 0, l447, 8u32, l446)?;
                                                            l448 = l447;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
                                                            l449 = s_i32_1;
                                                            ops::i32_store(vm, 0, l449, 0u32, ops::i32_add(l449, 16i32))?;
                                                            ops::i32_store(vm, 0, l449, 4u32, 10i32)?;
                                                            ops::i32_store(vm, 0, l449, 8u32, 10i32)?;
                                                            ops::i32_store(vm, 0, l449, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l449, 16u32, l412)?;
                                                            ops::i32_store(vm, 0, l449, 20u32, l416)?;
                                                            ops::i32_store(vm, 0, l449, 24u32, l420)?;
                                                            ops::i32_store(vm, 0, l449, 28u32, l424)?;
                                                            ops::i32_store(vm, 0, l449, 32u32, l428)?;
                                                            ops::i32_store(vm, 0, l449, 36u32, l432)?;
                                                            ops::i32_store(vm, 0, l449, 40u32, l436)?;
                                                            ops::i32_store(vm, 0, l449, 44u32, l440)?;
                                                            ops::i32_store(vm, 0, l449, 48u32, l444)?;
                                                            ops::i32_store(vm, 0, l449, 52u32, l448)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l449, host)?;
                                                            'blk_12: {
                                                                if s_i32_0 != 0 {
                                                                    l450 = 100i64;
                                                                    l451 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l452 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l452, 0u32, l450)?;
                                                                    ops::i64_store(vm, 0, l452, 8u32, l451)?;
                                                                    l453 = l452;
                                                                    l454 = 99i64;
                                                                    l455 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l456 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l456, 0u32, l454)?;
                                                                    ops::i64_store(vm, 0, l456, 8u32, l455)?;
                                                                    l457 = l456;
                                                                    l458 = 86i64;
                                                                    l459 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l460 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l460, 0u32, l458)?;
                                                                    ops::i64_store(vm, 0, l460, 8u32, l459)?;
                                                                    l461 = l460;
                                                                    l462 = 97i64;
                                                                    l463 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l464 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l464, 0u32, l462)?;
                                                                    ops::i64_store(vm, 0, l464, 8u32, l463)?;
                                                                    l465 = l464;
                                                                    l466 = 108i64;
                                                                    l467 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l468 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l468, 0u32, l466)?;
                                                                    ops::i64_store(vm, 0, l468, 8u32, l467)?;
                                                                    l469 = l468;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                                                                    l470 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l470, 0u32, ops::i32_add(l470, 16i32))?;
                                                                    ops::i32_store(vm, 0, l470, 4u32, 5i32)?;
                                                                    ops::i32_store(vm, 0, l470, 8u32, 5i32)?;
                                                                    ops::i32_store(vm, 0, l470, 12u32, 1i32)?;
                                                                    ops::i32_store(vm, 0, l470, 16u32, l453)?;
                                                                    ops::i32_store(vm, 0, l470, 20u32, l457)?;
                                                                    ops::i32_store(vm, 0, l470, 24u32, l461)?;
                                                                    vm.deduct_1(host)?;
                                                                    ops::i32_store(vm, 0, l470, 28u32, l465)?;
                                                                    ops::i32_store(vm, 0, l470, 32u32, l469)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, l470, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_13: {
                                                                if s_i32_0 != 0 {
                                                                    l471 = 10i32;
                                                                    l472 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l473 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l473, 0u32, ops::i32_add(l473, 16i32))?;
                                                                    ops::i32_store(vm, 0, l473, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l473, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l473, 12u32, 1i32)?;
                                                                    l474 = l473;
                                                                    l475 = 0i64;
                                                                    l476 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l477 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l477, 0u32, l475)?;
                                                                    ops::i64_store(vm, 0, l477, 8u32, l476)?;
                                                                    l478 = l477;
                                                                    l479 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l480 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l480, 0u32, ops::i32_add(l480, 16i32))?;
                                                                    ops::i32_store(vm, 0, l480, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l480, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l480, 12u32, 1i32)?;
                                                                    l481 = l480;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                    l482 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l482, 0u32, l479)?;
                                                                    ops::i32_store(vm, 0, l482, 4u32, l481)?;
                                                                    l483 = l482;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l484 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l484, 0u32, ops::i32_add(l484, 16i32))?;
                                                                    ops::i32_store(vm, 0, l484, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l484, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l484, 12u32, 1i32)?;
                                                                    l485 = l484;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                    l486 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l486, 0u32, l483)?;
                                                                    ops::i32_store(vm, 0, l486, 4u32, l485)?;
                                                                    l487 = l486;
                                                                    vm.deduct_1(host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l488 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l488, 0u32, l472)?;
                                                                    ops::i32_store(vm, 0, l488, 4u32, l474)?;
                                                                    ops::i32_store(vm, 0, l488, 8u32, l478)?;
                                                                    ops::i32_store(vm, 0, l488, 12u32, l487)?;
                                                                    l489 = l488;
                                                                    l490 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l491 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l491, 0u32, ops::i32_add(l491, 16i32))?;
                                                                    ops::i32_store(vm, 0, l491, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l491, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l491, 12u32, 1i32)?;
                                                                    l492 = l491;
                                                                    l493 = 0i64;
                                                                    l494 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l495 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l495, 0u32, l493)?;
                                                                    ops::i64_store(vm, 0, l495, 8u32, l494)?;
                                                                    l496 = l495;
                                                                    l497 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l498 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l498, 0u32, ops::i32_add(l498, 16i32))?;
                                                                    ops::i32_store(vm, 0, l498, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l498, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l498, 12u32, 1i32)?;
                                                                    l499 = l498;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                    l500 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l500, 0u32, l497)?;
                                                                    ops::i32_store(vm, 0, l500, 4u32, l499)?;
                                                                    l501 = l500;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l502 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l502, 0u32, ops::i32_add(l502, 16i32))?;
                                                                    ops::i32_store(vm, 0, l502, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l502, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l502, 12u32, 1i32)?;
                                                                    l503 = l502;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                                    l504 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l504, 0u32, l501)?;
                                                                    ops::i32_store(vm, 0, l504, 4u32, l503)?;
                                                                    l505 = l504;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l506 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l506, 0u32, l490)?;
                                                                    ops::i32_store(vm, 0, l506, 4u32, l492)?;
                                                                    ops::i32_store(vm, 0, l506, 8u32, l496)?;
                                                                    ops::i32_store(vm, 0, l506, 12u32, l505)?;
                                                                    l507 = l506;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                                    l508 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l508, 0u32, l471)?;
                                                                    ops::i32_store(vm, 0, l508, 4u32, l489)?;
                                                                    ops::i32_store(vm, 0, l508, 8u32, l507)?;
                                                                    l509 = l508;
                                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                    let __t4 = l509;
                                                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t4);
                                                                } else {
                                                                    s_i32_0 = l0;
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
                } else {
                    s_i32_0 = l0;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            'blk_14: {
                if ops::i32_eq(s_i32_0, 18i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                    l510 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                    l511 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l511, 0u32)?;
                    l512 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l511, 4u32)?;
                    l513 = s_i32_0;
                    l514 = 0i32;
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l514, l513) != 0 {
                                break 'blk_15;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l512, ops::i32_mul(l514, 4i32)), 0u32)?;
                            l515 = s_i32_0;
                            'blk_17: {
                                vm.enter_call()?;
                                let __call_res = Self::f_bc492eebb0b9(vm, dispatch, g_map, c_map, l515, host);
                                vm.exit_call();
                                s_i32_1 = __call_res?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l510, s_i32_1, host)?;
                            }
                            l514 = ops::i32_add(l514, 1i32);
                            continue 'blk_16;
                            break 'blk_16;
                        }
                    }
                    l516 = 18i32;
                    l517 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l518 = s_i32_0;
                    ops::i32_store(vm, 0, l518, 0u32, ops::i32_add(l518, 16i32))?;
                    ops::i32_store(vm, 0, l518, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l518, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l518, 12u32, 1i32)?;
                    l519 = l518;
                    l520 = 0i64;
                    l521 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l522 = s_i32_0;
                    ops::i64_store(vm, 0, l522, 0u32, l520)?;
                    ops::i64_store(vm, 0, l522, 8u32, l521)?;
                    l523 = l522;
                    l524 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l525 = s_i32_0;
                    ops::i32_store(vm, 0, l525, 0u32, ops::i32_add(l525, 16i32))?;
                    ops::i32_store(vm, 0, l525, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l525, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l525, 12u32, 1i32)?;
                    l526 = l525;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l527 = s_i32_0;
                    ops::i32_store8(vm, 0, l527, 0u32, l524)?;
                    ops::i32_store(vm, 0, l527, 4u32, l526)?;
                    l528 = l527;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l529 = s_i32_0;
                    ops::i32_store(vm, 0, l529, 0u32, ops::i32_add(l529, 16i32))?;
                    ops::i32_store(vm, 0, l529, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l529, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l529, 12u32, 1i32)?;
                    l530 = l529;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l531 = s_i32_0;
                    ops::i32_store(vm, 0, l531, 0u32, l528)?;
                    ops::i32_store(vm, 0, l531, 4u32, l530)?;
                    l532 = l531;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l533 = s_i32_0;
                    ops::i32_store(vm, 0, l533, 0u32, l517)?;
                    ops::i32_store(vm, 0, l533, 4u32, l519)?;
                    ops::i32_store(vm, 0, l533, 8u32, l523)?;
                    ops::i32_store(vm, 0, l533, 12u32, l532)?;
                    l534 = l533;
                    l535 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l536 = s_i32_0;
                    ops::i32_store(vm, 0, l536, 0u32, ops::i32_add(l536, 16i32))?;
                    ops::i32_store(vm, 0, l536, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l536, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l536, 12u32, 1i32)?;
                    l537 = l536;
                    l538 = 0i64;
                    l539 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l540 = s_i32_0;
                    ops::i64_store(vm, 0, l540, 0u32, l538)?;
                    ops::i64_store(vm, 0, l540, 8u32, l539)?;
                    l541 = l540;
                    l542 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l543 = s_i32_0;
                    ops::i32_store(vm, 0, l543, 0u32, ops::i32_add(l543, 16i32))?;
                    ops::i32_store(vm, 0, l543, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l543, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l543, 12u32, 1i32)?;
                    l544 = l543;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l545 = s_i32_0;
                    ops::i32_store8(vm, 0, l545, 0u32, l542)?;
                    ops::i32_store(vm, 0, l545, 4u32, l544)?;
                    l546 = l545;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l547 = s_i32_0;
                    ops::i32_store(vm, 0, l547, 0u32, ops::i32_add(l547, 16i32))?;
                    ops::i32_store(vm, 0, l547, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l547, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l547, 12u32, 1i32)?;
                    l548 = l547;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l549 = s_i32_0;
                    ops::i32_store(vm, 0, l549, 0u32, l546)?;
                    ops::i32_store(vm, 0, l549, 4u32, l548)?;
                    l550 = l549;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l551 = s_i32_0;
                    ops::i32_store(vm, 0, l551, 0u32, l535)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l551, 4u32, l537)?;
                    ops::i32_store(vm, 0, l551, 8u32, l541)?;
                    ops::i32_store(vm, 0, l551, 12u32, l550)?;
                    l552 = l551;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l553 = s_i32_0;
                    ops::i32_store(vm, 0, l553, 0u32, l516)?;
                    ops::i32_store(vm, 0, l553, 4u32, l534)?;
                    ops::i32_store(vm, 0, l553, 8u32, l552)?;
                    l554 = l553;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l510, host)?;
                    l555 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l556 = s_i32_0;
                    ops::i32_store(vm, 0, l556, 0u32, l554)?;
                    ops::i32_store(vm, 0, l556, 4u32, l555)?;
                    s_i32_0 = l556;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                    'blk_18: {
                        if ops::i32_eq(s_i32_0, 22i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                            l557 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                            l558 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l558, 0u32)?;
                            l559 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l558, 4u32)?;
                            l560 = s_i32_0;
                            l561 = 0i32;
                            'blk_19: {
                                'blk_20: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l561, l560) != 0 {
                                        break 'blk_19;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l559, ops::i32_mul(l561, 4i32)), 0u32)?;
                                    l562 = s_i32_0;
                                    'blk_21: {
                                        vm.enter_call()?;
                                        let __call_res = Self::f_bc492eebb0b9(vm, dispatch, g_map, c_map, l562, host);
                                        vm.exit_call();
                                        s_i32_1 = __call_res?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l557, s_i32_1, host)?;
                                    }
                                    l561 = ops::i32_add(l561, 1i32);
                                    continue 'blk_20;
                                    break 'blk_20;
                                }
                            }
                            l563 = 22i32;
                            l564 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l565 = s_i32_0;
                            ops::i32_store(vm, 0, l565, 0u32, ops::i32_add(l565, 16i32))?;
                            ops::i32_store(vm, 0, l565, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l565, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l565, 12u32, 1i32)?;
                            l566 = l565;
                            l567 = 0i64;
                            l568 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l569 = s_i32_0;
                            ops::i64_store(vm, 0, l569, 0u32, l567)?;
                            ops::i64_store(vm, 0, l569, 8u32, l568)?;
                            l570 = l569;
                            l571 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l572 = s_i32_0;
                            ops::i32_store(vm, 0, l572, 0u32, ops::i32_add(l572, 16i32))?;
                            ops::i32_store(vm, 0, l572, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l572, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l572, 12u32, 1i32)?;
                            l573 = l572;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l574 = s_i32_0;
                            ops::i32_store8(vm, 0, l574, 0u32, l571)?;
                            ops::i32_store(vm, 0, l574, 4u32, l573)?;
                            l575 = l574;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l576 = s_i32_0;
                            ops::i32_store(vm, 0, l576, 0u32, ops::i32_add(l576, 16i32))?;
                            ops::i32_store(vm, 0, l576, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l576, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l576, 12u32, 1i32)?;
                            l577 = l576;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l578 = s_i32_0;
                            ops::i32_store(vm, 0, l578, 0u32, l575)?;
                            ops::i32_store(vm, 0, l578, 4u32, l577)?;
                            l579 = l578;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l580 = s_i32_0;
                            ops::i32_store(vm, 0, l580, 0u32, l564)?;
                            ops::i32_store(vm, 0, l580, 4u32, l566)?;
                            ops::i32_store(vm, 0, l580, 8u32, l570)?;
                            ops::i32_store(vm, 0, l580, 12u32, l579)?;
                            l581 = l580;
                            l582 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l583 = s_i32_0;
                            ops::i32_store(vm, 0, l583, 0u32, ops::i32_add(l583, 16i32))?;
                            ops::i32_store(vm, 0, l583, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l583, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l583, 12u32, 1i32)?;
                            l584 = l583;
                            l585 = 0i64;
                            l586 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l587 = s_i32_0;
                            ops::i64_store(vm, 0, l587, 0u32, l585)?;
                            ops::i64_store(vm, 0, l587, 8u32, l586)?;
                            l588 = l587;
                            l589 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l590 = s_i32_0;
                            ops::i32_store(vm, 0, l590, 0u32, ops::i32_add(l590, 16i32))?;
                            ops::i32_store(vm, 0, l590, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l590, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l590, 12u32, 1i32)?;
                            l591 = l590;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l592 = s_i32_0;
                            ops::i32_store8(vm, 0, l592, 0u32, l589)?;
                            ops::i32_store(vm, 0, l592, 4u32, l591)?;
                            l593 = l592;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l594 = s_i32_0;
                            ops::i32_store(vm, 0, l594, 0u32, ops::i32_add(l594, 16i32))?;
                            ops::i32_store(vm, 0, l594, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l594, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l594, 12u32, 1i32)?;
                            l595 = l594;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l596 = s_i32_0;
                            ops::i32_store(vm, 0, l596, 0u32, l593)?;
                            ops::i32_store(vm, 0, l596, 4u32, l595)?;
                            l597 = l596;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            vm.deduct_1(host)?;
                            l598 = s_i32_0;
                            ops::i32_store(vm, 0, l598, 0u32, l582)?;
                            ops::i32_store(vm, 0, l598, 4u32, l584)?;
                            ops::i32_store(vm, 0, l598, 8u32, l588)?;
                            ops::i32_store(vm, 0, l598, 12u32, l597)?;
                            l599 = l598;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l600 = s_i32_0;
                            ops::i32_store(vm, 0, l600, 0u32, l563)?;
                            ops::i32_store(vm, 0, l600, 4u32, l581)?;
                            ops::i32_store(vm, 0, l600, 8u32, l599)?;
                            l601 = l600;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l557, host)?;
                            l602 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l603 = s_i32_0;
                            ops::i32_store(vm, 0, l603, 0u32, l601)?;
                            ops::i32_store(vm, 0, l603, 4u32, l602)?;
                            s_i32_0 = l603;
                        } else {
                            s_i32_0 = l0;
                        }
                    }
                }
            }
        }
    }
    l604 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l604));
    }

    #[inline(never)]
    pub fn f_bc492eebb0b9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_bc492eebb0b9_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2820b0dbf584(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 8u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            'blk_2: {
                if ops::i64_gt_u(l2, 0i64) != 0 {
                    s_i64_0 = ops::i64_sub(l2, 1i64);
                } else {
                    s_i64_0 = 0i64;
                }
            }
        } else {
            s_i64_0 = l2;
        }
    }
    l3 = s_i64_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_78af10ebd328(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l35: i64 = 0i64;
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
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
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
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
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
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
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
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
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
    let mut l174: i64 = 0i64;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i64 = 0i64;
    let mut l184: i64 = 0i64;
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
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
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
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i32 = 0i32;
    let mut l230: i64 = 0i64;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i64 = 0i64;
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
    let mut l257: i64 = 0i64;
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
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i64 = 0i64;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i64 = 0i64;
    let mut l294: i64 = 0i64;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i64 = 0i64;
    let mut l312: i64 = 0i64;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 8u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = ops::i64_extend_i32_u(s_i32_0);
            'blk_2: {
                if ops::i64_eq(l4, 0i64) != 0 {
                    l5 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l5);
                } else {
                }
            }
            l6 = l3;
            l7 = ops::i64_sub(l4, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l6, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    l12 = 0i32;
                    l13 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    l15 = l14;
                    l16 = 0i64;
                    l17 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    l19 = l18;
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l20)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    l24 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, l24)?;
                    ops::i32_store(vm, 0, l27, 4u32, l26)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, l13)?;
                    ops::i32_store(vm, 0, l29, 4u32, l15)?;
                    ops::i32_store(vm, 0, l29, 8u32, l19)?;
                    ops::i32_store(vm, 0, l29, 12u32, l28)?;
                    l30 = l29;
                    l31 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    l34 = 0i64;
                    l35 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l38)?;
                    ops::i32_store(vm, 0, l41, 4u32, l40)?;
                    l42 = l41;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    l44 = l43;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l42)?;
                    ops::i32_store(vm, 0, l45, 4u32, l44)?;
                    l46 = l45;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l47 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l47, 0u32, l31)?;
                    ops::i32_store(vm, 0, l47, 4u32, l33)?;
                    ops::i32_store(vm, 0, l47, 8u32, l37)?;
                    ops::i32_store(vm, 0, l47, 12u32, l46)?;
                    l48 = l47;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, l12)?;
                    ops::i32_store(vm, 0, l49, 4u32, l30)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    l52 = l51;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, l50)?;
                    ops::i32_store(vm, 0, l53, 4u32, l52)?;
                    l54 = l53;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store8(vm, 0, l55, 0u32, l11)?;
                    ops::i32_store(vm, 0, l55, 4u32, l54)?;
                    s_i32_0 = l55;
                }
            }
            l56 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
                    l57 = s_i32_0;
                    s_i32_0 = l57;
                } else {
                    l58 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l58);
                }
            }
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, 18i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                    l61 = s_i32_0;
                    l62 = 0i64;
                    s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
                    'blk_6: {
                        if ops::i64_lt_u(l62, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l63 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l61, l62, host)?;
                            l64 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store8(vm, 0, l65, 0u32, l63)?;
                            ops::i32_store(vm, 0, l65, 4u32, l64)?;
                            s_i32_0 = l65;
                        } else {
                            l66 = 0i32;
                            l67 = 0i32;
                            l68 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            l70 = l69;
                            l71 = 0i64;
                            l72 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l73 = s_i32_0;
                            ops::i64_store(vm, 0, l73, 0u32, l71)?;
                            ops::i64_store(vm, 0, l73, 8u32, l72)?;
                            l74 = l73;
                            l75 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l76 = s_i32_0;
                            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                            l77 = l76;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store8(vm, 0, l78, 0u32, l75)?;
                            ops::i32_store(vm, 0, l78, 4u32, l77)?;
                            l79 = l78;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            l81 = l80;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l82 = s_i32_0;
                            ops::i32_store(vm, 0, l82, 0u32, l79)?;
                            ops::i32_store(vm, 0, l82, 4u32, l81)?;
                            l83 = l82;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l84 = s_i32_0;
                            ops::i32_store(vm, 0, l84, 0u32, l68)?;
                            ops::i32_store(vm, 0, l84, 4u32, l70)?;
                            ops::i32_store(vm, 0, l84, 8u32, l74)?;
                            ops::i32_store(vm, 0, l84, 12u32, l83)?;
                            l85 = l84;
                            l86 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                            l88 = l87;
                            l89 = 0i64;
                            l90 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l91 = s_i32_0;
                            ops::i64_store(vm, 0, l91, 0u32, l89)?;
                            ops::i64_store(vm, 0, l91, 8u32, l90)?;
                            l92 = l91;
                            l93 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            vm.deduct_1(host)?;
                            l94 = s_i32_0;
                            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                            l95 = l94;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l96 = s_i32_0;
                            ops::i32_store8(vm, 0, l96, 0u32, l93)?;
                            ops::i32_store(vm, 0, l96, 4u32, l95)?;
                            l97 = l96;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                            l99 = l98;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l100 = s_i32_0;
                            ops::i32_store(vm, 0, l100, 0u32, l97)?;
                            ops::i32_store(vm, 0, l100, 4u32, l99)?;
                            l101 = l100;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l102 = s_i32_0;
                            ops::i32_store(vm, 0, l102, 0u32, l86)?;
                            ops::i32_store(vm, 0, l102, 4u32, l88)?;
                            ops::i32_store(vm, 0, l102, 8u32, l92)?;
                            ops::i32_store(vm, 0, l102, 12u32, l101)?;
                            l103 = l102;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, l67)?;
                            ops::i32_store(vm, 0, l104, 4u32, l85)?;
                            ops::i32_store(vm, 0, l104, 8u32, l103)?;
                            l105 = l104;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                            l107 = l106;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, l105)?;
                            ops::i32_store(vm, 0, l108, 4u32, l107)?;
                            l109 = l108;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store8(vm, 0, l110, 0u32, l66)?;
                            ops::i32_store(vm, 0, l110, 4u32, l109)?;
                            s_i32_0 = l110;
                        }
                    }
                    l111 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                            l112 = s_i32_0;
                            s_i32_0 = l112;
                        } else {
                            l113 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l113);
                        }
                    }
                } else {
                    l114 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l114);
                }
            }
            l115 = s_i32_0;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
            l116 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(ops::i64_extend_i32_u(s_i32_0), l116) != 0 {
                    l117 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l117);
                } else {
                }
            }
            l118 = 0i64;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l118, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_9;
                    }
                    l119 = l1;
                    l120 = l118;
                    s_i32_1 = ops::i32_load(vm, 0, l119, 4u32)?;
                    'blk_11: {
                        if ops::i64_lt_u(l120, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l121 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l119, l120, host)?;
                            l122 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l123 = s_i32_0;
                            ops::i32_store8(vm, 0, l123, 0u32, l121)?;
                            ops::i32_store(vm, 0, l123, 4u32, l122)?;
                            s_i32_0 = l123;
                        } else {
                            l124 = 0i32;
                            l125 = 0i32;
                            l126 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l127 = s_i32_0;
                            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                            l128 = l127;
                            l129 = 0i64;
                            l130 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l131 = s_i32_0;
                            ops::i64_store(vm, 0, l131, 0u32, l129)?;
                            ops::i64_store(vm, 0, l131, 8u32, l130)?;
                            l132 = l131;
                            l133 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l134 = s_i32_0;
                            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
                            ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
                            l135 = l134;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l136 = s_i32_0;
                            ops::i32_store8(vm, 0, l136, 0u32, l133)?;
                            ops::i32_store(vm, 0, l136, 4u32, l135)?;
                            l137 = l136;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l138 = s_i32_0;
                            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                            l139 = l138;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l140 = s_i32_0;
                            ops::i32_store(vm, 0, l140, 0u32, l137)?;
                            ops::i32_store(vm, 0, l140, 4u32, l139)?;
                            l141 = l140;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l142 = s_i32_0;
                            ops::i32_store(vm, 0, l142, 0u32, l126)?;
                            ops::i32_store(vm, 0, l142, 4u32, l128)?;
                            ops::i32_store(vm, 0, l142, 8u32, l132)?;
                            ops::i32_store(vm, 0, l142, 12u32, l141)?;
                            l143 = l142;
                            l144 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l145 = s_i32_0;
                            ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                            ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                            l146 = l145;
                            l147 = 0i64;
                            l148 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l149 = s_i32_0;
                            ops::i64_store(vm, 0, l149, 0u32, l147)?;
                            ops::i64_store(vm, 0, l149, 8u32, l148)?;
                            l150 = l149;
                            l151 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l152 = s_i32_0;
                            ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
                            ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
                            l153 = l152;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l154 = s_i32_0;
                            ops::i32_store8(vm, 0, l154, 0u32, l151)?;
                            ops::i32_store(vm, 0, l154, 4u32, l153)?;
                            l155 = l154;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l156 = s_i32_0;
                            ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                            ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                            l157 = l156;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l158 = s_i32_0;
                            ops::i32_store(vm, 0, l158, 0u32, l155)?;
                            ops::i32_store(vm, 0, l158, 4u32, l157)?;
                            l159 = l158;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l160 = s_i32_0;
                            ops::i32_store(vm, 0, l160, 0u32, l144)?;
                            ops::i32_store(vm, 0, l160, 4u32, l146)?;
                            ops::i32_store(vm, 0, l160, 8u32, l150)?;
                            ops::i32_store(vm, 0, l160, 12u32, l159)?;
                            l161 = l160;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l162 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l162, 0u32, l125)?;
                            ops::i32_store(vm, 0, l162, 4u32, l143)?;
                            ops::i32_store(vm, 0, l162, 8u32, l161)?;
                            l163 = l162;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l164 = s_i32_0;
                            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                            ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                            l165 = l164;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l166 = s_i32_0;
                            ops::i32_store(vm, 0, l166, 0u32, l163)?;
                            ops::i32_store(vm, 0, l166, 4u32, l165)?;
                            l167 = l166;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l168 = s_i32_0;
                            ops::i32_store8(vm, 0, l168, 0u32, l124)?;
                            ops::i32_store(vm, 0, l168, 4u32, l167)?;
                            s_i32_0 = l168;
                        }
                    }
                    l169 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l169, 0u32)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l169, 4u32)?;
                            l170 = s_i32_0;
                            s_i32_0 = l170;
                        } else {
                            l171 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l171);
                        }
                    }
                    l172 = s_i32_0;
                    'blk_13: {
                        if ops::i64_lt_u(l118, l116) != 0 {
                            l173 = l3;
                            l174 = l118;
                            s_i32_1 = ops::i32_load(vm, 0, l173, 4u32)?;
                            'blk_14: {
                                if ops::i64_lt_u(l174, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l175 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l173, l174, host)?;
                                    l176 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l177 = s_i32_0;
                                    ops::i32_store8(vm, 0, l177, 0u32, l175)?;
                                    ops::i32_store(vm, 0, l177, 4u32, l176)?;
                                    s_i32_0 = l177;
                                } else {
                                    l178 = 0i32;
                                    l179 = 0i32;
                                    l180 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l181 = s_i32_0;
                                    ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
                                    ops::i32_store(vm, 0, l181, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l181, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
                                    l182 = l181;
                                    l183 = 0i64;
                                    l184 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l185 = s_i32_0;
                                    ops::i64_store(vm, 0, l185, 0u32, l183)?;
                                    ops::i64_store(vm, 0, l185, 8u32, l184)?;
                                    l186 = l185;
                                    l187 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l188 = s_i32_0;
                                    ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                                    ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                                    l189 = l188;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l190 = s_i32_0;
                                    ops::i32_store8(vm, 0, l190, 0u32, l187)?;
                                    ops::i32_store(vm, 0, l190, 4u32, l189)?;
                                    l191 = l190;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l192 = s_i32_0;
                                    ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                                    ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                                    l193 = l192;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l194 = s_i32_0;
                                    ops::i32_store(vm, 0, l194, 0u32, l191)?;
                                    ops::i32_store(vm, 0, l194, 4u32, l193)?;
                                    l195 = l194;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l196 = s_i32_0;
                                    ops::i32_store(vm, 0, l196, 0u32, l180)?;
                                    ops::i32_store(vm, 0, l196, 4u32, l182)?;
                                    ops::i32_store(vm, 0, l196, 8u32, l186)?;
                                    ops::i32_store(vm, 0, l196, 12u32, l195)?;
                                    l197 = l196;
                                    l198 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l199 = s_i32_0;
                                    ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
                                    ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
                                    l200 = l199;
                                    l201 = 0i64;
                                    l202 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l203 = s_i32_0;
                                    ops::i64_store(vm, 0, l203, 0u32, l201)?;
                                    ops::i64_store(vm, 0, l203, 8u32, l202)?;
                                    l204 = l203;
                                    l205 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l206 = s_i32_0;
                                    ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
                                    ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
                                    l207 = l206;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l208 = s_i32_0;
                                    ops::i32_store8(vm, 0, l208, 0u32, l205)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l208, 4u32, l207)?;
                                    l209 = l208;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l210 = s_i32_0;
                                    ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
                                    ops::i32_store(vm, 0, l210, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l210, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
                                    l211 = l210;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l212 = s_i32_0;
                                    ops::i32_store(vm, 0, l212, 0u32, l209)?;
                                    ops::i32_store(vm, 0, l212, 4u32, l211)?;
                                    l213 = l212;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l214 = s_i32_0;
                                    ops::i32_store(vm, 0, l214, 0u32, l198)?;
                                    ops::i32_store(vm, 0, l214, 4u32, l200)?;
                                    ops::i32_store(vm, 0, l214, 8u32, l204)?;
                                    ops::i32_store(vm, 0, l214, 12u32, l213)?;
                                    l215 = l214;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l216 = s_i32_0;
                                    ops::i32_store(vm, 0, l216, 0u32, l179)?;
                                    ops::i32_store(vm, 0, l216, 4u32, l197)?;
                                    ops::i32_store(vm, 0, l216, 8u32, l215)?;
                                    l217 = l216;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l218 = s_i32_0;
                                    ops::i32_store(vm, 0, l218, 0u32, ops::i32_add(l218, 16i32))?;
                                    ops::i32_store(vm, 0, l218, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l218, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l218, 12u32, 1i32)?;
                                    l219 = l218;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l220 = s_i32_0;
                                    ops::i32_store(vm, 0, l220, 0u32, l217)?;
                                    ops::i32_store(vm, 0, l220, 4u32, l219)?;
                                    l221 = l220;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l222 = s_i32_0;
                                    ops::i32_store8(vm, 0, l222, 0u32, l178)?;
                                    ops::i32_store(vm, 0, l222, 4u32, l221)?;
                                    s_i32_0 = l222;
                                }
                            }
                            l223 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l223, 0u32)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l223, 4u32)?;
                                    l224 = s_i32_0;
                                    s_i32_0 = l224;
                                } else {
                                    s_i32_0 = l115;
                                }
                            }
                        } else {
                            s_i32_0 = l115;
                        }
                    }
                    l225 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l172, l225, host)?;
                    'blk_16: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l226 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l226);
                        } else {
                        }
                    }
                    l118 = ops::i64_add(l118, 1i64);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_17: {
                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l227 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l227);
                } else {
                }
            }
            l228 = 0i64;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l228, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_18;
                    }
                    l229 = l1;
                    l230 = l228;
                    s_i32_1 = ops::i32_load(vm, 0, l229, 4u32)?;
                    'blk_20: {
                        if ops::i64_lt_u(l230, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l231 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l229, l230, host)?;
                            l232 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l233 = s_i32_0;
                            ops::i32_store8(vm, 0, l233, 0u32, l231)?;
                            ops::i32_store(vm, 0, l233, 4u32, l232)?;
                            s_i32_0 = l233;
                        } else {
                            l234 = 0i32;
                            l235 = 0i32;
                            l236 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l237 = s_i32_0;
                            ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
                            ops::i32_store(vm, 0, l237, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l237, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
                            l238 = l237;
                            l239 = 0i64;
                            l240 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l241 = s_i32_0;
                            ops::i64_store(vm, 0, l241, 0u32, l239)?;
                            ops::i64_store(vm, 0, l241, 8u32, l240)?;
                            l242 = l241;
                            l243 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l244 = s_i32_0;
                            ops::i32_store(vm, 0, l244, 0u32, ops::i32_add(l244, 16i32))?;
                            ops::i32_store(vm, 0, l244, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l244, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l244, 12u32, 1i32)?;
                            l245 = l244;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l246 = s_i32_0;
                            ops::i32_store8(vm, 0, l246, 0u32, l243)?;
                            ops::i32_store(vm, 0, l246, 4u32, l245)?;
                            l247 = l246;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l248 = s_i32_0;
                            ops::i32_store(vm, 0, l248, 0u32, ops::i32_add(l248, 16i32))?;
                            ops::i32_store(vm, 0, l248, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l248, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l248, 12u32, 1i32)?;
                            l249 = l248;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l250 = s_i32_0;
                            ops::i32_store(vm, 0, l250, 0u32, l247)?;
                            ops::i32_store(vm, 0, l250, 4u32, l249)?;
                            l251 = l250;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l252 = s_i32_0;
                            ops::i32_store(vm, 0, l252, 0u32, l236)?;
                            ops::i32_store(vm, 0, l252, 4u32, l238)?;
                            ops::i32_store(vm, 0, l252, 8u32, l242)?;
                            ops::i32_store(vm, 0, l252, 12u32, l251)?;
                            l253 = l252;
                            l254 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l255 = s_i32_0;
                            ops::i32_store(vm, 0, l255, 0u32, ops::i32_add(l255, 16i32))?;
                            ops::i32_store(vm, 0, l255, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l255, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l255, 12u32, 1i32)?;
                            l256 = l255;
                            l257 = 0i64;
                            l258 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l259 = s_i32_0;
                            ops::i64_store(vm, 0, l259, 0u32, l257)?;
                            ops::i64_store(vm, 0, l259, 8u32, l258)?;
                            l260 = l259;
                            l261 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l262 = s_i32_0;
                            ops::i32_store(vm, 0, l262, 0u32, ops::i32_add(l262, 16i32))?;
                            ops::i32_store(vm, 0, l262, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l262, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l262, 12u32, 1i32)?;
                            l263 = l262;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l264 = s_i32_0;
                            ops::i32_store8(vm, 0, l264, 0u32, l261)?;
                            ops::i32_store(vm, 0, l264, 4u32, l263)?;
                            l265 = l264;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l266 = s_i32_0;
                            ops::i32_store(vm, 0, l266, 0u32, ops::i32_add(l266, 16i32))?;
                            ops::i32_store(vm, 0, l266, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l266, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l266, 12u32, 1i32)?;
                            l267 = l266;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l268 = s_i32_0;
                            ops::i32_store(vm, 0, l268, 0u32, l265)?;
                            ops::i32_store(vm, 0, l268, 4u32, l267)?;
                            l269 = l268;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l270 = s_i32_0;
                            ops::i32_store(vm, 0, l270, 0u32, l254)?;
                            ops::i32_store(vm, 0, l270, 4u32, l256)?;
                            ops::i32_store(vm, 0, l270, 8u32, l260)?;
                            ops::i32_store(vm, 0, l270, 12u32, l269)?;
                            l271 = l270;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l272 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l272, 0u32, l235)?;
                            ops::i32_store(vm, 0, l272, 4u32, l253)?;
                            ops::i32_store(vm, 0, l272, 8u32, l271)?;
                            l273 = l272;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l274 = s_i32_0;
                            ops::i32_store(vm, 0, l274, 0u32, ops::i32_add(l274, 16i32))?;
                            ops::i32_store(vm, 0, l274, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l274, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l274, 12u32, 1i32)?;
                            l275 = l274;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l276 = s_i32_0;
                            ops::i32_store(vm, 0, l276, 0u32, l273)?;
                            ops::i32_store(vm, 0, l276, 4u32, l275)?;
                            l277 = l276;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l278 = s_i32_0;
                            ops::i32_store8(vm, 0, l278, 0u32, l234)?;
                            ops::i32_store(vm, 0, l278, 4u32, l277)?;
                            s_i32_0 = l278;
                        }
                    }
                    l279 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l279, 0u32)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l279, 4u32)?;
                            l280 = s_i32_0;
                            s_i32_0 = l280;
                        } else {
                            l281 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l281);
                        }
                    }
                    l282 = s_i32_0;
                    l283 = l3;
                    l284 = l228;
                    s_i32_1 = ops::i32_load(vm, 0, l283, 4u32)?;
                    'blk_22: {
                        if ops::i64_lt_u(l284, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l285 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l283, l284, host)?;
                            l286 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l287 = s_i32_0;
                            ops::i32_store8(vm, 0, l287, 0u32, l285)?;
                            ops::i32_store(vm, 0, l287, 4u32, l286)?;
                            s_i32_0 = l287;
                        } else {
                            l288 = 0i32;
                            l289 = 0i32;
                            l290 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l291 = s_i32_0;
                            ops::i32_store(vm, 0, l291, 0u32, ops::i32_add(l291, 16i32))?;
                            ops::i32_store(vm, 0, l291, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l291, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l291, 12u32, 1i32)?;
                            l292 = l291;
                            l293 = 0i64;
                            l294 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l295 = s_i32_0;
                            ops::i64_store(vm, 0, l295, 0u32, l293)?;
                            ops::i64_store(vm, 0, l295, 8u32, l294)?;
                            l296 = l295;
                            l297 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l298 = s_i32_0;
                            ops::i32_store(vm, 0, l298, 0u32, ops::i32_add(l298, 16i32))?;
                            ops::i32_store(vm, 0, l298, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l298, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l298, 12u32, 1i32)?;
                            l299 = l298;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l300 = s_i32_0;
                            ops::i32_store8(vm, 0, l300, 0u32, l297)?;
                            ops::i32_store(vm, 0, l300, 4u32, l299)?;
                            l301 = l300;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l302 = s_i32_0;
                            ops::i32_store(vm, 0, l302, 0u32, ops::i32_add(l302, 16i32))?;
                            ops::i32_store(vm, 0, l302, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l302, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l302, 12u32, 1i32)?;
                            l303 = l302;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l304 = s_i32_0;
                            ops::i32_store(vm, 0, l304, 0u32, l301)?;
                            ops::i32_store(vm, 0, l304, 4u32, l303)?;
                            l305 = l304;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l306 = s_i32_0;
                            ops::i32_store(vm, 0, l306, 0u32, l290)?;
                            ops::i32_store(vm, 0, l306, 4u32, l292)?;
                            ops::i32_store(vm, 0, l306, 8u32, l296)?;
                            ops::i32_store(vm, 0, l306, 12u32, l305)?;
                            l307 = l306;
                            l308 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l309 = s_i32_0;
                            ops::i32_store(vm, 0, l309, 0u32, ops::i32_add(l309, 16i32))?;
                            ops::i32_store(vm, 0, l309, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l309, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l309, 12u32, 1i32)?;
                            l310 = l309;
                            l311 = 0i64;
                            l312 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l313 = s_i32_0;
                            ops::i64_store(vm, 0, l313, 0u32, l311)?;
                            ops::i64_store(vm, 0, l313, 8u32, l312)?;
                            l314 = l313;
                            l315 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l316 = s_i32_0;
                            ops::i32_store(vm, 0, l316, 0u32, ops::i32_add(l316, 16i32))?;
                            ops::i32_store(vm, 0, l316, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l316, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l316, 12u32, 1i32)?;
                            l317 = l316;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l318 = s_i32_0;
                            ops::i32_store8(vm, 0, l318, 0u32, l315)?;
                            ops::i32_store(vm, 0, l318, 4u32, l317)?;
                            vm.deduct_1(host)?;
                            l319 = l318;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l320 = s_i32_0;
                            ops::i32_store(vm, 0, l320, 0u32, ops::i32_add(l320, 16i32))?;
                            ops::i32_store(vm, 0, l320, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l320, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l320, 12u32, 1i32)?;
                            l321 = l320;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l322 = s_i32_0;
                            ops::i32_store(vm, 0, l322, 0u32, l319)?;
                            ops::i32_store(vm, 0, l322, 4u32, l321)?;
                            l323 = l322;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l324 = s_i32_0;
                            ops::i32_store(vm, 0, l324, 0u32, l308)?;
                            ops::i32_store(vm, 0, l324, 4u32, l310)?;
                            ops::i32_store(vm, 0, l324, 8u32, l314)?;
                            ops::i32_store(vm, 0, l324, 12u32, l323)?;
                            l325 = l324;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l326 = s_i32_0;
                            ops::i32_store(vm, 0, l326, 0u32, l289)?;
                            ops::i32_store(vm, 0, l326, 4u32, l307)?;
                            ops::i32_store(vm, 0, l326, 8u32, l325)?;
                            l327 = l326;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l328 = s_i32_0;
                            ops::i32_store(vm, 0, l328, 0u32, ops::i32_add(l328, 16i32))?;
                            ops::i32_store(vm, 0, l328, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l328, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l328, 12u32, 1i32)?;
                            l329 = l328;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l330 = s_i32_0;
                            ops::i32_store(vm, 0, l330, 0u32, l327)?;
                            ops::i32_store(vm, 0, l330, 4u32, l329)?;
                            l331 = l330;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l332 = s_i32_0;
                            ops::i32_store8(vm, 0, l332, 0u32, l288)?;
                            ops::i32_store(vm, 0, l332, 4u32, l331)?;
                            s_i32_0 = l332;
                        }
                    }
                    l333 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l333, 0u32)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l333, 4u32)?;
                            l334 = s_i32_0;
                            s_i32_0 = l334;
                        } else {
                            l335 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l335);
                        }
                    }
                    l336 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l282, l336, host)?;
                    'blk_24: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l337 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l337);
                        } else {
                        }
                    }
                    l228 = ops::i64_add(l228, 1i64);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            s_i32_0 = 1i32;
        }
    }
    l338 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l338);
    }

}
