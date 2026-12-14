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

//! Generated native Rust WebAssembly substitute chunk `85900_45092_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_3e956a9e1ebc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 4i32, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l2, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(2i32);
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    l4 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l4, 2i32) != 0 {
            return Ok(0i32);
        }
    }
    'blk_3: {
        if ops::i32_eq(l4, 1i32) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
            return Ok(1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l0, l1, host)?;
    l5 = s_i32_0;
    'blk_4: {
        if ops::i32_eq(l5, 2i32) != 0 {
            return Ok(0i32);
        }
    }
    'blk_5: {
        if ops::i32_ne(l5, 1i32) != 0 {
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(2i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l7, 0i32, host)?;
    'blk_6: {
        if ops::i32_and(ops::i32_gt_u(s_i32_0, 0i32), ops::i32_eq(s_i32_1, 1116352i32)) != 0 {
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l0, l1, host)?;
            l8 = ops::i32_eqz(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l0, l1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l0, host)?;
                    l5 = s_i32_0;
                    'blk_8: {
                        if ops::i32_eq(l5, 2i32) != 0 {
                            return Ok(0i32);
                        }
                    }
                    'blk_9: {
                        if ops::i32_eq(l5, 1i32) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            l10 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, 0i32, host)?;
                            'blk_10: {
                                if ops::i32_and(ops::i32_gt_u(s_i32_0, 0i32), ops::i32_eq(s_i32_1, 1116352i32)) != 0 {
                                    l8 = 1i32;
                                }
                            }
                        }
                    }
                    'blk_11: {
                        if ops::i32_eqz(l8) != 0 {
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l0, l1, host)?;
                            l9 = s_i32_0;
                            'blk_12: {
                                if ops::i32_eqz(l9) != 0 {
                                    return Ok(0i32);
                                }
                            }
                        }
                    }
                }
            }
            s_i32_0 = dispatch.call_p_i64_i64_i32_i32_i32_ret_i32(vm, c_map, 11usize, l0, l1, l8, l9, l6, host)?;
            l6 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_i32_ret_i32(vm, c_map, 12usize, l0, l1, l6, host)?;
    l11 = s_i32_0;
    'blk_13: {
        if ops::i32_eqz(l11) != 0 {
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(2i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, ops::i32_add(ops::i32_shl(l12, 2i32), 4i32), host)?;
    l19 = s_i32_0;
    l13 = 0i32;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l13, l12) != 0 {
                break 'blk_14;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l11, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
            l15 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, 36i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, 103i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, 114i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, 97i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, 112i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, 104i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, 95i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, 100i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, 99i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, 95i32, host)?;
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 16usize, l15, l0, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
            l16 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l16, l15, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
            l17 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l17, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, 56i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, 0i32)?;
            s_i32_1 = ops::i32_load(vm, 0, l14, 16u32)?;
            ops::i32_store(vm, 0, l18, 4u32, s_i32_1)?;
            s_i32_1 = ops::i32_load(vm, 0, l14, 20u32)?;
            ops::i32_store(vm, 0, l18, 8u32, s_i32_1)?;
            ops::i32_store(vm, 0, l18, 12u32, 0i32)?;
            s_i32_1 = ops::i32_load(vm, 0, l14, 16u32)?;
            ops::i32_store(vm, 0, l18, 16u32, s_i32_1)?;
            ops::i32_store(vm, 0, l18, 20u32, l15)?;
            ops::i32_store(vm, 0, l18, 24u32, l16)?;
            s_i32_1 = ops::i32_load(vm, 0, l14, 28u32)?;
            ops::i32_store(vm, 0, l18, 28u32, s_i32_1)?;
            s_i32_1 = ops::i32_load(vm, 0, l14, 32u32)?;
            ops::i32_store(vm, 0, l18, 32u32, s_i32_1)?;
            s_i32_1 = ops::i32_load(vm, 0, l14, 36u32)?;
            ops::i32_store(vm, 0, l18, 36u32, s_i32_1)?;
            s_i32_1 = ops::i32_load(vm, 0, l14, 40u32)?;
            ops::i32_store(vm, 0, l18, 40u32, s_i32_1)?;
            ops::i32_store(vm, 0, l18, 44u32, l17)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 4i32, host)?;
            ops::i32_store(vm, 0, l18, 48u32, s_i32_1)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l19, l18, host)?;
            l13 = ops::i32_add(l13, 1i32);
            continue 'blk_15;
            break 'blk_15;
        }
    }
    vm.set_mapped_i32(g_map, 0usize, l19)?;
    return Ok(2i32);
    }

    #[inline(never)]
    pub fn f_df2ea571bdec(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 64i32, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 36u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l14, l13) != 0 {
                        break 'blk_3;
                    }
                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l12, l14, host)?;
                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l12, l14, host)?;
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l7, s_i64_1, s_i64_2, host)?;
                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l12, l14, host)?;
                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l12, l14, host)?;
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l8, s_i64_1, s_i64_2, host)?;
                    l14 = ops::i32_add(l14, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 28u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
            l16 = s_i32_0;
            l17 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l17, l16) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l17, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l3, l18, host)?;
                    'blk_7: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l18, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, l18, host)?;
                        }
                    }
                    l17 = ops::i32_add(l17, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 40u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l14, l13) != 0 {
                        break 'blk_8;
                    }
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l12, l14, host)?;
                    l19 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l12, l14, host)?;
                    l20 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l6, l19, l20, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l6, l19, l20, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 12usize, l5, l19, l20, host)?;
                        }
                    }
                    l14 = ops::i32_add(l14, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l21 = 0i32;
    l22 = 0i32;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l5, host)?;
            if ops::i32_and(ops::i32_ge_u(l21, s_i32_1), ops::i32_ge_u(l22, s_i32_2)) != 0 {
                break 'blk_11;
            }
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
                    if ops::i32_ge_u(l21, s_i32_1) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l21, host)?;
                    l23 = s_i32_0;
                    l21 = ops::i32_add(l21, 1i32);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l23, host)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l2, l23, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l23, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
                            l24 = s_i32_0;
                            'blk_16: {
                                if ops::i32_eqz(l24) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l24, host)?;
                            l25 = s_i32_0;
                            l26 = 0i32;
                            'blk_17: {
                                'blk_18: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l26, l25) != 0 {
                                        break 'blk_17;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l24, l26, host)?;
                                    l27 = s_i32_0;
                                    l28 = 0i32;
                                    l29 = 0i32;
                                    'blk_19: {
                                        'blk_20: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l29, l9) != 0 {
                                                break 'blk_19;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l29, host)?;
                                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 20u32)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l27, 20u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host)?;
                                            'blk_21: {
                                                if s_i32_0 != 0 {
                                                    l28 = 1i32;
                                                    break 'blk_19;
                                                }
                                            }
                                            l29 = ops::i32_add(l29, 1i32);
                                            continue 'blk_20;
                                            break 'blk_20;
                                        }
                                    }
                                    'blk_22: {
                                        if ops::i32_eqz(l28) != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l1, l27, host)?;
                                            s_i32_0 = ops::i32_load(vm, 0, l27, 36u32)?;
                                            l12 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
                                            l13 = s_i32_0;
                                            l14 = 0i32;
                                            'blk_23: {
                                                'blk_24: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l14, l13) != 0 {
                                                        break 'blk_23;
                                                    }
                                                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l12, l14, host)?;
                                                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l12, l14, host)?;
                                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l7, s_i64_1, s_i64_2, host)?;
                                                    l14 = ops::i32_add(l14, 1i32);
                                                    continue 'blk_24;
                                                    break 'blk_24;
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l27, 28u32)?;
                                            l15 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
                                            l16 = s_i32_0;
                                            l17 = 0i32;
                                            'blk_25: {
                                                'blk_26: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l17, l16) != 0 {
                                                        break 'blk_25;
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l17, host)?;
                                                    l18 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l3, l18, host)?;
                                                    'blk_27: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l18, host)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, l18, host)?;
                                                        }
                                                    }
                                                    l17 = ops::i32_add(l17, 1i32);
                                                    continue 'blk_26;
                                                    break 'blk_26;
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l27, 40u32)?;
                                            l12 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
                                            l13 = s_i32_0;
                                            l14 = 0i32;
                                            'blk_28: {
                                                'blk_29: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l14, l13) != 0 {
                                                        break 'blk_28;
                                                    }
                                                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l12, l14, host)?;
                                                    l19 = s_i64_0;
                                                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l12, l14, host)?;
                                                    l20 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l6, l19, l20, host)?;
                                                    'blk_30: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l6, l19, l20, host)?;
                                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 12usize, l5, l19, l20, host)?;
                                                        }
                                                    }
                                                    l14 = ops::i32_add(l14, 1i32);
                                                    continue 'blk_29;
                                                    break 'blk_29;
                                                }
                                            }
                                        }
                                    }
                                    l26 = ops::i32_add(l26, 1i32);
                                    continue 'blk_18;
                                    break 'blk_18;
                                }
                            }
                        }
                    }
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l5, host)?;
            'blk_31: {
                if ops::i32_lt_u(l22, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l5, l22, host)?;
                    l19 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l5, l22, host)?;
                    l20 = s_i64_0;
                    l22 = ops::i32_add(l22, 1i32);
                    s_i32_0 = dispatch.call_p_i64_i64_i32_ret_i32(vm, c_map, 16usize, l19, l20, l7, host)?;
                    l30 = s_i32_0;
                    'blk_32: {
                        if ops::i32_eqz(l30) != 0 {
                            return Ok(0i32);
                        }
                    }
                    'blk_33: {
                        if ops::i32_eq(l30, 1i32) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l3, l18, host)?;
                            'blk_34: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l18, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, l18, host)?;
                                }
                            }
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l24 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l24, host)?;
                            l25 = s_i32_0;
                            l26 = 0i32;
                            'blk_35: {
                                'blk_36: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l26, l25) != 0 {
                                        break 'blk_35;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l24, l26, host)?;
                                    l27 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l1, l27, host)?;
                                    s_i32_0 = ops::i32_load(vm, 0, l27, 36u32)?;
                                    l12 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
                                    l13 = s_i32_0;
                                    l14 = 0i32;
                                    'blk_37: {
                                        'blk_38: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l14, l13) != 0 {
                                                break 'blk_37;
                                            }
                                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l12, l14, host)?;
                                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l12, l14, host)?;
                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l7, s_i64_1, s_i64_2, host)?;
                                            l14 = ops::i32_add(l14, 1i32);
                                            continue 'blk_38;
                                            break 'blk_38;
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l27, 28u32)?;
                                    l15 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
                                    l16 = s_i32_0;
                                    l17 = 0i32;
                                    'blk_39: {
                                        'blk_40: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l17, l16) != 0 {
                                                break 'blk_39;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l17, host)?;
                                            l18 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l3, l18, host)?;
                                            'blk_41: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l18, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, l18, host)?;
                                                }
                                            }
                                            l17 = ops::i32_add(l17, 1i32);
                                            continue 'blk_40;
                                            break 'blk_40;
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l27, 40u32)?;
                                    l12 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
                                    l13 = s_i32_0;
                                    l14 = 0i32;
                                    'blk_42: {
                                        'blk_43: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l14, l13) != 0 {
                                                break 'blk_42;
                                            }
                                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l12, l14, host)?;
                                            l19 = s_i64_0;
                                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l12, l14, host)?;
                                            l20 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l6, l19, l20, host)?;
                                            'blk_44: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l6, l19, l20, host)?;
                                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 12usize, l5, l19, l20, host)?;
                                                }
                                            }
                                            l14 = ops::i32_add(l14, 1i32);
                                            continue 'blk_43;
                                            break 'blk_43;
                                        }
                                    }
                                    l26 = ops::i32_add(l26, 1i32);
                                    continue 'blk_36;
                                    break 'blk_36;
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
    vm.set_mapped_i32(g_map, 1usize, l8)?;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_2edd68144a0c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 256i32, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, 64i32) != 0 {
                break 'blk_1;
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            ops::i32_store(vm, 0, ops::i32_add(l2, ops::i32_shl(l3, 2i32)), 0u32, s_i32_1)?;
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l4 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l1) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 36u32)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l8, l7) != 0 {
                        break 'blk_5;
                    }
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l6, l8, host)?;
                    l9 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l6, l8, host)?;
                    l10 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l11 = s_i32_0;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    ops::i32_store(vm, 0, l11, 16u32, l4)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l9, l10, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l2, ops::i32_shl(s_i32_1, 2i32)), 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, s_i32_0, l11, host)?;
                    l8 = ops::i32_add(l8, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_add(ops::i32_shl(l1, 2i32), 4i32), host)?;
    l12 = s_i32_0;
    l13 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l13, l1) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_add(l1, 8i32), host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 28u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
            'blk_9: {
                if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
                    l14 = 0i32;
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l14, l1) != 0 {
                                break 'blk_10;
                            }
                            'blk_12: {
                                if ops::i32_ne(l13, l14) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l14, host)?;
                                    l16 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l15, 28u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l16, 20u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                                    'blk_13: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l17, l14), 0u32)?;
                                            'blk_14: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    ops::i32_store8(vm, 0, ops::i32_add(l17, l14), 0u32, 1i32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l18, l14, host)?;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            l14 = ops::i32_add(l14, 1i32);
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l15, 40u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l19, host)?;
            l20 = s_i32_0;
            l21 = 0i32;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l21, l20) != 0 {
                        break 'blk_15;
                    }
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l19, l21, host)?;
                    l9 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l19, l21, host)?;
                    l10 = s_i64_0;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l9, l10, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l2, ops::i32_shl(s_i32_1, 2i32)), 0u32)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l22, host)?;
                    l23 = s_i32_0;
                    l24 = 0i32;
                    l3 = 0i32;
                    'blk_17: {
                        'blk_18: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l3, l23) != 0 {
                                break 'blk_17;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l22, l3, host)?;
                            l11 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l11, 16u32)?;
                            s_i64_1 = ops::i64_load(vm, 0, l11, 0u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l11, 8u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_1, s_i64_2, l9, l10, host)?;
                            'blk_19: {
                                if ops::i32_and(ops::i32_eq(s_i32_0, l13), s_i32_1) != 0 {
                                    l24 = 1i32;
                                    break 'blk_17;
                                }
                            }
                            l3 = ops::i32_add(l3, 1i32);
                            continue 'blk_18;
                            break 'blk_18;
                        }
                    }
                    'blk_20: {
                        if ops::i32_eqz(l24) != 0 {
                            l3 = 0i32;
                            'blk_21: {
                                'blk_22: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l3, l23) != 0 {
                                        break 'blk_21;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l22, l3, host)?;
                                    l11 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l11, 0u32)?;
                                    s_i64_1 = ops::i64_load(vm, 0, l11, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i64_i64_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_0, s_i64_1, l9, l10, host)?;
                                    'blk_23: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l11, 16u32)?;
                                            l14 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l17, l14), 0u32)?;
                                            'blk_24: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    ops::i32_store8(vm, 0, ops::i32_add(l17, l14), 0u32, 1i32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l18, l14, host)?;
                                                }
                                            }
                                        }
                                    }
                                    l3 = ops::i32_add(l3, 1i32);
                                    continue 'blk_22;
                                    break 'blk_22;
                                }
                            }
                        }
                    }
                    l21 = ops::i32_add(l21, 1i32);
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l12, l18, host)?;
            l13 = ops::i32_add(l13, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_f3a3ce40eb74(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    l2 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 44u32)?;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l0, 44u32)?;
    s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 4u32)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l2, s_i32_1, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 28u32)?;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l0, 28u32)?;
    s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 4u32)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l3, s_i32_1, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 32u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
    l11 = s_i32_0;
    l12 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l12, l11) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l10, l12, host)?;
            l19 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l10, l12, host)?;
            l20 = s_i64_0;
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l6, l19, l20, host)?;
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, l5, l19, l20, host)?;
            l12 = ops::i32_add(l12, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
    l11 = s_i32_0;
    l12 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l12, l11) != 0 {
                break 'blk_3;
            }
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l10, l12, host)?;
            l19 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l10, l12, host)?;
            l20 = s_i64_0;
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l8, l19, l20, host)?;
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, l7, l19, l20, host)?;
            l12 = ops::i32_add(l12, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1, host)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l16) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l1, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l9 = 1i32;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l18, 44u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l18, 44u32)?;
            s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 4u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l2, s_i32_1, s_i32_2, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l18, 28u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l13, host)?;
            l14 = s_i32_0;
            l15 = 0i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l15, l14) != 0 {
                        break 'blk_8;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l13, l15, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l3, s_i32_1, host)?;
                    l15 = ops::i32_add(l15, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l18, 32u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l18, 36u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
            l11 = s_i32_0;
            l12 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l12, l11) != 0 {
                        break 'blk_10;
                    }
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l10, l12, host)?;
                    l19 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l10, l12, host)?;
                    l20 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l6, l19, l20, host)?;
                    'blk_12: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l6, l19, l20, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, l5, l19, l20, host)?;
                        }
                    }
                    l12 = ops::i32_add(l12, 1i32);
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l18, 40u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
            l11 = s_i32_0;
            l12 = 0i32;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l12, l11) != 0 {
                        break 'blk_13;
                    }
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l10, l12, host)?;
                    l19 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l10, l12, host)?;
                    l20 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l8, l19, l20, host)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l8, l19, l20, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, l7, l19, l20, host)?;
                        }
                    }
                    l12 = ops::i32_add(l12, 1i32);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 56i32, host)?;
    l21 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 0u32)?;
    ops::i32_store(vm, 0, l21, 0u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    ops::i32_store(vm, 0, l21, 4u32, s_i32_1)?;
    ops::i32_store(vm, 0, l21, 8u32, l9)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
    ops::i32_store(vm, 0, l21, 12u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 16u32)?;
    ops::i32_store(vm, 0, l21, 16u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 20u32)?;
    ops::i32_store(vm, 0, l21, 20u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 24u32)?;
    ops::i32_store(vm, 0, l21, 24u32, s_i32_1)?;
    ops::i32_store(vm, 0, l21, 28u32, l3)?;
    ops::i32_store(vm, 0, l21, 32u32, l4)?;
    ops::i32_store(vm, 0, l21, 36u32, l5)?;
    ops::i32_store(vm, 0, l21, 40u32, l7)?;
    ops::i32_store(vm, 0, l21, 44u32, l2)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    ops::i32_store(vm, 0, l21, 48u32, s_i32_1)?;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_503f7df8d814(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l3) != 0 {
            return Ok(l2);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_add(l3, 8i32), host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_shl(l3, 2i32), host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l7 = s_i32_0;
    l8 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l8, l7) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l8, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 40u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l10 = s_i32_0;
            l11 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l11, l10) != 0 {
                        break 'blk_4;
                    }
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l9, l11, host)?;
                    l12 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l9, l11, host)?;
                    l13 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l1, l12, l13, host)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l14 = 0i32;
                            'blk_7: {
                                'blk_8: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l14, l3) != 0 {
                                        break 'blk_7;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l14, host)?;
                                    l15 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l15, 16u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l15, 36u32)?;
                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_1, l12, l13, host)?;
                                    'blk_9: {
                                        if ops::i32_and(ops::i32_eqz(s_i32_0), s_i32_1) != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l5, l14), 0u32)?;
                                            'blk_10: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    ops::i32_store8(vm, 0, ops::i32_add(l5, l14), 0u32, 1i32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l6, l14, host)?;
                                                }
                                            }
                                        }
                                    }
                                    l14 = ops::i32_add(l14, 1i32);
                                    continue 'blk_8;
                                    break 'blk_8;
                                }
                            }
                        }
                    }
                    l11 = ops::i32_add(l11, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            l8 = ops::i32_add(l8, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l16 = 0i32;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l6, host)?;
            if ops::i32_ge_u(l16, s_i32_1) != 0 {
                break 'blk_11;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l16, host)?;
            l17 = s_i32_0;
            l16 = ops::i32_add(l16, 1i32);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l18, host)?;
            l19 = s_i32_0;
            l20 = 0i32;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l20, l19) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l18, l20, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l21, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                    s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l5, l21), 0u32)?;
                    'blk_15: {
                        if ops::i32_and(ops::i32_eqz(s_i32_0), ops::i32_eqz(s_i32_1)) != 0 {
                            ops::i32_store8(vm, 0, ops::i32_add(l5, l21), 0u32, 1i32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l6, l21, host)?;
                        }
                    }
                    l20 = ops::i32_add(l20, 1i32);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_shl(l3, 2i32), host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_shl(l3, 2i32), host)?;
    l23 = s_i32_0;
    vm.memory_fill(0, l23, 255i32, ops::i32_shl(l3, 2i32), host)?;
    l24 = 0i32;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l3) != 0 {
                break 'blk_16;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l24, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_add(l3, 8i32), host)?;
                    l25 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l24, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l18, host)?;
                    l19 = s_i32_0;
                    l20 = 0i32;
                    'blk_19: {
                        'blk_20: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l20, l19) != 0 {
                                break 'blk_19;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l18, l20, host)?;
                            l21 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l21, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                            s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l25, l21), 0u32)?;
                            'blk_21: {
                                if ops::i32_and(ops::i32_eqz(s_i32_0), ops::i32_eqz(s_i32_1)) != 0 {
                                    ops::i32_store8(vm, 0, ops::i32_add(l25, l21), 0u32, 1i32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l26, l21, host)?;
                                }
                            }
                            l20 = ops::i32_add(l20, 1i32);
                            continue 'blk_20;
                            break 'blk_20;
                        }
                    }
                    l27 = 0i32;
                    'blk_22: {
                        'blk_23: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l26, host)?;
                            if ops::i32_ge_u(l27, s_i32_1) != 0 {
                                break 'blk_22;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l26, l27, host)?;
                            l28 = s_i32_0;
                            l27 = ops::i32_add(l27, 1i32);
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l28, host)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l18, host)?;
                            l19 = s_i32_0;
                            l20 = 0i32;
                            'blk_24: {
                                'blk_25: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l20, l19) != 0 {
                                        break 'blk_24;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l18, l20, host)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l21, host)?;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                                    s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l25, l21), 0u32)?;
                                    'blk_26: {
                                        if ops::i32_and(ops::i32_eqz(s_i32_0), ops::i32_eqz(s_i32_1)) != 0 {
                                            ops::i32_store8(vm, 0, ops::i32_add(l25, l21), 0u32, 1i32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l26, l21, host)?;
                                        }
                                    }
                                    l20 = ops::i32_add(l20, 1i32);
                                    continue 'blk_25;
                                    break 'blk_25;
                                }
                            }
                            continue 'blk_23;
                            break 'blk_23;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l26, host)?;
                    l19 = s_i32_0;
                    l20 = 0i32;
                    'blk_27: {
                        'blk_28: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l20, l19) != 0 {
                                break 'blk_27;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l26, l20, host)?;
                            l28 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_shl(l28, 2i32)), 0u32)?;
                            l29 = s_i32_0;
                            ops::i32_store(vm, 0, ops::i32_add(l22, ops::i32_shl(l28, 2i32)), 0u32, ops::i32_add(l29, 1i32))?;
                            'blk_29: {
                                if ops::i32_eqz(l29) != 0 {
                                    ops::i32_store(vm, 0, ops::i32_add(l23, ops::i32_shl(l28, 2i32)), 0u32, l24)?;
                                }
                            }
                            l20 = ops::i32_add(l20, 1i32);
                            continue 'blk_28;
                            break 'blk_28;
                        }
                    }
                }
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_17;
            break 'blk_17;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_shl(l3, 2i32), host)?;
    l30 = s_i32_0;
    vm.memory_fill(0, l30, 255i32, ops::i32_shl(l3, 2i32), host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_add(l3, 8i32), host)?;
    l31 = s_i32_0;
    l32 = 0i32;
    'blk_30: {
        'blk_31: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l32, l3) != 0 {
                break 'blk_30;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
            s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l5, l32), 0u32)?;
            s_i32_2 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_shl(l32, 2i32)), 0u32)?;
            s_i32_3 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_shl(l32, 2i32)), 0u32)?;
            'blk_32: {
                if ops::i32_and(ops::i32_eqz(s_i32_0), ops::i32_and(ops::i32_eqz(s_i32_1), ops::i32_and(ops::i32_eq(s_i32_2, 1i32), ops::i32_ne(s_i32_3, -1i32)))) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_shl(l32, 2i32)), 0u32)?;
                    ops::i32_store(vm, 0, ops::i32_add(l30, ops::i32_shl(l32, 2i32)), 0u32, s_i32_1)?;
                    ops::i32_store8(vm, 0, ops::i32_add(l31, l32), 0u32, 1i32)?;
                }
            }
            l32 = ops::i32_add(l32, 1i32);
            continue 'blk_31;
            break 'blk_31;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_shl(l3, 2i32), host)?;
    l33 = s_i32_0;
    l34 = 0i32;
    'blk_33: {
        'blk_34: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l34, l3) != 0 {
                break 'blk_33;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l31, l34), 0u32)?;
            'blk_35: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l36 = s_i32_0;
                    l35 = 0i32;
                    'blk_36: {
                        'blk_37: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l35, l3) != 0 {
                                break 'blk_36;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_shl(l35, 2i32)), 0u32)?;
                            'blk_38: {
                                if ops::i32_eq(s_i32_0, l34) != 0 {
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l35, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l36, s_i32_1, host)?;
                                }
                            }
                            l35 = ops::i32_add(l35, 1i32);
                            continue 'blk_37;
                            break 'blk_37;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l36, host)?;
                    'blk_39: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l34, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l33, s_i32_1, host)?;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l34, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_1, l36, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l33, s_i32_1, host)?;
                        }
                    }
                }
            }
            l34 = ops::i32_add(l34, 1i32);
            continue 'blk_34;
            break 'blk_34;
        }
    }
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_cb42480d8589(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_le_u(l1, 1i32) != 0 {
            return Ok(l0);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_shl(l1, 2i32), host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l1) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_add(l1, 8i32), host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, ops::i32_add(l5, l4), 0u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l6 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l4, host)?;
            l7 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l6, host)?;
                    if ops::i32_ge_u(l7, s_i32_1) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l6, l7, host)?;
                    l8 = s_i32_0;
                    l7 = ops::i32_add(l7, 1i32);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l8, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l9, host)?;
                    l10 = s_i32_0;
                    l11 = 0i32;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l11, l10) != 0 {
                                break 'blk_6;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l11, host)?;
                            l12 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l5, l12), 0u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    ops::i32_store8(vm, 0, ops::i32_add(l5, l12), 0u32, 1i32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l12, host)?;
                                }
                            }
                            l11 = ops::i32_add(l11, 1i32);
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l5, host)?;
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_add(l1, 8i32), host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_shl(l1, 2i32), host)?;
    l14 = s_i32_0;
    l15 = 0i32;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l15, l1) != 0 {
                break 'blk_9;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l13, l15), 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l15, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_0;
                    l16 = l15;
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l16, l1) != 0 {
                                break 'blk_12;
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l13, l16), 0u32)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l16, host)?;
                                    l18 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l17, l16), 0u32)?;
                                    s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l18, l15), 0u32)?;
                                    'blk_15: {
                                        if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                                            ops::i32_store8(vm, 0, ops::i32_add(l13, l16), 0u32, 1i32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l19, l16, host)?;
                                        }
                                    }
                                }
                            }
                            l16 = ops::i32_add(l16, 1i32);
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l19, host)?;
                    l20 = s_i32_0;
                    'blk_16: {
                        if ops::i32_eq(l20, 1i32) != 0 {
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l15, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l14, s_i32_1, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l24 = s_i32_0;
                            l25 = -1i32;
                            l26 = -1i32;
                            l21 = 0i32;
                            'blk_17: {
                                'blk_18: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l21, l20) != 0 {
                                        break 'blk_17;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l21, host)?;
                                    l22 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l22, host)?;
                                    l23 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            s_i32_1 = ops::i32_load(vm, 0, l23, 20u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l24, s_i32_1, host)?;
                                            'blk_20: {
                                                if ops::i32_eq(l25, -1i32) != 0 {
                                                    l25 = l22;
                                                }
                                            }
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l23, 16u32)?;
                                    'blk_21: {
                                        if ops::i32_and(s_i32_0, ops::i32_eq(l26, -1i32)) != 0 {
                                            l26 = l22;
                                        }
                                    }
                                    l21 = ops::i32_add(l21, 1i32);
                                    continue 'blk_18;
                                    break 'blk_18;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l24, host)?;
                            'blk_22: {
                                if ops::i32_gt_u(s_i32_0, 1i32) != 0 {
                                    l21 = 0i32;
                                    'blk_23: {
                                        'blk_24: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l21, l20) != 0 {
                                                break 'blk_23;
                                            }
                                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l21, host)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, s_i32_2, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l14, s_i32_1, host)?;
                                            l21 = ops::i32_add(l21, 1i32);
                                            continue 'blk_24;
                                            break 'blk_24;
                                        }
                                    }
                                } else {
                                    'blk_25: {
                                        if ops::i32_eq(l25, -1i32) != 0 {
                                            'blk_26: {
                                                if ops::i32_ne(l26, -1i32) != 0 {
                                                    s_i32_0 = l26;
                                                } else {
                                                    s_i32_0 = l15;
                                                }
                                            }
                                            l25 = s_i32_0;
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_shl(l20, 2i32), host)?;
                                    l27 = s_i32_0;
                                    l21 = 0i32;
                                    'blk_27: {
                                        'blk_28: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l21, l20) != 0 {
                                                break 'blk_27;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l21, host)?;
                                            l22 = s_i32_0;
                                            'blk_29: {
                                                if ops::i32_ne(l22, l25) != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l22, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l27, s_i32_1, host)?;
                                                }
                                            }
                                            l21 = ops::i32_add(l21, 1i32);
                                            continue 'blk_28;
                                            break 'blk_28;
                                        }
                                    }
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l25, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_1, l27, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l14, s_i32_1, host)?;
                                }
                            }
                        }
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_8fb337afc2bf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l3, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 1usize, l3, l5, host)?;
            l6 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l3, l5, host)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l2, l6, l7, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 4usize, l1, l6, l7, host)?;
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_6bcbe9dc076f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut s_i64_3: i64 = 0i64;
    let mut s_i64_4: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 128i32, host)?;
    l8 = s_i32_0;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l5, 20u32)?;
            s_i64_3 = ops::i64_load(vm, 0, l5, 0u32)?;
            s_i64_4 = ops::i64_load(vm, 0, l5, 8u32)?;
            s_i32_2 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l1, s_i64_3, s_i64_4, host)?;
            l6 = ops::i32_and(ops::i32_eqz(s_i32_0), ops::i32_and(ops::i32_eqz(s_i32_1), s_i32_2));
            s_i32_0 = ops::i32_load(vm, 0, l5, 44u32)?;
            l7 = s_i32_0;
            'blk_3: {
                if l6 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
                    l7 = s_i32_0;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l8, l7, host)?;
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_e0ebf07f7199(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l2) != 0 {
                break 'blk_1;
            }
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l4, host)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 20u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_a87178a7e055(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_lt_u(l5, l2) != 0 {
            return Ok(1i32);
        }
    }
    'blk_2: {
        if ops::i32_eq(l5, l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 20u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 36u32)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_3;
            }
            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l4, l10, host)?;
            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l4, l10, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l8, s_i64_1, s_i64_2, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l7, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, l2, l7, host)?;
    return Ok(ops::i32_eqz(s_i32_0));
    }

    #[inline(never)]
    pub fn f_1d1d0353d074(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l3) != 0 {
            return Ok(l4);
        }
    }
    l5 = ops::i32_sub(l3, 1i32);
    l6 = 0i32;
    l7 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_or(l6, ops::i32_ge_u(l7, l2)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l8, host)?;
            l9 = s_i32_0;
            l10 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, l10, host)?;
                    'blk_6: {
                        if ops::i32_eq(s_i32_0, l5) != 0 {
                            l6 = 1i32;
                            break 'blk_4;
                        }
                    }
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_shl(l3, 2i32), host)?;
    l12 = s_i32_0;
    l13 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l13, l3) != 0 {
                break 'blk_7;
            }
            'blk_9: {
                if ops::i32_lt_u(l13, l2) != 0 {
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l12, s_i32_1, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, ops::i32_add(l3, 8i32), host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l13, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l14, 20u32)?;
                    l15 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l14, 40u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l13, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l8, host)?;
                    l9 = s_i32_0;
                    l10 = 0i32;
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l10, l9) != 0 {
                                break 'blk_10;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, l10, host)?;
                            l11 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l1, l2, l13, l15, l16, l11, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    ops::i32_store8(vm, 0, ops::i32_add(l17, l11), 0u32, 1i32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l18, l11, host)?;
                                }
                            }
                            l10 = ops::i32_add(l10, 1i32);
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    'blk_13: {
                        if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
                            l19 = l2;
                            'blk_14: {
                                'blk_15: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l19, l13) != 0 {
                                        break 'blk_14;
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l17, l19), 0u32)?;
                                    'blk_16: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l19, host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 20u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l15, s_i32_1, host)?;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    ops::i32_store8(vm, 0, ops::i32_add(l17, l19), 0u32, 1i32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l18, l19, host)?;
                                                }
                                            }
                                        }
                                    }
                                    l19 = ops::i32_add(l19, 1i32);
                                    continue 'blk_15;
                                    break 'blk_15;
                                }
                            }
                        }
                    }
                    'blk_18: {
                        if ops::i32_and(ops::i32_eq(l13, l5), ops::i32_eqz(l6)) != 0 {
                            l19 = 0i32;
                            'blk_19: {
                                'blk_20: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l19, l5) != 0 {
                                        break 'blk_19;
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l17, l19), 0u32)?;
                                    'blk_21: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            ops::i32_store8(vm, 0, ops::i32_add(l17, l19), 0u32, 1i32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l18, l19, host)?;
                                        }
                                    }
                                    l19 = ops::i32_add(l19, 1i32);
                                    continue 'blk_20;
                                    break 'blk_20;
                                }
                            }
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l12, l18, host)?;
                }
            }
            l13 = ops::i32_add(l13, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_90ace59a063b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l4 = s_i32_0;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l4) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, l3, host)?;
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, l3, host)?;
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l6 = 0i32;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 32u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l7, 20u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 44u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l3, host)?;
            l9 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l7, 24u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, 1i32, s_i32_1, l8, l9, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l7, 32u32, l8)?;
            ops::i32_store(vm, 0, l7, 48u32, l10)?;
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l11 = ops::i32_gt_u(l4, 1i32);
    'blk_7: {
        if l11 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, ops::i32_shl(ops::i32_add(l5, l4), 2i32), host)?;
            l12 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l12, s_i32_1, s_i32_2, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 0u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 4u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l12, s_i32_1, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l1, l12, host)?;
            l14 = s_i32_0;
        } else {
            l12 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l12, host)?;
            l14 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, ops::i32_add(l13, 8i32), host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, ops::i32_add(s_i32_0, 1024i32), host)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l13) != 0 {
                break 'blk_8;
            }
            l18 = -1i32;
            l19 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l19, l13) != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l15, l19), 0u32)?;
                    'blk_12: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l20 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, l19, host)?;
                            l21 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l21, host)?;
                            l22 = s_i32_0;
                            l23 = 0i32;
                            'blk_13: {
                                'blk_14: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l23, l22) != 0 {
                                        break 'blk_13;
                                    }
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l21, l23, host)?;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l15, s_i32_1), 0u32)?;
                                    'blk_15: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l20 = 0i32;
                                            break 'blk_13;
                                        }
                                    }
                                    l23 = ops::i32_add(l23, 1i32);
                                    continue 'blk_14;
                                    break 'blk_14;
                                }
                            }
                            'blk_16: {
                                if l20 != 0 {
                                    l18 = l19;
                                    break 'blk_10;
                                }
                            }
                        }
                    }
                    l19 = ops::i32_add(l19, 1i32);
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            'blk_17: {
                if ops::i32_eq(l18, -1i32) != 0 {
                    l19 = 0i32;
                    'blk_18: {
                        'blk_19: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l19, l13) != 0 {
                                break 'blk_18;
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l15, l19), 0u32)?;
                            'blk_20: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l18 = l19;
                                    break 'blk_18;
                                }
                            }
                            l19 = ops::i32_add(l19, 1i32);
                            continue 'blk_19;
                            break 'blk_19;
                        }
                    }
                }
            }
            if ops::i32_eq(l18, -1i32) != 0 {
                break 'blk_8;
            }
            ops::i32_store8(vm, 0, ops::i32_add(l15, l18), 0u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l12, l18, host)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 48u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l16, s_i32_1, host)?;
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_9;
            break 'blk_9;
        }
    }
    'blk_21: {
        if ops::i32_eqz(l11) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l16, l2, host)?;
        }
    }
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_83d0b14ac9f1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    l1 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 1116692i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 128i32, host)?;
    l2 = s_i32_0;
    ops::i32_store8(vm, 0, ops::i32_add(l2, 68i32), 0u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l4, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_and(ops::i32_ge_s(l5, 1116624i32), ops::i32_le_s(l5, 1116658i32)), ops::i32_or(ops::i32_and(ops::i32_ge_s(l5, 1116692i32), ops::i32_le_s(l5, 1116697i32)), ops::i32_eq(l5, 1116728i32))) != 0 {
                    l6 = ops::i32_sub(l5, 1116624i32);
                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l2, l6), 0u32)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            ops::i32_store8(vm, 0, ops::i32_add(l2, l6), 0u32, 1i32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, l5, host)?;
                        }
                    }
                    'blk_5: {
                        if ops::i32_eq(l5, 1116647i32) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l2, 24i32), 0u32)?;
                            'blk_6: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    ops::i32_store8(vm, 0, ops::i32_add(l2, 24i32), 0u32, 1i32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 1116648i32, host)?;
                                }
                            }
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l5, 1116648i32) != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l2, 23i32), 0u32)?;
                                    'blk_8: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            ops::i32_store8(vm, 0, ops::i32_add(l2, 23i32), 0u32, 1i32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 1116647i32, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, ops::i32_add(l3, 512i32), host)?;
    l7 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114671i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114387i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114387i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_9;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l11 = s_i32_0;
            l12 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l12, 3i32) != 0 {
                        break 'blk_11;
                    }
                    'blk_13: {
                        if ops::i32_eqz(l12) != 0 {
                            s_i32_0 = 1114723i32;
                        } else {
                            'blk_14: {
                                if ops::i32_eq(l12, 1i32) != 0 {
                                    s_i32_0 = 1114683i32;
                                } else {
                                    s_i32_0 = 1114726i32;
                                }
                            }
                        }
                    }
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_i64_i32_ret_i32(vm, c_map, 6usize, ops::i64_extend_i32_u(l10), 0i64, l13, host)?;
                    l14 = s_i32_0;
                    'blk_15: {
                        if ops::i32_eqz(l14) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l14, host)?;
                    l15 = s_i32_0;
                    l16 = 0i32;
                    'blk_16: {
                        'blk_17: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l16, l15) != 0 {
                                break 'blk_16;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l14, l16, host)?;
                            l17 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l17, 8u32)?;
                            l18 = s_i64_0;
                            s_i64_0 = ops::i64_load(vm, 0, l17, 16u32)?;
                            l19 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l18, l19, host)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i64_2 = ops::i64_load(vm, 0, l17, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(vm, c_map, 10usize, 1114758i32, 1i32, s_i64_2, 0i64, 0i32, 0i64, 0i64, host)?;
                                    l20 = s_i32_0;
                                    'blk_19: {
                                        if ops::i32_eqz(l20) != 0 {
                                            return Ok(0i32);
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                                    l21 = s_i32_0;
                                    'blk_20: {
                                        if ops::i32_gt_u(l21, 0i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 11usize, l18, host)?;
                                            l24 = s_i32_0;
                                            'blk_21: {
                                                if ops::i32_eq(l24, 2i32) != 0 {
                                                    return Ok(0i32);
                                                }
                                            }
                                            'blk_22: {
                                                if ops::i32_eq(l24, 1i32) != 0 {
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l25 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l25, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l25, host)?;
                                                    'blk_23: {
                                                        if ops::i32_or(s_i32_0, s_i32_1) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l25, 0i32, host)?;
                                                            'blk_24: {
                                                                if ops::i32_eq(s_i32_0, 1116039i32) != 0 {
                                                                    l26 = l25;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l25, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, ops::i32_add(s_i32_0, 2i32), host)?;
                                                                    l26 = s_i32_0;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l26, 1116039i32, host)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l26, l25, host)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l26, 1116040i32, host)?;
                                                                }
                                                            }
                                                            l22 = 0i32;
                                                            'blk_25: {
                                                                'blk_26: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_ge_u(l22, l21) != 0 {
                                                                        break 'blk_25;
                                                                    }
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l20, l22, host)?;
                                                                    l23 = s_i32_0;
                                                                    s_i64_0 = ops::i64_load(vm, 0, l23, 24u32)?;
                                                                    l27 = s_i64_0;
                                                                    s_i64_0 = ops::i64_load(vm, 0, l23, 32u32)?;
                                                                    l28 = s_i64_0;
                                                                    l29 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l27, l28, host)?;
                                                                    'blk_27: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, l27, host)?;
                                                                            l24 = s_i32_0;
                                                                            'blk_28: {
                                                                                if ops::i32_eq(l24, 2i32) != 0 {
                                                                                    return Ok(0i32);
                                                                                }
                                                                            }
                                                                            'blk_29: {
                                                                                if ops::i32_eq(l24, 1i32) != 0 {
                                                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                                    l29 = s_i32_0;
                                                                                }
                                                                            }
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 4i32, host)?;
                                                                            l29 = s_i32_0;
                                                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 16usize, l29, l27, l28, host)?;
                                                                        }
                                                                    }
                                                                    'blk_30: {
                                                                        if l29 != 0 {
                                                                            l30 = 0i32;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l11, host)?;
                                                                            l32 = s_i32_0;
                                                                            l31 = 0i32;
                                                                            'blk_31: {
                                                                                'blk_32: loop {
                                                                                    vm.deduct_1(host)?;
                                                                                    if ops::i32_ge_u(l31, l32) != 0 {
                                                                                        break 'blk_31;
                                                                                    }
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l11, l31, host)?;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, l29, host)?;
                                                                                    'blk_33: {
                                                                                        if s_i32_0 != 0 {
                                                                                            l30 = 1i32;
                                                                                            break 'blk_31;
                                                                                        }
                                                                                    }
                                                                                    l31 = ops::i32_add(l31, 1i32);
                                                                                    continue 'blk_32;
                                                                                    break 'blk_32;
                                                                                }
                                                                            }
                                                                            'blk_34: {
                                                                                if ops::i32_eqz(l30) != 0 {
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l11, l29, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114626i32, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114422i32, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114387i32, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, l10, host)?;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l29, host)?;
                                                                                    l34 = s_i32_0;
                                                                                    l33 = 0i32;
                                                                                    'blk_35: {
                                                                                        'blk_36: loop {
                                                                                            vm.deduct_1(host)?;
                                                                                            if ops::i32_ge_u(l33, l34) != 0 {
                                                                                                break 'blk_35;
                                                                                            }
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114424i32, host)?;
                                                                                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 19usize, l29, l33, host)?;
                                                                                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 20usize, l29, l33, host)?;
                                                                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 16usize, l7, s_i64_1, s_i64_2, host)?;
                                                                                            l33 = ops::i32_add(l33, 1i32);
                                                                                            continue 'blk_36;
                                                                                            break 'blk_36;
                                                                                        }
                                                                                    }
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114423i32, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114424i32, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l7, l26, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114627i32, host)?;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    l22 = ops::i32_add(l22, 1i32);
                                                                    continue 'blk_26;
                                                                    break 'blk_26;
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
                            l16 = ops::i32_add(l16, 1i32);
                            continue 'blk_17;
                            break 'blk_17;
                        }
                    }
                    l12 = ops::i32_add(l12, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, 1114672i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l7, l0, host)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_883852e7441a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
    'blk_1: {
        if ops::i32_or(ops::i32_ge_u(l3, l2), ops::i32_ne(s_i32_1, 1116688i32)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, ops::i32_add(l3, 1i32), host)?;
    l4 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
    'blk_2: {
        if ops::i32_or(ops::i32_ge_u(l4, l2), ops::i32_ne(s_i32_1, 2228427i32)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, ops::i32_add(l4, 1i32), host)?;
    l5 = s_i32_0;
    return Ok(ops::i32_eq(l5, l2));
    }

    #[inline(never)]
    pub fn f_53a03066d8de(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l2, 2i32) != 0 {
            return Ok(0i32);
        }
    }
    'blk_2: {
        if ops::i32_ne(l2, 1i32) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 12i32, 7306916072670654286i64, 1852186673i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l3, host)?;
    l4 = s_i32_0;
    'blk_3: {
        if ops::i32_lt_u(l4, 6i32) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 12i32, 7306916072670654286i64, 1852186673i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, 0i32, host)?;
    l5 = s_i32_0;
    'blk_4: {
        if ops::i32_eq(l5, 1116352i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, ops::i32_sub(l4, 1i32), host)?;
            'blk_5: {
                if ops::i32_ne(s_i32_0, 1116353i32) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 12i32, 7306916072670654286i64, 1852186673i64, host)?;
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, 1i32, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l7, host)?;
            l8 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l8, host)?;
            'blk_6: {
                if ops::i32_or(ops::i32_ge_u(l8, l4), ops::i32_ne(s_i32_1, 1116317i32)) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
                    return Ok(0i32);
                }
            }
            l9 = ops::i32_add(l8, 1i32);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l3, l10, host)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
                    return Ok(0i32);
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, s_i32_1, host)?;
            l11 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l11, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l11, host)?;
            'blk_8: {
                if ops::i32_and(ops::i32_lt_u(l11, l4), ops::i32_or(ops::i32_eq(s_i32_1, 1116317i32), ops::i32_eq(s_i32_2, 1114386i32))) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l3, l6, l7, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l3, l9, l10, host)?;
            'blk_9: {
                if ops::i32_eqz(ops::i32_and(s_i32_0, s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
                    return Ok(0i32);
                }
            }
            return Ok(1i32);
        }
    }
    l12 = l3;
    'blk_10: {
        if ops::i32_eq(l5, 1116304i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, 1i32, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l13, host)?;
            'blk_11: {
                if ops::i32_eq(s_i32_0, 1116306i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l3, ops::i32_add(l13, 1i32), host)?;
                    'blk_12: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l13 = s_i32_0;
                } else {
                    l13 = ops::i32_add(l13, 1i32);
                }
            }
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l13, host)?;
                    l13 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l13, host)?;
                    if ops::i32_or(ops::i32_ge_u(l13, l4), ops::i32_ne(s_i32_1, 1116307i32)) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l3, l13, 1116307i32, 1116308i32, host)?;
                    l13 = s_i32_0;
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l13, host)?;
            l13 = s_i32_0;
            'blk_15: {
                if ops::i32_ge_u(l13, ops::i32_sub(l4, 1i32)) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l3, l13, ops::i32_sub(l4, 1i32), host)?;
            l12 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l12, host)?;
    l4 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, 0i32, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, ops::i32_sub(l4, 1i32), host)?;
    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, 1i32, host)?;
    'blk_16: {
        if ops::i32_or(ops::i32_lt_u(l4, 6i32), ops::i32_or(ops::i32_ne(s_i32_1, 1116315i32), ops::i32_or(ops::i32_ne(s_i32_2, 1116316i32), ops::i32_ne(s_i32_3, 1114629i32)))) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l12, 2i32, host)?;
    'blk_17: {
        if ops::i32_eqz(s_i32_0) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i64_1 = vm.get_mapped_i64(g_map, 2usize)?;
    s_i64_2 = vm.get_mapped_i64(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i64_i64_i64_i64_ret_i32(vm, c_map, 13usize, s_i64_1, s_i64_2, l0, l1, host)?;
    vm.deduct_1(host)?;
    'blk_18: {
        if ops::i32_and(s_i32_0, ops::i32_eqz(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l7, host)?;
    'blk_19: {
        if ops::i32_eq(s_i32_0, 1114382i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l7, host)?;
            'blk_20: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
                    return Ok(0i32);
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, s_i32_1, host)?;
            l8 = s_i32_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l12, l7, host)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
                    return Ok(0i32);
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, s_i32_1, host)?;
            l8 = s_i32_0;
        }
    }
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l8, host)?;
    'blk_22: {
        if ops::i32_or(ops::i32_ge_u(l8, l4), ops::i32_ne(s_i32_1, 1116317i32)) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
            return Ok(0i32);
        }
    }
    l9 = ops::i32_add(l8, 1i32);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l10, host)?;
    'blk_23: {
        if ops::i32_eqz(s_i32_0) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, s_i32_1, host)?;
    l11 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l11, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l11, host)?;
    'blk_24: {
        if ops::i32_and(ops::i32_lt_u(l11, l4), ops::i32_or(ops::i32_eq(s_i32_1, 1116317i32), ops::i32_eq(s_i32_2, 1114386i32))) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l12, l6, l7, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l12, l9, l10, host)?;
    'blk_25: {
        if ops::i32_eqz(ops::i32_and(s_i32_0, s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, 10i32, 8295751898525622594i64, 26473i64, host)?;
            return Ok(0i32);
        }
    }
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_6dea24574d76(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    ops::i32_store(vm, 0, 8i32, 0u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    ops::i32_store(vm, 0, 12i32, 0u32, s_i32_1)?;
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_0f08d36a68fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, 0i32, 0u32)?;
    l0 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, 4i32, 0u32)?;
    l1 = s_i32_0;
    l2 = ops::i32_add(l0, l1);
    'blk_1: {
        if ops::i32_lt_u(l2, l0) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_2: {
        if ops::i32_gt_u(l2, 256i32) != 0 {
            s_i32_0 = l2;
        } else {
            s_i32_0 = 256i32;
        }
    }
    vm.heap_ptr = ops::i32_and(ops::i32_add(s_i32_0, 15i32), -16i32);
    vm.set_mapped_i32(g_map, 0usize, 0i32)?;
    vm.set_mapped_i64(g_map, 1usize, 0i64)?;
    vm.set_mapped_i32(g_map, 2usize, 0i32)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_add(l1, 8i32), host)?;
    l3 = s_i32_0;
    'blk_3: {
        if ops::i32_gt_u(l1, 0i32) != 0 {
            vm.memory_copy(0, 0, l3, l0, l1, host)?;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, host)?;
    l4 = s_i32_0;
    'blk_4: {
        if ops::i32_eqz(l4) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 11i32, 4909044991627911490i64, 4609123i64, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            return Ok(s_i32_0);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, 0i32, host)?;
    l6 = s_i32_0;
    'blk_5: {
        if ops::i32_ge_u(l6, l5) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 11i32, 7955925922743348549i64, 7632240i64, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            return Ok(s_i32_0);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l6, host)?;
    'blk_6: {
        if ops::i32_eq(s_i32_0, 1116050i32) != 0 {
            l6 = ops::i32_add(l6, 1i32);
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l6, host)?;
            'blk_7: {
                if ops::i32_or(ops::i32_ge_u(l6, l5), ops::i32_ne(s_i32_1, 1114753i32)) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 12i32, 4049643373095838018i64, 1852403744i64, host)?;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    return Ok(s_i32_0);
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, l6, host)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 12i32, 4049643373095838018i64, 1852403744i64, host)?;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    return Ok(s_i32_0);
                }
            }
            s_i64_0 = vm.get_mapped_i64(g_map, 3usize)?;
            s_i64_1 = vm.get_mapped_i64(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, s_i64_0, s_i64_1, host)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 12i32, 4049643373095838018i64, 1852403744i64, host)?;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    return Ok(s_i32_0);
                }
            }
            s_i64_0 = vm.get_mapped_i64(g_map, 3usize)?;
            l8 = s_i64_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
            l6 = s_i32_0;
            s_i64_0 = dispatch.call_p_unit_ret_i64(vm, c_map, 10usize, host)?;
            l7 = s_i64_0;
            'blk_10: {
                if ops::i64_lt_s(l7, 0i64) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    return Ok(s_i32_0);
                }
            }
            'blk_11: {
                if ops::i32_or(ops::i64_eqz(l7), ops::i64_gt_u(l8, l7)) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 11i32, 8243593094129150288i64, 6844513i64, host)?;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    return Ok(s_i32_0);
                }
            }
            'blk_12: {
                if ops::i64_lt_u(l8, l7) != 0 {
                    vm.set_mapped_i32(g_map, 0usize, 1i32)?;
                    vm.set_mapped_i64(g_map, 1usize, l8)?;
                }
            }
        }
    }
    'blk_13: {
        if ops::i32_ge_u(l6, l5) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 11i32, 7955925922743348549i64, 7632240i64, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            return Ok(s_i32_0);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l6, host)?;
    'blk_14: {
        if ops::i32_ne(s_i32_0, 1116304i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l6, host)?;
            'blk_15: {
                if ops::i32_eq(s_i32_0, 1116333i32) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 12i32, 7575145168716788819i64, 812851310i64, host)?;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    return Ok(s_i32_0);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, l6, host)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 11i32, 7955925922743348549i64, 7632240i64, host)?;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    return Ok(s_i32_0);
                }
            }
            s_i64_0 = vm.get_mapped_i64(g_map, 3usize)?;
            l8 = s_i64_0;
            s_i64_0 = vm.get_mapped_i64(g_map, 4usize)?;
            l9 = s_i64_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
            l10 = s_i32_0;
            'blk_17: {
                if ops::i32_ne(l10, l5) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 12i32, 7453010347690127956i64, 1802466336i64, host)?;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    return Ok(s_i32_0);
                }
            }
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l8, l9, host)?;
            'blk_18: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    return Ok(s_i32_0);
                }
            }
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l8, l9, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l11, 0i32, host)?;
            l12 = s_i32_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l4, l6, l5, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l11, 0i32, host)?;
            l12 = s_i32_0;
            'blk_19: {
                if ops::i32_eqz(l12) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, 12i32, 2320282152935383362i64, 1935961965i64, host)?;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    return Ok(s_i32_0);
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l12, host)?;
    l13 = s_i32_0;
    'blk_20: {
        if ops::i32_eqz(l13) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            return Ok(s_i32_0);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l13, host)?;
    vm.deduct_1(host)?;
    'blk_21: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l17 = l11;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l12, l14, l13, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, l12, l16, l11, host)?;
            l17 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l17, host)?;
    l18 = s_i32_0;
    'blk_22: {
        if ops::i32_eqz(l18) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            return Ok(s_i32_0);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l18, host)?;
    return Ok(s_i32_0);
    }

}
