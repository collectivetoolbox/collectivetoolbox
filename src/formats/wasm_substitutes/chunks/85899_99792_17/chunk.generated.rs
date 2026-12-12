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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_17`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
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

    #[inline(never)]
    pub fn f_0d7819f50fac_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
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
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            let __t0 = l0;
            let __t1 = l2;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t0, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 8u32)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l6)) != 0 {
                break 'blk_3;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
            l4 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_5: {
                if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                    l6 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
                    l7 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l5, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                    l4 = s_i64_0;
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l8 = s_i32_3;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l9 = s_i32_4;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    s_i32_5 = ops::i32_load(vm, 0, l3, 0u32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l10 = s_i32_6;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l5, host)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l11 = s_i32_8;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l12 = s_i32_9;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l13 = s_i32_10;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, 16i32, 0i32, s_i32_2, l8, l9, s_i32_5, l10, s_i32_7, l11, l12, l13, host)?;
    l14 = s_i32_0;
    l15 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
    }

    #[inline(never)]
    pub fn f_0d7819f50fac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0d7819f50fac_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_99cbcc266eb4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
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
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l2, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l5)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            'blk_4: {
                if ops::i32_ne(s_i32_0, 2458i32) != 0 {
                    l5 = 1i32;
                } else {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                    l3 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l3, host)?;
                    l6 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l6, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, s_i64_1, host)?;
                    l3 = s_i64_0;
                    l7 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 0i32, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l9 = l10;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_5: {
                        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 10usize, l0, s_i64_1, 316i32, host)?;
                            l3 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l3, host)?;
                            l11 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l11, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                            l12 = s_i32_0;
                            l7 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
                            l9 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
                            l3 = s_i64_0;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                    l13 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 0u32)?;
                    l14 = s_i32_1;
                    l15 = l7;
                    l16 = l8;
                    l17 = l9;
                    s_i32_1 = ops::i32_load(vm, 0, l13, 0u32)?;
                    l18 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                    l19 = s_i32_1;
                    ops::i32_store(vm, 0, l19, 0u32, l14)?;
                    ops::i32_store8(vm, 0, l19, 4u32, l15)?;
                    ops::i32_store(vm, 0, l19, 8u32, l16)?;
                    ops::i32_store(vm, 0, l19, 12u32, l17)?;
                    ops::i32_store(vm, 0, l19, 16u32, l18)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l4, l19, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l13, 8u32)?;
                    l3 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l3, host)?;
    l3 = s_i64_0;
    l20 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 16u32, l22)?;
    l21 = l23;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_7: {
        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
            l3 = s_i64_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l24 = s_i32_0;
            l20 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 24i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 16u32, l25)?;
            ops::i32_store(vm, 0, l27, 20u32, l26)?;
            l21 = l27;
            s_i64_0 = ops::i64_load(vm, 0, l24, 8u32)?;
            l3 = s_i64_0;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 10usize, l0, l3, 2457i32, host)?;
    l3 = s_i64_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l28 = s_i32_3;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l29 = s_i32_4;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l30 = s_i32_6;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l31 = s_i32_8;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l4, host)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l32 = s_i32_10;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, 39i32, l20, s_i32_2, l28, l29, s_i32_5, l30, l21, l31, s_i32_9, l32, host)?;
    l33 = s_i32_0;
    l34 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    l36 = l35;
    return Ok(l36);
    }

    #[inline(never)]
    pub fn f_7212beda5000(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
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
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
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
    let mut l110: i64 = 0i64;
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
    let mut l121: i64 = 0i64;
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
    let mut l140: i64 = 0i64;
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
    let mut l155: i64 = 0i64;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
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
    'blk_1: {
        if ops::i32_eq(l2, 517i32) != 0 {
            l4 = 1i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, 0i32, 1i32, l5, host)?;
            l6 = s_i32_0;
            l7 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l2, 518i32) != 0 {
            l10 = 1i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_2;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, 0i32, 0i32, l11, host)?;
            l12 = s_i32_0;
            l13 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l10)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    'blk_3: {
        if ops::i32_eq(l2, 6i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 8u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 65536i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l18 = s_i32_0;
            l19 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l16, 12u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_4;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_6;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l22 = s_i32_7;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_8;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_9;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_10;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, 1i32, ops::i32_or(l17, l18), s_i32_2, s_i32_3, l20, s_i32_5, l21, l22, l23, l24, l25, host)?;
            l26 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l16, 16u32)?;
            l27 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l19)?;
            ops::i32_store(vm, 0, l28, 4u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_6: {
        if ops::i32_eq(l2, 203i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l1, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l31 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l30, 4u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l32 = s_i32_4;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l33 = s_i32_6;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_7;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_8;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l36 = s_i32_9;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_10;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, 2i32, 0i32, s_i32_2, s_i32_3, l32, s_i32_5, l33, l34, l35, l36, l37, host)?;
            l38 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l30, 8u32)?;
            l39 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l31)?;
            ops::i32_store(vm, 0, l40, 4u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            return Ok(l41);
        } else {
        }
    }
    'blk_8: {
        if ops::i32_eq(l2, 260i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l1, host)?;
            l42 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
            l44 = s_i32_0;
            'blk_10: {
                if ops::i32_eq(l43, 264i32) != 0 {
                    l45 = 1i32;
                    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_3;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l47 = s_i32_6;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l48 = s_i32_7;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l49 = s_i32_8;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l50 = s_i32_9;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l51 = s_i32_10;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, 3i32, 0i32, s_i32_2, l46, l44, s_i32_5, l47, l48, l49, l50, l51, host)?;
                    l52 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l42, 16u32)?;
                    l53 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store8(vm, 0, l54, 0u32, l45)?;
                    ops::i32_store(vm, 0, l54, 4u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    return Ok(l55);
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l43, 640i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                    s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l56 = 1i32;
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l44, 0i64, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l57 = s_i32_3;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l58 = s_i32_4;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l59 = s_i32_6;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l60 = s_i32_7;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l61 = s_i32_8;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l62 = s_i32_9;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l63 = s_i32_10;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, 4i32, 0i32, s_i32_2, l57, l58, s_i32_5, l59, l60, l61, l62, l63, host)?;
                    l64 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l42, 16u32)?;
                    l65 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store8(vm, 0, l66, 0u32, l56)?;
                    ops::i32_store(vm, 0, l66, 4u32, l64)?;
                    ops::i64_store(vm, 0, l66, 8u32, l65)?;
                    l67 = l66;
                    return Ok(l67);
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_13: {
        if ops::i32_eq(l2, 2238i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l3, host)?;
            l68 = s_i32_0;
            l69 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l68, 0u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l70 = s_i32_2;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, 5i32, s_i32_1, l70, host)?;
            l71 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l68, 8u32)?;
            l72 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store8(vm, 0, l73, 0u32, l69)?;
            ops::i32_store(vm, 0, l73, 4u32, l71)?;
            ops::i64_store(vm, 0, l73, 8u32, l72)?;
            l74 = l73;
            return Ok(l74);
        } else {
        }
    }
    'blk_14: {
        if ops::i32_eq(l2, 2578i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l3, host)?;
            l75 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l75, 8u32)?;
            l76 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 14usize, 4i64, host)?;
            l77 = s_i32_0;
            l78 = 0i32;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l78)) != 0 {
                        break 'blk_15;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 15usize, l0, l76, host)?;
                    l76 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_17: {
                        if ops::i64_ge_u(l76, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l76, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_18: {
                        if ops::i32_eq(s_i32_0, 2579i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l76, 1i64, host)?;
                            l76 = s_i64_0;
                            l78 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l0, l76, host)?;
                            l79 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l79, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l77, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l79, 8u32)?;
                            l76 = s_i64_0;
                        }
                    }
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            l80 = 1i32;
            vm.deduct_1(host)?;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l81 = s_i32_3;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l82 = s_i32_4;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l75, 0u32)?;
            l83 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l84 = s_i32_6;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 16u32, l83)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l77, host)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l85 = s_i32_8;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l86 = s_i32_9;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l87 = s_i32_10;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, 6i32, 0i32, s_i32_2, l81, l82, s_i32_5, l84, s_i32_7, l85, l86, l87, host)?;
            l88 = s_i32_0;
            l89 = l76;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store8(vm, 0, l90, 0u32, l80)?;
            ops::i32_store(vm, 0, l90, 4u32, l88)?;
            ops::i64_store(vm, 0, l90, 8u32, l89)?;
            l91 = l90;
            return Ok(l91);
        } else {
        }
    }
    'blk_19: {
        if ops::i32_eq(l2, 2215i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l0, l3, host)?;
            l92 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l92, 0u32)?;
            l93 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l92, 8u32)?;
            l94 = s_i64_0;
            l95 = 0i64;
            'blk_20: {
                'blk_21: loop {
                    vm.deduct_1(host)?;
                    'blk_22: {
                        if ops::i64_lt_u(l95, l93) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, l0, l94, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_20;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 22usize, l0, l94, host)?;
                    l94 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l95, 1i64, host)?;
                    l95 = s_i64_0;
                    continue 'blk_21;
                    break 'blk_21;
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 14usize, l93, host)?;
            l96 = s_i32_0;
            l97 = 0i64;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l97, l93)) != 0 {
                        break 'blk_23;
                    }
                    'blk_25: {
                        if ops::i64_gt_u(l97, 0i64) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 23usize, l0, l94, 312i32, host)?;
                            l94 = s_i64_0;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l0, l94, host)?;
                    l98 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l98, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l96, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l98, 8u32)?;
                    l94 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l97, 1i64, host)?;
                    l97 = s_i64_0;
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 23usize, l0, l94, 2216i32, host)?;
            l94 = s_i64_0;
            l99 = 1i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l96, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, 7i32, 0i32, s_i32_2, host)?;
            l100 = s_i32_0;
            l101 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store8(vm, 0, l102, 0u32, l99)?;
            ops::i32_store(vm, 0, l102, 4u32, l100)?;
            ops::i64_store(vm, 0, l102, 8u32, l101)?;
            l103 = l102;
            return Ok(l103);
        } else {
        }
    }
    'blk_26: {
        if ops::i32_eq(l2, 2547i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l0, l3, host)?;
            l104 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l104, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l0, s_i64_1, host)?;
            l105 = s_i32_0;
            vm.deduct_1(host)?;
            s_i64_0 = ops::i64_load(vm, 0, l105, 0u32)?;
            'blk_27: {
                if ops::i64_gt_u(s_i64_0, 4294967295i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l106 = 1i32;
            s_i64_1 = ops::i64_load(vm, 0, l105, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 24usize, s_i64_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l104, 0u32)?;
            l107 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l108 = s_i32_2;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l108, 16u32, l107)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, 8i32, s_i32_1, l108, host)?;
            l109 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l105, 8u32)?;
            l110 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store8(vm, 0, l111, 0u32, l106)?;
            ops::i32_store(vm, 0, l111, 4u32, l109)?;
            ops::i64_store(vm, 0, l111, 8u32, l110)?;
            l112 = l111;
            return Ok(l112);
        } else {
        }
    }
    'blk_28: {
        if ops::i32_eq(l2, 2548i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l0, l3, host)?;
            l113 = s_i32_0;
            vm.deduct_1(host)?;
            s_i64_1 = ops::i64_load(vm, 0, l113, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l0, s_i64_1, host)?;
            l114 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l114, 0u32)?;
            'blk_29: {
                if ops::i64_gt_u(s_i64_0, 4294967295i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l114, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l0, s_i64_1, host)?;
            l115 = s_i32_0;
            l116 = 1i32;
            s_i64_1 = ops::i64_load(vm, 0, l114, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 24usize, s_i64_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l113, 0u32)?;
            l117 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l115, 0u32)?;
            l118 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l119 = s_i32_2;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l119, 16u32, l117)?;
            ops::i32_store(vm, 0, l119, 20u32, l118)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, 9i32, s_i32_1, l119, host)?;
            l120 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l115, 8u32)?;
            l121 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l122 = s_i32_0;
            ops::i32_store8(vm, 0, l122, 0u32, l116)?;
            ops::i32_store(vm, 0, l122, 4u32, l120)?;
            ops::i64_store(vm, 0, l122, 8u32, l121)?;
            l123 = l122;
            return Ok(l123);
        } else {
        }
    }
    'blk_30: {
        if ops::i32_eq(l2, 2580i32) != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l3, host)?;
            l124 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l124, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l0, s_i64_1, host)?;
            l125 = s_i32_0;
            l126 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l127 = s_i32_3;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l128 = s_i32_4;
            ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
            ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l124, 0u32)?;
            l129 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l130 = s_i32_6;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l130, 16u32, l129)?;
            s_i32_7 = ops::i32_load(vm, 0, l125, 0u32)?;
            l131 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l132 = s_i32_7;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l132, 16u32, l131)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l133 = s_i32_8;
            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l134 = s_i32_9;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l135 = s_i32_10;
            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
            ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, 10i32, 0i32, s_i32_2, l127, l128, s_i32_5, l130, l132, l133, l134, l135, host)?;
            l136 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l125, 8u32)?;
            l137 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l138 = s_i32_0;
            ops::i32_store8(vm, 0, l138, 0u32, l126)?;
            ops::i32_store(vm, 0, l138, 4u32, l136)?;
            ops::i64_store(vm, 0, l138, 8u32, l137)?;
            l139 = l138;
            return Ok(l139);
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_31: {
        if ops::i32_eq(l2, 2202i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 15usize, l0, l3, host)?;
            l140 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l142 = s_i32_0;
            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
            ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
            l141 = l142;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_32: {
                if ops::i64_lt_u(l140, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l140, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l140, 1i64, host)?;
                    l140 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l140, host)?;
                    l143 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l143, 0u32)?;
                    l144 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l145 = s_i32_0;
                    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                    ops::i32_store(vm, 0, l145, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l145, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l145, 16u32, l144)?;
                    l141 = l145;
                    s_i64_0 = ops::i64_load(vm, 0, l143, 8u32)?;
                    l140 = s_i64_0;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, l0, l140, host)?;
            l146 = s_i32_0;
            l147 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l148 = s_i32_3;
            ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
            ops::i32_store(vm, 0, l148, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l148, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l149 = s_i32_4;
            ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
            ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l146, 0u32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l150 = s_i32_7;
            ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
            ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l151 = s_i32_8;
            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
            ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l152 = s_i32_9;
            ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
            ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l153 = s_i32_10;
            ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
            ops::i32_store(vm, 0, l153, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l153, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, 11i32, 0i32, s_i32_2, l148, l149, s_i32_5, l141, l150, l151, l152, l153, host)?;
            l154 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l146, 8u32)?;
            l155 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l156 = s_i32_0;
            ops::i32_store8(vm, 0, l156, 0u32, l147)?;
            ops::i32_store(vm, 0, l156, 4u32, l154)?;
            ops::i64_store(vm, 0, l156, 8u32, l155)?;
            l157 = l156;
            return Ok(l157);
        } else {
        }
    }
    l158 = 0i32;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 26usize, host)?;
    l159 = s_i32_0;
    l160 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l161 = s_i32_0;
    ops::i32_store8(vm, 0, l161, 0u32, l158)?;
    ops::i32_store(vm, 0, l161, 4u32, l159)?;
    ops::i64_store(vm, 0, l161, 8u32, l160)?;
    l162 = l161;
    return Ok(l162);
    }

    #[inline(never)]
    pub fn f_6a7d97ca54bc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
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
    let mut l41: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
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
    let mut l103: i32 = 0i32;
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
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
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
    let mut l164: i64 = 0i64;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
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
    'blk_1: {
        if ops::i32_eq(l2, 2198i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l4 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l4, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l5 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l5, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l6 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l7 = l8;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_2: {
                if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l6, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l6, 1i64, host)?;
                    l6 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l6, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l11, 16u32, l10)?;
                    l7 = l11;
                    s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
                    l6 = s_i64_0;
                }
            }
            l12 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l5, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l13 = s_i32_4;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l4, 0u32)?;
            l14 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l15 = s_i32_6;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 16u32, l14)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l16 = s_i32_8;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l17 = s_i32_9;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l18 = s_i32_10;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, 12i32, 0i32, s_i32_2, s_i32_3, l13, s_i32_5, l15, l7, l16, l17, l18, host)?;
            l19 = s_i32_0;
            l20 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l12)?;
            ops::i32_store(vm, 0, l21, 4u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    'blk_4: {
        if ops::i32_eq(l2, 2199i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l3, host)?;
            l23 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l23, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l24 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l24, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l25 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l25, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            l27 = s_i32_0;
            l28 = 1i32;
            s_i32_1 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
            s_i32_0 = 13i32;
            'blk_5: {
                if s_i32_1 != 0 {
                    s_i32_1 = 1i32;
                } else {
                    s_i32_1 = 0i32;
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l27, 4u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l25, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l29 = s_i32_4;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l24, 0u32)?;
            l30 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l31 = s_i32_6;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l31, 16u32, l30)?;
            s_i32_7 = ops::i32_load(vm, 0, l26, 0u32)?;
            l32 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l33 = s_i32_7;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l33, 16u32, l32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l34 = s_i32_8;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l35 = s_i32_9;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l36 = s_i32_10;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, l29, s_i32_5, l31, l33, l34, l35, l36, host)?;
            l37 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l26, 8u32)?;
            l38 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store8(vm, 0, l39, 0u32, l28)?;
            ops::i32_store(vm, 0, l39, 4u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            return Ok(l40);
        } else {
        }
    }
    'blk_6: {
        if ops::i32_eq(l2, 2201i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l3, host)?;
            l41 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l42 = l43;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_7: {
                if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l41, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l41, 1i64, host)?;
                    l41 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l41, host)?;
                    l44 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l46, 16u32, l45)?;
                    l42 = l46;
                    s_i64_0 = ops::i64_load(vm, 0, l44, 8u32)?;
                    l41 = s_i64_0;
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l41, host)?;
            l47 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l47, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l48 = s_i32_0;
            l49 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l47, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l50 = s_i32_4;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l48, 0u32)?;
            l51 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l52 = s_i32_7;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l52, 16u32, l51)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l53 = s_i32_8;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l54 = s_i32_9;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l55 = s_i32_10;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, 14i32, 0i32, s_i32_2, s_i32_3, l50, s_i32_5, l42, l52, l53, l54, l55, host)?;
            l56 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l48, 8u32)?;
            l57 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i32_store8(vm, 0, l58, 0u32, l49)?;
            ops::i32_store(vm, 0, l58, 4u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            return Ok(l59);
        } else {
        }
    }
    'blk_9: {
        if ops::i32_eq(l2, 2203i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l1, host)?;
            l60 = s_i32_0;
            l61 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l62 = s_i32_3;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l63 = s_i32_4;
            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l64 = s_i32_6;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l65 = s_i32_7;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l66 = s_i32_8;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l67 = s_i32_9;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            s_i32_10 = ops::i32_load(vm, 0, l60, 0u32)?;
            l68 = s_i32_10;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l69 = s_i32_10;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 16u32, l68)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, 15i32, 0i32, s_i32_2, l62, l63, s_i32_5, l64, l65, l66, l67, l69, host)?;
            l70 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l60, 8u32)?;
            l71 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store8(vm, 0, l72, 0u32, l61)?;
            ops::i32_store(vm, 0, l72, 4u32, l70)?;
            ops::i64_store(vm, 0, l72, 8u32, l71)?;
            l73 = l72;
            return Ok(l73);
        } else {
        }
    }
    'blk_10: {
        if ops::i32_eq(l2, 2211i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l3, host)?;
            l74 = s_i32_0;
            l75 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
            l76 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l74, 8u32)?;
            l77 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store8(vm, 0, l78, 0u32, l75)?;
            ops::i32_store(vm, 0, l78, 4u32, l76)?;
            ops::i64_store(vm, 0, l78, 8u32, l77)?;
            l79 = l78;
            return Ok(l79);
        } else {
        }
    }
    'blk_11: {
        if ops::i32_eq(l2, 2213i32) != 0 {
            vm.deduct_1(host)?;
            l80 = l3;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, 8i64, host)?;
            l81 = s_i32_0;
            l82 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l82)) != 0 {
                        break 'blk_12;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l80, host)?;
                    l80 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_14: {
                        if ops::i64_ge_u(l80, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l80, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    'blk_15: {
                        if ops::i32_eq(s_i32_0, 2214i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l80, 1i64, host)?;
                            l80 = s_i64_0;
                            l82 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l80, host)?;
                            l83 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l83, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l81, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l83, 8u32)?;
                            l80 = s_i64_0;
                        }
                    }
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l81, host)?;
            l84 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
            'blk_16: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l85 = 1i32;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 18usize, host)?;
                    l86 = s_i32_0;
                    l87 = l80;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store8(vm, 0, l88, 0u32, l85)?;
                    ops::i32_store(vm, 0, l88, 4u32, l86)?;
                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                    l89 = l88;
                    return Ok(l89);
                } else {
                    l90 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, 17i32, 0i32, l84, host)?;
                    l91 = s_i32_0;
                    l92 = l80;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store8(vm, 0, l93, 0u32, l90)?;
                    ops::i32_store(vm, 0, l93, 4u32, l91)?;
                    ops::i64_store(vm, 0, l93, 8u32, l92)?;
                    l94 = l93;
                    return Ok(l94);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_17: {
        if ops::i32_eq(l2, 2448i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l3, host)?;
            l95 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l95, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l96 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l96, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l97 = s_i32_0;
            l98 = 1i32;
            s_i32_2 = ops::i32_load(vm, 0, l95, 0u32)?;
            l99 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l96, 0u32)?;
            l100 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l97, 0u32)?;
            l101 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l102 = s_i32_2;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l102, 16u32, l99)?;
            ops::i32_store(vm, 0, l102, 20u32, l100)?;
            ops::i32_store(vm, 0, l102, 24u32, l101)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, 18i32, 0i32, l102, host)?;
            l103 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l97, 8u32)?;
            l104 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l105 = s_i32_0;
            ops::i32_store8(vm, 0, l105, 0u32, l98)?;
            ops::i32_store(vm, 0, l105, 4u32, l103)?;
            ops::i64_store(vm, 0, l105, 8u32, l104)?;
            l106 = l105;
            return Ok(l106);
        } else {
        }
    }
    'blk_18: {
        if ops::i32_eq(l2, 2449i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l3, host)?;
            l107 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l107, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l108 = s_i32_0;
            l109 = 1i32;
            s_i32_2 = ops::i32_load(vm, 0, l107, 0u32)?;
            l110 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l108, 0u32)?;
            l111 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l112 = s_i32_2;
            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
            ops::i32_store(vm, 0, l112, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l112, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l112, 16u32, l110)?;
            ops::i32_store(vm, 0, l112, 20u32, l111)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, 19i32, 0i32, l112, host)?;
            l113 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l108, 8u32)?;
            l114 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l115 = s_i32_0;
            ops::i32_store8(vm, 0, l115, 0u32, l109)?;
            ops::i32_store(vm, 0, l115, 4u32, l113)?;
            ops::i64_store(vm, 0, l115, 8u32, l114)?;
            l116 = l115;
            return Ok(l116);
        } else {
        }
    }
    'blk_19: {
        if ops::i32_eq(l2, 2450i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l117 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l117, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l118 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l118, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l119 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l119, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l120 = s_i32_0;
            l121 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l118, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l122 = s_i32_4;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l117, 0u32)?;
            l123 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l124 = s_i32_6;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l124, 16u32, l123)?;
            s_i32_7 = ops::i32_load(vm, 0, l119, 0u32)?;
            l125 = s_i32_7;
            s_i32_7 = ops::i32_load(vm, 0, l120, 0u32)?;
            l126 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l127 = s_i32_7;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l127, 16u32, l125)?;
            ops::i32_store(vm, 0, l127, 20u32, l126)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l128 = s_i32_8;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
            ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l129 = s_i32_9;
            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
            ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l130 = s_i32_10;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, 20i32, 0i32, s_i32_2, s_i32_3, l122, s_i32_5, l124, l127, l128, l129, l130, host)?;
            l131 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l120, 8u32)?;
            l132 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l133 = s_i32_0;
            ops::i32_store8(vm, 0, l133, 0u32, l121)?;
            ops::i32_store(vm, 0, l133, 4u32, l131)?;
            ops::i64_store(vm, 0, l133, 8u32, l132)?;
            l134 = l133;
            return Ok(l134);
        } else {
        }
    }
    'blk_20: {
        if ops::i32_eq(l2, 2451i32) != 0 {
            l135 = 1i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l136 = s_i32_2;
            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
            ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, 21i32, 0i32, l136, host)?;
            l137 = s_i32_0;
            l138 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l139 = s_i32_0;
            ops::i32_store8(vm, 0, l139, 0u32, l135)?;
            ops::i32_store(vm, 0, l139, 4u32, l137)?;
            ops::i64_store(vm, 0, l139, 8u32, l138)?;
            l140 = l139;
            return Ok(l140);
        } else {
        }
    }
    'blk_21: {
        if ops::i32_eq(l2, 2452i32) != 0 {
            l141 = 1i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l142 = s_i32_2;
            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
            ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, 22i32, 0i32, l142, host)?;
            l143 = s_i32_0;
            l144 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l145 = s_i32_0;
            ops::i32_store8(vm, 0, l145, 0u32, l141)?;
            ops::i32_store(vm, 0, l145, 4u32, l143)?;
            ops::i64_store(vm, 0, l145, 8u32, l144)?;
            l146 = l145;
            return Ok(l146);
        } else {
        }
    }
    'blk_22: {
        if ops::i32_eq(l2, 2453i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l3, host)?;
            l147 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.deduct_1(host)?;
            'blk_23: {
                if ops::i64_lt_u(l147, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l147, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_24: {
                if s_i32_0 != 0 {
                    l148 = 1i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l149 = s_i32_2;
                    ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
                    ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, 23i32, 0i32, l149, host)?;
                    l150 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l147, 1i64, host)?;
                    l151 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l152 = s_i32_0;
                    ops::i32_store8(vm, 0, l152, 0u32, l148)?;
                    ops::i32_store(vm, 0, l152, 4u32, l150)?;
                    ops::i64_store(vm, 0, l152, 8u32, l151)?;
                    l153 = l152;
                    return Ok(l153);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l147, host)?;
                    l154 = s_i32_0;
                    l155 = 1i32;
                    s_i32_2 = ops::i32_load(vm, 0, l154, 0u32)?;
                    l156 = s_i32_2;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l157 = s_i32_2;
                    ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
                    ops::i32_store(vm, 0, l157, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l157, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l157, 16u32, l156)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, 23i32, 0i32, l157, host)?;
                    l158 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l154, 8u32)?;
                    l159 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l160 = s_i32_0;
                    ops::i32_store8(vm, 0, l160, 0u32, l155)?;
                    ops::i32_store(vm, 0, l160, 4u32, l158)?;
                    ops::i64_store(vm, 0, l160, 8u32, l159)?;
                    l161 = l160;
                    return Ok(l161);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_25: {
        if ops::i32_eq(l2, 2455i32) != 0 {
            l162 = 1i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 18usize, host)?;
            l163 = s_i32_0;
            vm.deduct_1(host)?;
            l164 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l165 = s_i32_0;
            ops::i32_store8(vm, 0, l165, 0u32, l162)?;
            ops::i32_store(vm, 0, l165, 4u32, l163)?;
            ops::i64_store(vm, 0, l165, 8u32, l164)?;
            l166 = l165;
            return Ok(l166);
        } else {
        }
    }
    l167 = 0i32;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 18usize, host)?;
    l168 = s_i32_0;
    vm.deduct_1(host)?;
    l169 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l170 = s_i32_0;
    ops::i32_store8(vm, 0, l170, 0u32, l167)?;
    ops::i32_store(vm, 0, l170, 4u32, l168)?;
    ops::i64_store(vm, 0, l170, 8u32, l169)?;
    l171 = l170;
    return Ok(l171);
    }

    #[inline(never)]
    pub fn f_fe3b3e2bb662_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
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
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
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
    let mut l61: i64 = 0i64;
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
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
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
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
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
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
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
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l3 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l3, 0u32)?;
            l4 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l5 = s_i32_2;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, 25i32, l1, l5, host)?;
            l6 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l3, 8u32)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l10 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l10, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l11 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l10, 0u32)?;
            l12 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l11, 0u32)?;
            l13 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l14 = s_i32_2;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l14, 16u32, l12)?;
            ops::i32_store(vm, 0, l14, 20u32, l13)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, 26i32, l1, l14, host)?;
            l15 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
            l16 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l19 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l19, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l20 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l20, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l21 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l19, 0u32)?;
            l22 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l20, 0u32)?;
            l23 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l21, 0u32)?;
            l24 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l25 = s_i32_2;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l25, 16u32, l22)?;
            ops::i32_store(vm, 0, l25, 20u32, l23)?;
            ops::i32_store(vm, 0, l25, 24u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, 27i32, l1, l25, host)?;
            l26 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
            l27 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
        }
    }
    'blk_4: {
        if ops::i32_eq(l1, 2562i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l30 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l30, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
            l31 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l32 = s_i32_3;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l33 = s_i32_4;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l31, 0u32)?;
            l34 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l35 = s_i32_6;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l35, 16u32, l34)?;
            s_i32_7 = ops::i32_load(vm, 0, l30, 0u32)?;
            l36 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l37 = s_i32_7;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 16u32, l36)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l38 = s_i32_8;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l39 = s_i32_9;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l40 = s_i32_10;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 28i32, 0i32, s_i32_2, l32, l33, s_i32_5, l35, l37, l38, l39, l40, host)?;
            l41 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
            l42 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l41)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l1, 2227i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l2, host)?;
            l45 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
            l46 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 4i64, host)?;
            l47 = s_i32_0;
            l48 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l48)) != 0 {
                        break 'blk_6;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 13usize, l0, l46, host)?;
                    l46 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_8: {
                        if ops::i64_ge_u(l46, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l46, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    'blk_9: {
                        if ops::i32_eq(s_i32_0, 2228i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l46, 1i64, host)?;
                            l46 = s_i64_0;
                            l48 = 1i32;
                        } else {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 17usize, l0, l46, 2229i32, host)?;
                            l46 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, l46, host)?;
                            l49 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l49, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                            l50 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l49, 0u32)?;
                            l51 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l50, 0u32)?;
                            l52 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l53 = s_i32_1;
                            ops::i32_store(vm, 0, l53, 0u32, l51)?;
                            ops::i32_store(vm, 0, l53, 4u32, l52)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l47, l53, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l50, 8u32)?;
                            l46 = s_i64_0;
                        }
                    }
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
            'blk_10: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l54 = s_i32_3;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l55 = s_i32_4;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l45, 0u32)?;
            vm.deduct_1(host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l56 = s_i32_6;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_7;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l47, host)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l58 = s_i32_9;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l59 = s_i32_10;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 29i32, 0i32, s_i32_2, l54, l55, s_i32_5, l56, l57, s_i32_8, l58, l59, host)?;
            l60 = s_i32_0;
            l61 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            l63 = l62;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l63));
        } else {
        }
    }
    'blk_11: {
        if ops::i32_eq(l1, 2549i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l64 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l64, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, s_i64_1, host)?;
            l65 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l65, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l66 = s_i32_4;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l67 = s_i32_6;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            s_i32_7 = ops::i32_load(vm, 0, l64, 0u32)?;
            l68 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l69 = s_i32_7;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 16u32, l68)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l70 = s_i32_8;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l71 = s_i32_9;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l72 = s_i32_10;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 30i32, 0i32, s_i32_2, s_i32_3, l66, s_i32_5, l67, l69, l70, l71, l72, host)?;
            l73 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l65, 8u32)?;
            l74 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, l73)?;
            ops::i64_store(vm, 0, l75, 8u32, l74)?;
            l76 = l75;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l76));
        } else {
        }
    }
    'blk_12: {
        if ops::i32_eq(l1, 2550i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l77 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l77, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, s_i64_1, host)?;
            l78 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l78, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l79 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l78, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l80 = s_i32_4;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l81 = s_i32_6;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            s_i32_7 = ops::i32_load(vm, 0, l77, 0u32)?;
            l82 = s_i32_7;
            s_i32_7 = ops::i32_load(vm, 0, l79, 0u32)?;
            l83 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l84 = s_i32_7;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 16u32, l82)?;
            ops::i32_store(vm, 0, l84, 20u32, l83)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l85 = s_i32_8;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l86 = s_i32_9;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l87 = s_i32_10;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 31i32, 0i32, s_i32_2, s_i32_3, l80, s_i32_5, l81, l84, l85, l86, l87, host)?;
            l88 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l79, 8u32)?;
            l89 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, l88)?;
            ops::i64_store(vm, 0, l90, 8u32, l89)?;
            l91 = l90;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l91));
        } else {
        }
    }
    'blk_13: {
        if ops::i32_eq(l1, 2233i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l2, host)?;
            l92 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l92, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, s_i64_1, host)?;
            l93 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l93, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l94 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            l95 = l96;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_14: {
                if ops::i64_lt_u(l94, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l94, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l94, 1i64, host)?;
                    vm.deduct_1(host)?;
                    l94 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l94, host)?;
                    vm.deduct_1(host)?;
                    l97 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
                    l98 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                    ops::i32_store(vm, 0, l99, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l99, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l99, 16u32, l98)?;
                    l95 = l99;
                    s_i64_0 = ops::i64_load(vm, 0, l97, 8u32)?;
                    l94 = s_i64_0;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l93, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l100 = s_i32_4;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l92, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l101 = s_i32_6;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l102 = s_i32_8;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l103 = s_i32_9;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l104 = s_i32_10;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 32i32, 0i32, s_i32_2, s_i32_3, l100, s_i32_5, l101, l95, l102, l103, l104, host)?;
            l105 = s_i32_0;
            l106 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, l105)?;
            ops::i64_store(vm, 0, l107, 8u32, l106)?;
            l108 = l107;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l108));
        } else {
        }
    }
    'blk_16: {
        if ops::i32_eq(l1, 2234i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l2, host)?;
            l109 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l110 = s_i32_3;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l111 = s_i32_4;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            vm.deduct_1(host)?;
            s_i32_6 = ops::i32_load(vm, 0, l109, 0u32)?;
            l112 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l113 = s_i32_6;
            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
            ops::i32_store(vm, 0, l113, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l113, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l113, 16u32, l112)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l114 = s_i32_7;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l115 = s_i32_8;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l116 = s_i32_9;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l117 = s_i32_10;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 33i32, 0i32, s_i32_2, l110, l111, s_i32_5, l113, l114, l115, l116, l117, host)?;
            l118 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l109, 8u32)?;
            l119 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store(vm, 0, l120, 0u32, l118)?;
            ops::i64_store(vm, 0, l120, 8u32, l119)?;
            l121 = l120;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l121));
        } else {
        }
    }
    'blk_17: {
        if ops::i32_eq(l1, 2235i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_18: {
                if ops::i32_eq(l1, 2236i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_19: {
                        if ops::i32_eq(l1, 2237i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l1, 2551i32);
                        }
                    }
                }
            }
        }
    }
    'blk_20: {
        if s_i32_0 != 0 {
            l122 = l2;
            'blk_21: {
                if ops::i32_eq(l1, 2551i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l122, host)?;
                    l127 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l127, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                    l128 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l127, 0u32)?;
                    l125 = s_i32_0;
                    l126 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l128, 0u32)?;
                    l123 = s_i32_0;
                    l124 = 1i32;
                    s_i64_0 = ops::i64_load(vm, 0, l128, 8u32)?;
                    l122 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l122, host)?;
                    l129 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l129, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    l130 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l129, 0u32)?;
                    l123 = s_i32_0;
                    l124 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l130, 0u32)?;
                    l125 = s_i32_0;
                    l126 = 1i32;
                    s_i64_0 = ops::i64_load(vm, 0, l130, 8u32)?;
                    l122 = s_i64_0;
                }
            }
            vm.deduct_1(host)?;
            'blk_22: {
                if ops::i32_eq(l1, 2235i32) != 0 {
                    s_i32_0 = 34i32;
                } else {
                    'blk_23: {
                        if ops::i32_eq(l1, 2236i32) != 0 {
                            s_i32_0 = 35i32;
                        } else {
                            'blk_24: {
                                if ops::i32_eq(l1, 2237i32) != 0 {
                                    s_i32_0 = 36i32;
                                } else {
                                    s_i32_0 = 37i32;
                                }
                            }
                        }
                    }
                }
            }
            l131 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l132 = s_i32_3;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l133 = s_i32_4;
            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_0 = l131;
            s_i32_1 = 0i32;
            s_i32_3 = l132;
            s_i32_4 = l133;
            'blk_25: {
                if ops::i32_eqz(l124) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l134 = l123;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l135 = s_i32_6;
            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
            ops::i32_store(vm, 0, l135, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l135, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l135, 16u32, l134)?;
            s_i32_6 = l135;
            'blk_26: {
                if ops::i32_eqz(l126) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l136 = l125;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l137 = s_i32_7;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l137, 16u32, l136)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l138 = s_i32_8;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l139 = s_i32_9;
            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
            ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l140 = s_i32_10;
            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
            ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, l137, l138, l139, l140, host)?;
            l141 = s_i32_0;
            l142 = l122;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l143 = s_i32_0;
            ops::i32_store(vm, 0, l143, 0u32, l141)?;
            ops::i64_store(vm, 0, l143, 8u32, l142)?;
            l144 = l143;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l144));
        } else {
        }
    }
    'blk_27: {
        if ops::i32_eq(l1, 2552i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l1, 2459i32);
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l145 = s_i32_0;
            'blk_29: {
                if ops::i32_eq(l1, 2552i32) != 0 {
                    s_i32_0 = 38i32;
                } else {
                    s_i32_0 = 40i32;
                }
            }
            l146 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l145, 0u32)?;
            l147 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l148 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
            ops::i32_store(vm, 0, l148, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l148, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l148, 16u32, l147)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l146, 0i32, l148, host)?;
            l149 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l145, 8u32)?;
            l150 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l151 = s_i32_0;
            ops::i32_store(vm, 0, l151, 0u32, l149)?;
            ops::i64_store(vm, 0, l151, 8u32, l150)?;
            l152 = l151;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l152));
        } else {
        }
    }
    'blk_30: {
        if ops::i32_eq(l1, 2456i32) != 0 {
            let __t0 = l0;
            let __t1 = l2;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 21usize, __t0, __t1);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_fe3b3e2bb662(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_fe3b3e2bb662_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f34ede65f809(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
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
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l7 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l7, 255i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 2i64, host)?;
            l8 = s_i64_0;
            l9 = l2;
            l10 = l3;
            l11 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l8)?;
            ops::i64_store(vm, 0, l12, 8u32, l9)?;
            ops::i64_store(vm, 0, l12, 16u32, l10)?;
            ops::i32_store8(vm, 0, l12, 24u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l7, 270i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
            l14 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
            l15 = s_i64_0;
            l16 = l2;
            l17 = l3;
            l18 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l19 = s_i32_0;
            ops::i64_store(vm, 0, l19, 0u32, l15)?;
            ops::i64_store(vm, 0, l19, 8u32, l16)?;
            ops::i64_store(vm, 0, l19, 16u32, l17)?;
            ops::i32_store8(vm, 0, l19, 24u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    'blk_3: {
        if ops::i32_eq(l7, 260i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l1, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l21, 16u32)?;
            l22 = s_i64_0;
            l23 = l2;
            l24 = l3;
            l25 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l26 = s_i32_0;
            ops::i64_store(vm, 0, l26, 0u32, l22)?;
            ops::i64_store(vm, 0, l26, 8u32, l23)?;
            ops::i64_store(vm, 0, l26, 16u32, l24)?;
            ops::i32_store8(vm, 0, l26, 24u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l7, 203i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l1, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
            l29 = s_i64_0;
            l30 = l2;
            l31 = l3;
            l32 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l33 = s_i32_0;
            ops::i64_store(vm, 0, l33, 0u32, l29)?;
            ops::i64_store(vm, 0, l33, 8u32, l30)?;
            ops::i64_store(vm, 0, l33, 16u32, l31)?;
            ops::i32_store8(vm, 0, l33, 24u32, l32)?;
            l34 = l33;
            return Ok(l34);
        } else {
        }
    }
    'blk_7: {
        if ops::i32_eq(l7, 6i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l1, host)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l35, 16u32)?;
            l36 = s_i64_0;
            l37 = l2;
            l38 = l3;
            l39 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l40 = s_i32_0;
            ops::i64_store(vm, 0, l40, 0u32, l36)?;
            ops::i64_store(vm, 0, l40, 8u32, l37)?;
            ops::i64_store(vm, 0, l40, 16u32, l38)?;
            ops::i32_store8(vm, 0, l40, 24u32, l39)?;
            l41 = l40;
            return Ok(l41);
        } else {
        }
    }
    'blk_9: {
        if ops::i32_eq(l7, 2206i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l42 = s_i64_0;
            l43 = l2;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, 1i64, host)?;
            l44 = s_i64_0;
            l45 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l46 = s_i32_0;
            ops::i64_store(vm, 0, l46, 0u32, l42)?;
            ops::i64_store(vm, 0, l46, 8u32, l43)?;
            ops::i64_store(vm, 0, l46, 16u32, l44)?;
            ops::i32_store8(vm, 0, l46, 24u32, l45)?;
            l47 = l46;
            return Ok(l47);
        } else {
        }
    }
    'blk_10: {
        if ops::i32_eq(l7, 2207i32) != 0 {
            'blk_11: {
                if ops::i64_eq(l3, 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l48 = s_i64_0;
            l49 = l2;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l3, 1i64, host)?;
            l50 = s_i64_0;
            l51 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            vm.deduct_1(host)?;
            l52 = s_i32_0;
            ops::i64_store(vm, 0, l52, 0u32, l48)?;
            ops::i64_store(vm, 0, l52, 8u32, l49)?;
            ops::i64_store(vm, 0, l52, 16u32, l50)?;
            ops::i32_store8(vm, 0, l52, 24u32, l51)?;
            l53 = l52;
            return Ok(l53);
        } else {
        }
    }
    'blk_12: {
        if ops::i32_eq(l7, 2203i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l54 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
            l55 = s_i64_0;
            l56 = l3;
            l57 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l58 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l58, 0u32, l54)?;
            ops::i64_store(vm, 0, l58, 8u32, l55)?;
            ops::i64_store(vm, 0, l58, 16u32, l56)?;
            ops::i32_store8(vm, 0, l58, 24u32, l57)?;
            l59 = l58;
            return Ok(l59);
        } else {
        }
    }
    'blk_13: {
        if ops::i32_eq(l7, 2204i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l60 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l2, 1i64, host)?;
            l61 = s_i64_0;
            l62 = l3;
            vm.deduct_1(host)?;
            l63 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l64 = s_i32_0;
            ops::i64_store(vm, 0, l64, 0u32, l60)?;
            ops::i64_store(vm, 0, l64, 8u32, l61)?;
            ops::i64_store(vm, 0, l64, 16u32, l62)?;
            ops::i32_store8(vm, 0, l64, 24u32, l63)?;
            l65 = l64;
            return Ok(l65);
        } else {
        }
    }
    'blk_14: {
        if ops::i64_gt_u(l3, 0i64) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l66 = s_i64_0;
            l67 = l2;
            vm.deduct_1(host)?;
            l68 = l3;
            l69 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l70 = s_i32_0;
            ops::i64_store(vm, 0, l70, 0u32, l66)?;
            ops::i64_store(vm, 0, l70, 8u32, l67)?;
            ops::i64_store(vm, 0, l70, 16u32, l68)?;
            ops::i32_store8(vm, 0, l70, 24u32, l69)?;
            l71 = l70;
            return Ok(l71);
        } else {
        }
    }
    'blk_15: {
        if ops::i32_eq(l7, 2454i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            vm.deduct_1(host)?;
            l72 = s_i64_0;
            l73 = l2;
            l74 = l3;
            l75 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l76 = s_i32_0;
            ops::i64_store(vm, 0, l76, 0u32, l72)?;
            ops::i64_store(vm, 0, l76, 8u32, l73)?;
            ops::i64_store(vm, 0, l76, 16u32, l74)?;
            ops::i32_store8(vm, 0, l76, 24u32, l75)?;
            l77 = l76;
            return Ok(l77);
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_16: {
        if ops::i32_eq(l7, 2211i32) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, s_i64_1, host)?;
            l78 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_17: {
                if ops::i64_lt_u(l78, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l78, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l78, 1i64, host)?;
                    l79 = s_i64_0;
                    l80 = l2;
                    l81 = l3;
                    l82 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l83 = s_i32_0;
                    ops::i64_store(vm, 0, l83, 0u32, l79)?;
                    ops::i64_store(vm, 0, l83, 8u32, l80)?;
                    ops::i64_store(vm, 0, l83, 16u32, l81)?;
                    ops::i32_store8(vm, 0, l83, 24u32, l82)?;
                    l84 = l83;
                    return Ok(l84);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l78, host)?;
            l85 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            'blk_19: {
                if ops::i32_eq(s_i32_0, 2242i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 599i32);
                }
            }
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_0 = l87;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                } else {
                    s_i32_0 = l86;
                }
            }
            l88 = s_i32_0;
            s_i32_3 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l89 = s_i32_4;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l90 = s_i32_5;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l91 = s_i32_7;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l92 = s_i32_8;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l93 = s_i32_9;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l94 = s_i32_10;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            s_i32_11 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l95 = s_i32_11;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, 16i32, 0i32, s_i32_3, l89, l90, l88, l91, l92, l93, l94, l95, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l6, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l85, 8u32)?;
            l96 = s_i64_0;
            l97 = l2;
            l98 = l3;
            l99 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l100 = s_i32_0;
            ops::i64_store(vm, 0, l100, 0u32, l96)?;
            ops::i64_store(vm, 0, l100, 8u32, l97)?;
            ops::i64_store(vm, 0, l100, 16u32, l98)?;
            ops::i32_store8(vm, 0, l100, 24u32, l99)?;
            l101 = l100;
            return Ok(l101);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
    l102 = s_i64_0;
    l103 = l2;
    l104 = l3;
    l105 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l106 = s_i32_0;
    ops::i64_store(vm, 0, l106, 0u32, l102)?;
    ops::i64_store(vm, 0, l106, 8u32, l103)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l106, 16u32, l104)?;
    ops::i32_store8(vm, 0, l106, 24u32, l105)?;
    l107 = l106;
    return Ok(l107);
    }

    #[inline(never)]
    pub fn f_0fdec65bc44b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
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
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l2, 2217i32) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l6 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l6, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l7 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l7, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l8 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
            l10 = s_i32_0;
            l11 = 0i32;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l11)) != 0 {
                        break 'blk_2;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l9, host)?;
                    l9 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_4: {
                        if ops::i64_ge_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l9, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, 2218i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l9, 1i64, host)?;
                            l9 = s_i64_0;
                            l11 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l9, host)?;
                            l12 = s_i32_0;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                            l13 = s_i32_1;
                            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                            l14 = l13;
                            s_i32_1 = ops::i32_load(vm, 0, l12, 0u32)?;
                            l15 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                            l16 = s_i32_1;
                            ops::i32_store(vm, 0, l16, 0u32, l14)?;
                            ops::i32_store(vm, 0, l16, 4u32, l15)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l10, l16, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
                            l9 = s_i64_0;
                        }
                    }
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            s_i32_1 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            l17 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l7, 0u32)?;
            l18 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
            l19 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l10, host)?;
            l20 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i32_store8(vm, 0, l21, 0u32, l17)?;
            ops::i32_store(vm, 0, l21, 4u32, l18)?;
            ops::i32_store(vm, 0, l21, 8u32, l19)?;
            ops::i32_store(vm, 0, l21, 12u32, l20)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, l21, host)?;
            l22 = l9;
            return Ok(l22);
        } else {
        }
    }
    'blk_6: {
        if ops::i32_eq(l2, 2199i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l2, 2200i32);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l23 = ops::i32_eq(l2, 2200i32);
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l24 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l24, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
            l25 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l25, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l26 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l26, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l27 = s_i64_0;
            l28 = l23;
            s_i32_1 = ops::i32_load(vm, 0, l24, 0u32)?;
            l29 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l25, 0u32)?;
            l30 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
            l31 = s_i32_1;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l32 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 20i32, host)?;
            l33 = s_i32_1;
            ops::i32_store8(vm, 0, l33, 0u32, l28)?;
            ops::i32_store(vm, 0, l33, 4u32, l29)?;
            ops::i32_store(vm, 0, l33, 8u32, l30)?;
            ops::i32_store(vm, 0, l33, 12u32, l31)?;
            ops::i32_store(vm, 0, l33, 16u32, l32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l4, l33, host)?;
            l34 = l27;
            return Ok(l34);
        } else {
        }
    }
    'blk_8: {
        if ops::i32_eq(l2, 2203i32) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l35 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l35, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l36 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l36, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
            l37 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l38 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l38, 8u32)?;
            l39 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
            l40 = s_i32_0;
            l41 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l41)) != 0 {
                        break 'blk_9;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l39, host)?;
                    l39 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_11: {
                        if ops::i64_lt_u(l39, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l39, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 2205i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l39, 1i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                            l42 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
                            l43 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
                            l44 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                            l45 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                            l46 = s_i32_1;
                            ops::i32_store(vm, 0, l46, 0u32, l44)?;
                            ops::i32_store(vm, 0, l46, 4u32, l45)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l40, l46, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                            l39 = s_i64_0;
                        } else {
                            l41 = 1i32;
                        }
                    }
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l48 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                    l49 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    l51 = l50;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store8(vm, 0, l52, 0u32, l48)?;
                    ops::i32_store(vm, 0, l52, 4u32, l49)?;
                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                    s_i32_0 = l52;
                } else {
                    l53 = 0i32;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 15usize, host)?;
                    l54 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store8(vm, 0, l56, 0u32, l53)?;
                    ops::i32_store(vm, 0, l56, 4u32, l54)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    s_i32_0 = l56;
                }
            }
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 16usize, l0, l39, l57, host)?;
            l58 = s_i32_0;
            s_i32_1 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            l59 = s_i32_1;
            l60 = l47;
            s_i32_1 = ops::i32_load(vm, 0, l37, 0u32)?;
            l61 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l38, 0u32)?;
            l62 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l40, host)?;
            l63 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l64 = s_i32_1;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            s_i32_1 = ops::i32_load(vm, 0, l58, 0u32)?;
            l66 = s_i32_1;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 28i32, host)?;
            l67 = s_i32_1;
            ops::i32_store8(vm, 0, l67, 0u32, l59)?;
            ops::i32_store(vm, 0, l67, 4u32, l60)?;
            ops::i32_store(vm, 0, l67, 8u32, l61)?;
            ops::i32_store(vm, 0, l67, 12u32, l62)?;
            ops::i32_store(vm, 0, l67, 16u32, l63)?;
            ops::i32_store(vm, 0, l67, 20u32, l65)?;
            ops::i32_store(vm, 0, l67, 24u32, l66)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l5, l67, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l58, 8u32)?;
            l68 = s_i64_0;
            return Ok(l68);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_fce4dca608bd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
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
    let mut l40: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l2, 2223i32) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l8 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l8, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l9 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l9, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l10 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l10, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l11 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            l12 = s_i32_0;
            s_i32_1 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
            l13 = s_i32_1;
            s_i32_1 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
            l14 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l10, 0u32)?;
            l15 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l12, 0u32)?;
            l16 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l11, 0u32)?;
            l17 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i32_store8(vm, 0, l18, 0u32, l13)?;
            ops::i32_store8(vm, 0, l18, 1u32, l14)?;
            ops::i32_store(vm, 0, l18, 4u32, l15)?;
            ops::i32_store(vm, 0, l18, 8u32, l16)?;
            ops::i32_store(vm, 0, l18, 12u32, l17)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l4, l18, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
            l19 = s_i64_0;
            return Ok(l19);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l2, 2224i32) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l20 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l20, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l21 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l21, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            l22 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l22, 8u32)?;
            l23 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 4i64, host)?;
            l24 = s_i32_0;
            l25 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l25)) != 0 {
                        break 'blk_3;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l0, l23, host)?;
                    l23 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_5: {
                        if ops::i64_ge_u(l23, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l23, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    'blk_6: {
                        if ops::i32_eq(s_i32_0, 2225i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l23, 1i64, host)?;
                            l23 = s_i64_0;
                            l25 = 1i32;
                        } else {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 12usize, l0, l23, 2226i32, host)?;
                            l23 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l23, host)?;
                            l26 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l26, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
                            l27 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l27, 0u32)?;
                            l28 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                            l29 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                            l30 = s_i32_1;
                            ops::i32_store(vm, 0, l30, 0u32, l28)?;
                            ops::i32_store(vm, 0, l30, 4u32, l29)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l24, l30, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l27, 8u32)?;
                            l23 = s_i64_0;
                        }
                    }
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
            'blk_7: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_1 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
            l31 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l21, 0u32)?;
            l32 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
            l33 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l24, host)?;
            l34 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l35 = s_i32_1;
            ops::i32_store8(vm, 0, l35, 0u32, l31)?;
            ops::i32_store(vm, 0, l35, 4u32, l32)?;
            ops::i32_store(vm, 0, l35, 8u32, l33)?;
            ops::i32_store(vm, 0, l35, 12u32, l34)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, l35, host)?;
            l36 = l23;
            return Ok(l36);
        } else {
        }
    }
    'blk_8: {
        if ops::i32_eq(l2, 2230i32) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l37 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l38 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l38, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            l39 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l39, 8u32)?;
            l40 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 4i64, host)?;
            l41 = s_i32_0;
            l42 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l42)) != 0 {
                        break 'blk_9;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l0, l40, host)?;
                    l40 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_11: {
                        if ops::i64_ge_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l40, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    'blk_12: {
                        if ops::i32_eq(s_i32_0, 2231i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l40, 1i64, host)?;
                            l40 = s_i64_0;
                            l42 = 1i32;
                        } else {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 12usize, l0, l40, 2232i32, host)?;
                            l40 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l0, l40, host)?;
                            l40 = s_i64_0;
                            l43 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 0i32, host)?;
                            l44 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_13: {
                                if ops::i64_lt_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l40, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l40, 1i64, host)?;
                                    l40 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l40, host)?;
                                    l45 = s_i32_0;
                                    l43 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                                    l44 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
                                    l40 = s_i64_0;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l40, host)?;
                            l46 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l46, 0u32)?;
                            l47 = s_i32_1;
                            l48 = l43;
                            l49 = l44;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                            l50 = s_i32_1;
                            ops::i32_store(vm, 0, l50, 0u32, l47)?;
                            ops::i32_store8(vm, 0, l50, 4u32, l48)?;
                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l41, l50, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l46, 8u32)?;
                            l40 = s_i64_0;
                        }
                    }
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_1 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            l51 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l38, 0u32)?;
            l52 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l39, 0u32)?;
            l53 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l41, host)?;
            l54 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l55 = s_i32_1;
            ops::i32_store8(vm, 0, l55, 0u32, l51)?;
            ops::i32_store(vm, 0, l55, 4u32, l52)?;
            ops::i32_store(vm, 0, l55, 8u32, l53)?;
            ops::i32_store(vm, 0, l55, 12u32, l54)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, l55, host)?;
            l56 = l40;
            return Ok(l56);
        } else {
        }
    }
    'blk_15: {
        if ops::i32_eq(l2, 2199i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l2, 2200i32);
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            l57 = ops::i32_eq(l2, 2200i32);
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l58 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l58, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l59 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l59, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            l60 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l60, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
            l61 = s_i32_0;
            l62 = l57;
            s_i32_1 = ops::i32_load(vm, 0, l58, 0u32)?;
            l63 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l59, 0u32)?;
            l64 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l60, 0u32)?;
            l65 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l61, 0u32)?;
            l66 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 20i32, host)?;
            l67 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l67, 0u32, l62)?;
            ops::i32_store(vm, 0, l67, 4u32, l63)?;
            ops::i32_store(vm, 0, l67, 8u32, l64)?;
            ops::i32_store(vm, 0, l67, 12u32, l65)?;
            ops::i32_store(vm, 0, l67, 16u32, l66)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l67, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l61, 8u32)?;
            l68 = s_i64_0;
            return Ok(l68);
        } else {
        }
    }
    'blk_17: {
        if ops::i32_eq(l2, 2203i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l0, l1, host)?;
            l69 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l69, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l7, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l69, 8u32)?;
            l70 = s_i64_0;
            return Ok(l70);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_9adf95422141(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l8 = s_i32_0;
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l9, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 24u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l12 = 0i64;
                    'blk_4: {
                        'blk_5: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l12, l9)) != 0 {
                                break 'blk_4;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l12, host)?;
                            l13 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 24u32)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l13, 32u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l10, 32u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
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
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l12, 1i64, host)?;
                            l12 = s_i64_0;
                            continue 'blk_5;
                            break 'blk_5;
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 44u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                            l15 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                            l16 = s_i32_0;
                            l17 = 0i32;
                            'blk_11: {
                                'blk_12: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l17, l16) != 0 {
                                        break 'blk_11;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
                                    l18 = s_i32_0;
                                    'blk_13: {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                                        'blk_14: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                    }
                                    l17 = ops::i32_add(l17, 1i32);
                                    continue 'blk_12;
                                    break 'blk_12;
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l10, 48u32)?;
                            l19 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                            l20 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                            l21 = s_i32_0;
                            l22 = 0i32;
                            'blk_15: {
                                'blk_16: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l22, l21) != 0 {
                                        break 'blk_15;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l20, ops::i32_mul(l22, 4i32)), 0u32)?;
                                    l23 = s_i32_0;
                                    'blk_17: {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                                        'blk_18: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                    }
                                    l22 = ops::i32_add(l22, 1i32);
                                    continue 'blk_16;
                                    break 'blk_16;
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l10, 52u32)?;
                            l24 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                            l25 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                            l26 = s_i32_0;
                            l27 = 0i32;
                            'blk_19: {
                                'blk_20: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l27, l26) != 0 {
                                        break 'blk_19;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l25, ops::i32_mul(l27, 4i32)), 0u32)?;
                                    l28 = s_i32_0;
                                    'blk_21: {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
                                        'blk_22: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                    }
                                    l27 = ops::i32_add(l27, 1i32);
                                    continue 'blk_20;
                                    break 'blk_20;
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l10, 56u32)?;
                            l29 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                            l30 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                            l31 = s_i32_0;
                            l32 = 0i32;
                            'blk_23: {
                                'blk_24: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l32, l31) != 0 {
                                        break 'blk_23;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
                                    l33 = s_i32_0;
                                    'blk_25: {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
                                        'blk_26: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                    }
                                    l32 = ops::i32_add(l32, 1i32);
                                    continue 'blk_24;
                                    break 'blk_24;
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l10, 60u32)?;
                            l34 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                            l35 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                            l36 = s_i32_0;
                            l37 = 0i32;
                            'blk_27: {
                                'blk_28: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l37, l36) != 0 {
                                        break 'blk_27;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l35, ops::i32_mul(l37, 4i32)), 0u32)?;
                                    l38 = s_i32_0;
                                    'blk_29: {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                                        'blk_30: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                    }
                                    l37 = ops::i32_add(l37, 1i32);
                                    continue 'blk_28;
                                    break 'blk_28;
                                }
                            }
                        } else {
                        }
                    }
                }
            }
            s_i32_1 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 28u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l3, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 32u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l10, 40u32)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
            l41 = s_i32_0;
            l42 = 0i32;
            'blk_31: {
                'blk_32: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l42, l41) != 0 {
                        break 'blk_31;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l40, ops::i32_mul(l42, 4i32)), 0u32)?;
                    l43 = s_i32_0;
                    'blk_33: {
                        l44 = l11;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                        l45 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                        l46 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l43, 8u32)?;
                        l47 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                        l48 = s_i32_1;
                        ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                        ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                        l49 = l48;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                        l50 = s_i32_1;
                        ops::i32_store(vm, 0, l50, 0u32, l44)?;
                        ops::i32_store8(vm, 0, l50, 4u32, l45)?;
                        ops::i32_store(vm, 0, l50, 8u32, l46)?;
                        ops::i32_store(vm, 0, l50, 12u32, l47)?;
                        ops::i32_store(vm, 0, l50, 16u32, l49)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, l50, host)?;
                    }
                    l42 = ops::i32_add(l42, 1i32);
                    continue 'blk_32;
                    break 'blk_32;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 44u32)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            l53 = s_i32_0;
            l54 = 0i32;
            'blk_34: {
                'blk_35: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l54, l53) != 0 {
                        break 'blk_34;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l52, ops::i32_mul(l54, 4i32)), 0u32)?;
                    l55 = s_i32_0;
                    'blk_36: {
                        l56 = l11;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
                        l57 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l55, 4u32)?;
                        l58 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l55, 8u32)?;
                        l59 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                        l60 = s_i32_1;
                        ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                        ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                        l61 = l60;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                        l62 = s_i32_1;
                        ops::i32_store(vm, 0, l62, 0u32, l56)?;
                        ops::i32_store8(vm, 0, l62, 4u32, l57)?;
                        ops::i32_store(vm, 0, l62, 8u32, l58)?;
                        ops::i32_store(vm, 0, l62, 12u32, l59)?;
                        ops::i32_store(vm, 0, l62, 16u32, l61)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l6, l62, host)?;
                    }
                    l54 = ops::i32_add(l54, 1i32);
                    continue 'blk_35;
                    break 'blk_35;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 48u32)?;
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
            l65 = s_i32_0;
            l66 = 0i32;
            'blk_37: {
                'blk_38: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l66, l65) != 0 {
                        break 'blk_37;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 4i32)), 0u32)?;
                    l67 = s_i32_0;
                    'blk_39: {
                        l68 = l11;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
                        l69 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l67, 1u32)?;
                        l70 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l67, 4u32)?;
                        l71 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l67, 8u32)?;
                        l72 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 0i32, host)?;
                        l73 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                        l74 = s_i32_1;
                        ops::i32_store(vm, 0, l74, 0u32, l68)?;
                        ops::i32_store8(vm, 0, l74, 4u32, l69)?;
                        ops::i32_store8(vm, 0, l74, 5u32, l70)?;
                        ops::i32_store(vm, 0, l74, 8u32, l71)?;
                        ops::i32_store(vm, 0, l74, 12u32, l72)?;
                        ops::i32_store(vm, 0, l74, 16u32, l73)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l7, l74, host)?;
                    }
                    l66 = ops::i32_add(l66, 1i32);
                    continue 'blk_38;
                    break 'blk_38;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 52u32)?;
            l75 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
            l76 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
            l77 = s_i32_0;
            l78 = 0i32;
            'blk_40: {
                'blk_41: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l78, l77) != 0 {
                        break 'blk_40;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l76, ops::i32_mul(l78, 4i32)), 0u32)?;
                    l79 = s_i32_0;
                    'blk_42: {
                        l80 = l11;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
                        l81 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l79, 4u32)?;
                        l82 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l79, 8u32)?;
                        l83 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                        l84 = s_i32_1;
                        ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                        ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                        l85 = l84;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                        l86 = s_i32_1;
                        ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                        ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                        l87 = l86;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 24i32, host)?;
                        l88 = s_i32_1;
                        ops::i32_store(vm, 0, l88, 0u32, l80)?;
                        ops::i32_store8(vm, 0, l88, 4u32, l81)?;
                        ops::i32_store(vm, 0, l88, 8u32, l82)?;
                        ops::i32_store(vm, 0, l88, 12u32, l83)?;
                        ops::i32_store(vm, 0, l88, 16u32, l85)?;
                        ops::i32_store(vm, 0, l88, 20u32, l87)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l8, l88, host)?;
                    }
                    l78 = ops::i32_add(l78, 1i32);
                    continue 'blk_41;
                    break 'blk_41;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    l89 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    l90 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l4, host)?;
    l91 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l5, host)?;
    l92 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l6, host)?;
    l93 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l7, host)?;
    l94 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l8, host)?;
    l95 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l96 = s_i32_0;
    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
    ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
    l97 = l96;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l98 = s_i32_0;
    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
    l99 = l98;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 36i32, host)?;
    l100 = s_i32_0;
    ops::i32_store(vm, 0, l100, 0u32, l89)?;
    ops::i32_store(vm, 0, l100, 4u32, l90)?;
    ops::i32_store(vm, 0, l100, 8u32, l91)?;
    ops::i32_store(vm, 0, l100, 12u32, l92)?;
    ops::i32_store(vm, 0, l100, 16u32, l93)?;
    ops::i32_store(vm, 0, l100, 20u32, l94)?;
    ops::i32_store(vm, 0, l100, 24u32, l95)?;
    ops::i32_store(vm, 0, l100, 28u32, l97)?;
    ops::i32_store(vm, 0, l100, 32u32, l99)?;
    l101 = l100;
    return Ok(l101);
    }

    #[inline(never)]
    pub fn f_03d84b925e37(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_2: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l9 = s_i32_0;
            l10 = 0i64;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l5, l10, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                    l12 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, l2) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l9, host)?;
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
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l13 = l4;
                            l14 = 0i32;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l10, host)?;
                            l15 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l16 = s_i32_1;
                            ops::i32_store(vm, 0, l16, 0u32, l13)?;
                            ops::i32_store8(vm, 0, l16, 4u32, l14)?;
                            ops::i32_store(vm, 0, l16, 8u32, l15)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l16, host)?;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l10, 1i64, host)?;
                    l10 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l10 = 0i64;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l6, l10, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                    'blk_11: {
                        if ops::i32_eq(s_i32_0, l2) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                                    'blk_13: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l9, host)?;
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
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l19 = l4;
                            l20 = 1i32;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l10, host)?;
                            l21 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l22 = s_i32_1;
                            ops::i32_store(vm, 0, l22, 0u32, l19)?;
                            ops::i32_store8(vm, 0, l22, 4u32, l20)?;
                            ops::i32_store(vm, 0, l22, 8u32, l21)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l22, host)?;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l10, 1i64, host)?;
                    l10 = s_i64_0;
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            l10 = 0i64;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_15;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l7, l10, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                    'blk_17: {
                        if ops::i32_eq(s_i32_0, l2) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l9, host)?;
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
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l25 = l4;
                            l26 = 2i32;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l10, host)?;
                            l27 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l28 = s_i32_1;
                            ops::i32_store(vm, 0, l28, 0u32, l25)?;
                            ops::i32_store8(vm, 0, l28, 4u32, l26)?;
                            ops::i32_store(vm, 0, l28, 8u32, l27)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l28, host)?;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l10, 1i64, host)?;
                    l10 = s_i64_0;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            l10 = 0i64;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_21;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l8, l10, host)?;
                    l29 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                    'blk_23: {
                        if ops::i32_eq(s_i32_0, l2) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                                    'blk_25: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l9, host)?;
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
                    'blk_26: {
                        if s_i32_0 != 0 {
                            l31 = l4;
                            l32 = 3i32;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l10, host)?;
                            l33 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l34 = s_i32_1;
                            ops::i32_store(vm, 0, l34, 0u32, l31)?;
                            ops::i32_store8(vm, 0, l34, 4u32, l32)?;
                            ops::i32_store(vm, 0, l34, 8u32, l33)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l34, host)?;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l10, 1i64, host)?;
                    l10 = s_i64_0;
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_27: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = l35;
        } else {
            s_i32_0 = l4;
        }
    }
    l36 = s_i32_0;
    l37 = 0i64;
    'blk_28: {
        'blk_29: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_28;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l5, l37, host)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            'blk_30: {
                if ops::i32_eq(s_i32_0, l2) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                    'blk_31: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l35, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_32: {
                if s_i32_0 != 0 {
                    l39 = l36;
                    l40 = 0i32;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l37, host)?;
                    l41 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l42 = s_i32_1;
                    ops::i32_store(vm, 0, l42, 0u32, l39)?;
                    ops::i32_store8(vm, 0, l42, 4u32, l40)?;
                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l42, host)?;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l37, 1i64, host)?;
            l37 = s_i64_0;
            continue 'blk_29;
            break 'blk_29;
        }
    }
    l37 = 0i64;
    'blk_33: {
        'blk_34: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_33;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l6, l37, host)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
            'blk_35: {
                if ops::i32_eq(s_i32_0, l2) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l43, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l35, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_37: {
                if s_i32_0 != 0 {
                    l44 = l36;
                    l45 = 1i32;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l37, host)?;
                    l46 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l47 = s_i32_1;
                    ops::i32_store(vm, 0, l47, 0u32, l44)?;
                    ops::i32_store8(vm, 0, l47, 4u32, l45)?;
                    ops::i32_store(vm, 0, l47, 8u32, l46)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l47, host)?;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l37, 1i64, host)?;
            l37 = s_i64_0;
            continue 'blk_34;
            break 'blk_34;
        }
    }
    l37 = 0i64;
    'blk_38: {
        'blk_39: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_38;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l7, l37, host)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
            'blk_40: {
                if ops::i32_eq(s_i32_0, l2) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                    'blk_41: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l48, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l35, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_42: {
                if s_i32_0 != 0 {
                    l49 = l36;
                    l50 = 2i32;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l37, host)?;
                    l51 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l52 = s_i32_1;
                    ops::i32_store(vm, 0, l52, 0u32, l49)?;
                    ops::i32_store8(vm, 0, l52, 4u32, l50)?;
                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l52, host)?;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l37, 1i64, host)?;
            l37 = s_i64_0;
            continue 'blk_39;
            break 'blk_39;
        }
    }
    l37 = 0i64;
    'blk_43: {
        'blk_44: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_43;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l8, l37, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
            'blk_45: {
                if ops::i32_eq(s_i32_0, l2) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
                    'blk_46: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l53, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l35, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_47: {
                if s_i32_0 != 0 {
                    l54 = l36;
                    l55 = 3i32;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l37, host)?;
                    l56 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l57 = s_i32_1;
                    ops::i32_store(vm, 0, l57, 0u32, l54)?;
                    ops::i32_store8(vm, 0, l57, 4u32, l55)?;
                    ops::i32_store(vm, 0, l57, 8u32, l56)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l57, host)?;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l37, 1i64, host)?;
            l37 = s_i64_0;
            continue 'blk_44;
            break 'blk_44;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_615532da18e9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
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
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 36u32)?;
            l7 = s_i32_0;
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
                        s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                        l12 = s_i32_0;
                        l13 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
                        l15 = s_i32_0;
                        l16 = 0i64;
                        'blk_6: {
                            'blk_7: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_eqz(ops::i64_lt_u(l16, l4)) != 0 {
                                    break 'blk_6;
                                }
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l16, host)?;
                                l17 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l17, 24u32)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l17, 32u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l12, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_9: {
                                    if s_i32_0 != 0 {
                                        l13 = 1i32;
                                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l16, host)?;
                                        dispatch.call_p_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l6, l1, s_i32_2, l14, l15, host)?;
                                    } else {
                                    }
                                }
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l16, 1i64, host)?;
                                l16 = s_i64_0;
                                continue 'blk_7;
                                break 'blk_7;
                            }
                        }
                        'blk_10: {
                            if ops::i32_eqz(l13) != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_11: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                    }
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l3, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l3, host)?;
    l18 = s_i32_0;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_2528665ac503(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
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
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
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
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l8 = s_i32_0;
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l9, host)?;
            l12 = s_i32_0;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l2, l9, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l13)?;
            ops::i32_store(vm, 0, l17, 4u32, l14)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            s_i32_0 = ops::i32_load(vm, 0, l10, 40u32)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
            l21 = s_i32_0;
            l22 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l22, l21) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l20, ops::i32_mul(l22, 4i32)), 0u32)?;
                    l23 = s_i32_0;
                    'blk_5: {
                        s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                        l25 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                        l26 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                        l27 = s_i32_0;
                        l28 = 0i32;
                        'blk_6: {
                            'blk_7: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l28, l27) != 0 {
                                    break 'blk_6;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l26, ops::i32_mul(l28, 4i32)), 0u32)?;
                                l29 = s_i32_0;
                                'blk_8: {
                                    s_i32_4 = ops::i32_load(vm, 0, l29, 4u32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l1, l18, l11, s_i32_4, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l24, s_i32_1, host)?;
                                }
                                l28 = ops::i32_add(l28, 1i32);
                                continue 'blk_7;
                                break 'blk_7;
                            }
                        }
                        l30 = l12;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                        l31 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                        l32 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l23, 8u32)?;
                        l33 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l24, host)?;
                        l34 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                        l35 = s_i32_1;
                        ops::i32_store(vm, 0, l35, 0u32, l30)?;
                        ops::i32_store8(vm, 0, l35, 4u32, l31)?;
                        ops::i32_store(vm, 0, l35, 8u32, l32)?;
                        ops::i32_store(vm, 0, l35, 12u32, l33)?;
                        ops::i32_store(vm, 0, l35, 16u32, l34)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l35, host)?;
                    }
                    l22 = ops::i32_add(l22, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 44u32)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
            l38 = s_i32_0;
            l39 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l39, l38) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l37, ops::i32_mul(l39, 4i32)), 0u32)?;
                    l40 = s_i32_0;
                    'blk_11: {
                        s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                        l41 = s_i32_0;
                        l42 = 0i64;
                        'blk_12: {
                            'blk_13: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l40, 12u32)?;
                                s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l42, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_12;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, l42, host)?;
                                l43 = s_i32_0;
                                l44 = 0i64;
                                'blk_14: {
                                    'blk_15: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_eqz(ops::i64_lt_u(l44, l42)) != 0 {
                                            break 'blk_14;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, l44, host)?;
                                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                                        s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                                        'blk_16: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l44, 1i64, host)?;
                                        l44 = s_i64_0;
                                        continue 'blk_15;
                                        break 'blk_15;
                                    }
                                }
                                s_i32_3 = ops::i32_load(vm, 0, l43, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l1, l18, 1i32, s_i32_3, host)?;
                                l45 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 17i32, host)?;
                                'blk_17: {
                                    if s_i32_0 != 0 {
                                        return Err(WasmTrap::Unreachable);
                                    } else {
                                    }
                                }
                                s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                                l46 = s_i32_1;
                                l47 = l45;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l48 = s_i32_1;
                                ops::i32_store(vm, 0, l48, 0u32, l46)?;
                                ops::i32_store(vm, 0, l48, 4u32, l47)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l41, l48, host)?;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l42, 1i64, host)?;
                                l42 = s_i64_0;
                                continue 'blk_13;
                                break 'blk_13;
                            }
                        }
                        l49 = l12;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
                        l50 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l40, 4u32)?;
                        l51 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l40, 8u32)?;
                        l52 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l41, host)?;
                        l53 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                        l54 = s_i32_1;
                        ops::i32_store(vm, 0, l54, 0u32, l49)?;
                        ops::i32_store8(vm, 0, l54, 4u32, l50)?;
                        ops::i32_store(vm, 0, l54, 8u32, l51)?;
                        ops::i32_store(vm, 0, l54, 12u32, l52)?;
                        ops::i32_store(vm, 0, l54, 16u32, l53)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l6, l54, host)?;
                    }
                    l39 = ops::i32_add(l39, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 48u32)?;
            l55 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
            l56 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
            l57 = s_i32_0;
            l58 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l58, l57) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l56, ops::i32_mul(l58, 4i32)), 0u32)?;
                    l59 = s_i32_0;
                    'blk_20: {
                        s_i32_3 = ops::i32_load(vm, 0, l59, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l1, l18, 1i32, s_i32_3, host)?;
                        l60 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 17i32, host)?;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        l61 = l12;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
                        l62 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l59, 1u32)?;
                        l63 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l59, 4u32)?;
                        l64 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l59, 8u32)?;
                        l65 = s_i32_1;
                        l66 = l60;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                        l67 = s_i32_1;
                        ops::i32_store(vm, 0, l67, 0u32, l61)?;
                        ops::i32_store8(vm, 0, l67, 4u32, l62)?;
                        ops::i32_store8(vm, 0, l67, 5u32, l63)?;
                        ops::i32_store(vm, 0, l67, 8u32, l64)?;
                        ops::i32_store(vm, 0, l67, 12u32, l65)?;
                        ops::i32_store(vm, 0, l67, 16u32, l66)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, l67, host)?;
                    }
                    l58 = ops::i32_add(l58, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 52u32)?;
            l68 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
            l69 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
            l70 = s_i32_0;
            l71 = 0i32;
            'blk_22: {
                'blk_23: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l71, l70) != 0 {
                        break 'blk_22;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l69, ops::i32_mul(l71, 4i32)), 0u32)?;
                    l72 = s_i32_0;
                    'blk_24: {
                        s_i32_0 = ops::i32_load(vm, 0, l72, 12u32)?;
                        l73 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                        l74 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                        l75 = s_i32_0;
                        l76 = 0i64;
                        'blk_25: {
                            'blk_26: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l73, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l76, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_25;
                                }
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l73, l76, host)?;
                                l77 = s_i32_0;
                                l78 = 0i64;
                                'blk_27: {
                                    'blk_28: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_eqz(ops::i64_lt_u(l78, l76)) != 0 {
                                            break 'blk_27;
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l73, l78, host)?;
                                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                                        s_i32_1 = ops::i32_load(vm, 0, l77, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                                        'blk_29: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l78, 1i64, host)?;
                                        l78 = s_i64_0;
                                        continue 'blk_28;
                                        break 'blk_28;
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
                                'blk_30: {
                                    if s_i32_0 != 0 {
                                        s_i32_3 = ops::i32_load(vm, 0, l77, 8u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l1, l18, 1i32, s_i32_3, host)?;
                                        l79 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 17i32, host)?;
                                        'blk_31: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                        l80 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l75, l79, host)?;
                                        s_i32_1 = ops::i32_load(vm, 0, l77, 0u32)?;
                                        l81 = s_i32_1;
                                        l82 = 1i32;
                                        l83 = l79;
                                        l84 = l80;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l85 = s_i32_1;
                                        ops::i32_store(vm, 0, l85, 0u32, l81)?;
                                        ops::i32_store8(vm, 0, l85, 4u32, l82)?;
                                        ops::i32_store(vm, 0, l85, 8u32, l83)?;
                                        ops::i32_store(vm, 0, l85, 12u32, l84)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l74, l85, host)?;
                                    } else {
                                        s_i32_1 = ops::i32_load(vm, 0, l77, 0u32)?;
                                        l86 = s_i32_1;
                                        l87 = 0i32;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 0i32, host)?;
                                        l88 = s_i32_1;
                                        l89 = 0i32;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l90 = s_i32_1;
                                        ops::i32_store(vm, 0, l90, 0u32, l86)?;
                                        ops::i32_store8(vm, 0, l90, 4u32, l87)?;
                                        ops::i32_store(vm, 0, l90, 8u32, l88)?;
                                        ops::i32_store(vm, 0, l90, 12u32, l89)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l74, l90, host)?;
                                    }
                                }
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l76, 1i64, host)?;
                                l76 = s_i64_0;
                                continue 'blk_26;
                                break 'blk_26;
                            }
                        }
                        l91 = l12;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                        l92 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l72, 4u32)?;
                        l93 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l72, 8u32)?;
                        l94 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l74, host)?;
                        l95 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l75, host)?;
                        l96 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                        l97 = s_i32_1;
                        ops::i32_store(vm, 0, l97, 0u32, l91)?;
                        ops::i32_store8(vm, 0, l97, 4u32, l92)?;
                        ops::i32_store(vm, 0, l97, 8u32, l93)?;
                        ops::i32_store(vm, 0, l97, 12u32, l94)?;
                        ops::i32_store(vm, 0, l97, 16u32, l95)?;
                        ops::i32_store(vm, 0, l97, 20u32, l96)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l8, l97, host)?;
                    }
                    l71 = ops::i32_add(l71, 1i32);
                    continue 'blk_23;
                    break 'blk_23;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l98 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
    l99 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l7, host)?;
    l100 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l8, host)?;
    l101 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l102 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l103 = s_i32_0;
    l104 = l4;
    l105 = l98;
    l106 = l99;
    l107 = l100;
    l108 = l101;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l109 = s_i32_0;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    l110 = l109;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l111 = s_i32_0;
    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
    l112 = l111;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
    l113 = s_i32_0;
    ops::i32_store(vm, 0, l113, 0u32, l102)?;
    ops::i32_store(vm, 0, l113, 4u32, l103)?;
    ops::i32_store(vm, 0, l113, 8u32, l104)?;
    ops::i32_store(vm, 0, l113, 12u32, l105)?;
    ops::i32_store(vm, 0, l113, 16u32, l106)?;
    ops::i32_store(vm, 0, l113, 20u32, l107)?;
    ops::i32_store(vm, 0, l113, 24u32, l108)?;
    ops::i32_store(vm, 0, l113, 28u32, l110)?;
    ops::i32_store(vm, 0, l113, 32u32, l112)?;
    l114 = l113;
    dispatch.call_p_i32_ret_void(vm, c_map, 12usize, l114, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l115 = s_i32_0;
    l116 = l98;
    s_i32_0 = ops::i32_load(vm, 0, l116, 0u32)?;
    l117 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
    l118 = s_i32_0;
    l119 = 0i32;
    'blk_32: {
        'blk_33: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l119, l118) != 0 {
                break 'blk_32;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l117, ops::i32_mul(l119, 4i32)), 0u32)?;
            l120 = s_i32_0;
            'blk_34: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l120, 4u32)?;
                'blk_35: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l120, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_36: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l120, 0u32)?;
                        l121 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l120, 12u32)?;
                        l122 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                        l123 = s_i32_1;
                        ops::i32_store(vm, 0, l123, 0u32, l121)?;
                        ops::i32_store(vm, 0, l123, 4u32, l122)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l115, l123, host)?;
                    } else {
                    }
                }
            }
            l119 = ops::i32_add(l119, 1i32);
            continue 'blk_33;
            break 'blk_33;
        }
    }
    l124 = l99;
    s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
    l125 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
    l126 = s_i32_0;
    l127 = 0i32;
    'blk_37: {
        'blk_38: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l127, l126) != 0 {
                break 'blk_37;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l125, ops::i32_mul(l127, 4i32)), 0u32)?;
            l128 = s_i32_0;
            'blk_39: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l128, 4u32)?;
                'blk_40: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l128, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_41: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l128, 0u32)?;
                        l129 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l128, 12u32)?;
                        l130 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                        l131 = s_i32_1;
                        ops::i32_store(vm, 0, l131, 0u32, l129)?;
                        ops::i32_store(vm, 0, l131, 4u32, l130)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l115, l131, host)?;
                    } else {
                    }
                }
            }
            l127 = ops::i32_add(l127, 1i32);
            continue 'blk_38;
            break 'blk_38;
        }
    }
    l132 = l100;
    s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
    l133 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l132, 4u32)?;
    l134 = s_i32_0;
    l135 = 0i32;
    'blk_42: {
        'blk_43: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l135, l134) != 0 {
                break 'blk_42;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l133, ops::i32_mul(l135, 4i32)), 0u32)?;
            l136 = s_i32_0;
            'blk_44: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l136, 4u32)?;
                'blk_45: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l136, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_46: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l136, 0u32)?;
                        l137 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l136, 12u32)?;
                        l138 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                        l139 = s_i32_1;
                        ops::i32_store(vm, 0, l139, 0u32, l137)?;
                        ops::i32_store(vm, 0, l139, 4u32, l138)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l115, l139, host)?;
                    } else {
                    }
                }
            }
            l135 = ops::i32_add(l135, 1i32);
            continue 'blk_43;
            break 'blk_43;
        }
    }
    l140 = l101;
    s_i32_0 = ops::i32_load(vm, 0, l140, 0u32)?;
    l141 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l140, 4u32)?;
    l142 = s_i32_0;
    l143 = 0i32;
    'blk_47: {
        'blk_48: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l143, l142) != 0 {
                break 'blk_47;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l141, ops::i32_mul(l143, 4i32)), 0u32)?;
            l144 = s_i32_0;
            'blk_49: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l144, 4u32)?;
                'blk_50: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l144, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_51: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l144, 0u32)?;
                        l145 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l144, 12u32)?;
                        l146 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                        l147 = s_i32_1;
                        ops::i32_store(vm, 0, l147, 0u32, l145)?;
                        ops::i32_store(vm, 0, l147, 4u32, l146)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l115, l147, host)?;
                    } else {
                    }
                }
            }
            l143 = ops::i32_add(l143, 1i32);
            continue 'blk_48;
            break 'blk_48;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l115, host)?;
    l148 = s_i32_0;
    l149 = 0i64;
    'blk_52: {
        'blk_53: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l148, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l149, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_52;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l148, l149, host)?;
            l150 = s_i32_0;
            l151 = 0i64;
            'blk_54: {
                'blk_55: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l151, l149)) != 0 {
                        break 'blk_54;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l148, l151, host)?;
                    l152 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l150, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l152, 0u32)?;
                    'blk_56: {
                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l150, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l4, ops::i64_extend_i32_u(s_i32_1), host)?;
                            s_i32_2 = ops::i32_load(vm, 0, l152, 0u32)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l4, ops::i64_extend_i32_u(s_i32_2), host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                            'blk_57: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l150, 4u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l152, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_58: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l151, 1i64, host)?;
                    l151 = s_i64_0;
                    continue 'blk_55;
                    break 'blk_55;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l149, 1i64, host)?;
            l149 = s_i64_0;
            continue 'blk_53;
            break 'blk_53;
        }
    }
    l153 = l114;
    return Ok(l153);
    }

    #[inline(never)]
    pub fn f_c37387f687ba(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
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
    let mut l51: i64 = 0i64;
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
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
    l9 = s_i32_0;
    l10 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l7)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l10, host)?;
            l13 = s_i32_0;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l10, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l14)?;
            ops::i32_store(vm, 0, l18, 4u32, l15)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i32_0 = ops::i32_load(vm, 0, l11, 56u32)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            l22 = s_i32_0;
            l23 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l23, l22) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
                    l24 = s_i32_0;
                    'blk_5: {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l11, 24u32)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l25 = 0i64;
                                'blk_8: {
                                    'blk_9: loop {
                                        vm.deduct_1(host)?;
                                        s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                                        if ops::i32_eqz(ops::i64_lt_u(l25, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                            break 'blk_8;
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l3, l25, host)?;
                                        l26 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                                        'blk_10: {
                                            if ops::i32_ne(s_i32_0, l13) != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                                                'blk_11: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                                                        'blk_12: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l8, ops::i64_extend_i32_u(s_i32_1), host)?;
                                                                s_i32_1 = ops::i32_load(vm, 0, l11, 32u32)?;
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                                                'blk_13: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
                                                                        s_i32_1 = ops::i32_load(vm, 0, l24, 12u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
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
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_14: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l25, 1i64, host)?;
                                        l25 = s_i64_0;
                                        continue 'blk_9;
                                        break 'blk_9;
                                    }
                                }
                            } else {
                            }
                        }
                        s_i32_3 = ops::i32_load(vm, 0, l24, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l1, l19, l12, s_i32_3, host)?;
                        l27 = s_i32_0;
                        'blk_15: {
                            if l12 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 17i32, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_16: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        'blk_17: {
                            if l12 != 0 {
                                s_i32_0 = l27;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l9, l27, host)?;
                            }
                        }
                        l28 = s_i32_0;
                        l29 = l13;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
                        l30 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                        l31 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l24, 12u32)?;
                        l32 = s_i32_1;
                        l33 = l28;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                        l34 = s_i32_1;
                        ops::i32_store(vm, 0, l34, 0u32, l29)?;
                        ops::i32_store8(vm, 0, l34, 4u32, l30)?;
                        ops::i32_store(vm, 0, l34, 8u32, l31)?;
                        ops::i32_store(vm, 0, l34, 12u32, l32)?;
                        ops::i32_store(vm, 0, l34, 16u32, l33)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l34, host)?;
                    }
                    l23 = ops::i32_add(l23, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l35 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l11, 60u32)?;
            l36 = s_i32_0;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l36, l35, host)?;
                    l37 = s_i32_0;
                    s_i32_3 = ops::i32_load(vm, 0, l37, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l1, l19, l12, s_i32_3, host)?;
                    l38 = s_i32_0;
                    'blk_20: {
                        if l12 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 17i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_21: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    'blk_22: {
                        if l12 != 0 {
                            s_i32_0 = l38;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l9, l38, host)?;
                        }
                    }
                    l39 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 16u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 11usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                    l40 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 16u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                    l42 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                    l43 = s_i32_0;
                    l44 = 0i32;
                    'blk_23: {
                        'blk_24: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l44, l43) != 0 {
                                break 'blk_23;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l42, ops::i32_mul(l44, 4i32)), 0u32)?;
                            l45 = s_i32_0;
                            'blk_25: {
                                s_i32_3 = ops::i32_load(vm, 0, l45, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l1, l19, l12, s_i32_3, host)?;
                                l46 = s_i32_0;
                                'blk_26: {
                                    if l12 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l46, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 17i32, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_27: {
                                    if s_i32_0 != 0 {
                                        return Err(WasmTrap::Unreachable);
                                    } else {
                                    }
                                }
                                'blk_28: {
                                    if l12 != 0 {
                                        s_i32_0 = l46;
                                    } else {
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l9, l46, host)?;
                                    }
                                }
                                l47 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l40, l47, host)?;
                            }
                            l44 = ops::i32_add(l44, 1i32);
                            continue 'blk_24;
                            break 'blk_24;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l40, host)?;
                    l48 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 12u32)?;
                    l49 = s_i32_0;
                    l50 = l49;
                    l51 = 0i64;
                    'blk_29: {
                        'blk_30: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l51, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_29;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l51, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l49, host)?;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                                    l53 = s_i32_0;
                                    l54 = ops::i32_eq(l53, l13);
                                    'blk_32: {
                                        if ops::i32_eqz(l54) != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 24u32)?;
                                            'blk_33: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_extend_i32_u(l53), host)?;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                                                    'blk_34: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l8, ops::i64_extend_i32_u(l53), host)?;
                                                            s_i32_1 = ops::i32_load(vm, 0, l11, 32u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                                            'blk_35: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                                                                    'blk_36: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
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
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l55 = s_i32_0;
                                    'blk_37: {
                                        if l55 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l52, 24u32)?;
                                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
                                            'blk_38: {
                                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l52, 24u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l48, host)?;
                                            'blk_39: {
                                                if s_i32_0 != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    'blk_40: {
                                        if l12 != 0 {
                                            'blk_41: {
                                                if l54 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = l55;
                                                }
                                            }
                                            'blk_42: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l52, 24u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l1, s_i32_1, l48, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_43: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 25i32, host)?;
                                            l56 = s_i32_0;
                                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                            ops::i32_store(vm, 0, l56, 4u32, 9i32)?;
                                            ops::i32_store(vm, 0, l56, 8u32, 9i32)?;
                                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                            ops::i64_store(vm, 0, l56, 16u32, 7815556659080814431i64)?;
                                            ops::i32_store8(vm, 0, l56, 24u32, 95i32)?;
                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, ops::i64_extend_i32_u(l13), host)?;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
                                            l57 = s_i32_2;
                                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                                            ops::i32_store(vm, 0, l57, 4u32, 1i32)?;
                                            ops::i32_store(vm, 0, l57, 8u32, 1i32)?;
                                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                                            ops::i32_store8(vm, 0, l57, 16u32, 95i32)?;
                                            s_i32_3 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, l35, host)?;
                                            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
                                            l58 = s_i32_4;
                                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                                            ops::i32_store(vm, 0, l58, 4u32, 1i32)?;
                                            ops::i32_store(vm, 0, l58, 8u32, 1i32)?;
                                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                                            ops::i32_store8(vm, 0, l58, 16u32, 95i32)?;
                                            s_i32_4 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l58, l49, host)?;
                                            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_3, s_i32_4, host)?;
                                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l57, s_i32_3, host)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_1, s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l56, s_i32_1, host)?;
                                            l50 = s_i32_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l51, 1i64, host)?;
                            l51 = s_i64_0;
                            continue 'blk_30;
                            break 'blk_30;
                        }
                    }
                    l59 = l13;
                    s_i32_1 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                    l60 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l37, 4u32)?;
                    l61 = s_i32_1;
                    l62 = l49;
                    l63 = l50;
                    l64 = l39;
                    l65 = l48;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l66 = s_i32_1;
                    ops::i32_store(vm, 0, l66, 0u32, l59)?;
                    ops::i32_store8(vm, 0, l66, 4u32, l60)?;
                    ops::i32_store(vm, 0, l66, 8u32, l61)?;
                    ops::i32_store(vm, 0, l66, 12u32, l62)?;
                    ops::i32_store(vm, 0, l66, 16u32, l63)?;
                    ops::i32_store(vm, 0, l66, 20u32, l64)?;
                    ops::i32_store(vm, 0, l66, 24u32, l65)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, l66, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 24u32)?;
                    l67 = s_i32_0;
                    'blk_44: {
                        if l12 != 0 {
                            s_i32_0 = 0i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
                            'blk_45: {
                                if ops::i32_ne(s_i32_0, 0i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l49, host)?;
                                }
                            }
                        }
                    }
                    l68 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l5, l68, host)?;
                    s_i32_0 = l6;
                    'blk_46: {
                        if l12 != 0 {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l69 = s_i32_1;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            s_i32_1 = l69;
                        } else {
                            s_i32_1 = ops::i32_load(vm, 0, l67, 28u32)?;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l35, 1i64, host)?;
                    l35 = s_i64_0;
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l10, 1i64, host)?;
            l10 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_12b249b9a4bc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_2: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    l7 = 0i32;
                    return Ok(l7);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l8 = s_i32_0;
            l9 = 0i64;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l9, l6)) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    'blk_6: {
                        if ops::i32_eq(s_i32_0, l2) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l8, host)?;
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
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l9, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l12 = 1i32;
                                    return Ok(l12);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l9, 1i64, host)?;
                    l9 = s_i64_0;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            l13 = 0i32;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_11: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = l14;
        } else {
            s_i32_0 = l4;
        }
    }
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l15, l5, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l16 = 0i32;
            return Ok(l16);
        } else {
        }
    }
    l17 = 0i64;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l17, l6)) != 0 {
                break 'blk_13;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            'blk_15: {
                if ops::i32_eq(s_i32_0, l2) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l14, host)?;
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
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l17, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l19 = 1i32;
                            return Ok(l19);
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l17, 1i64, host)?;
            l17 = s_i64_0;
            continue 'blk_14;
            break 'blk_14;
        }
    }
    l20 = 0i32;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_a419e6c70a8b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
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
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l8 = s_i32_0;
            l9 = 0i64;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l9, l7)) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l9, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    l11 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, ops::i64_extend_i32_u(s_i32_1), host)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l8, host)?;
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
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l3, l9, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    l12 = 1i32;
                                    return Ok(l12);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l9, 1i64, host)?;
                    l9 = s_i64_0;
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            l13 = 0i32;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l14 = s_i32_0;
    l15 = 0i64;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l15, l7)) != 0 {
                break 'blk_8;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            'blk_10: {
                if ops::i32_eq(s_i32_0, l4) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l14, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l3, l15, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l17 = 1i32;
                            return Ok(l17);
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l15, 1i64, host)?;
            l15 = s_i64_0;
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 36u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_13;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_15: {
                s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                l23 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                l24 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
                l25 = s_i32_0;
                l26 = 0i64;
                'blk_16: {
                    'blk_17: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(ops::i64_lt_u(l26, ops::i64_extend_i32_u(l4))) != 0 {
                            break 'blk_16;
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l26, host)?;
                        l27 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l27, 24u32)?;
                        'blk_18: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l27, 32u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l23, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_19: {
                            if s_i32_0 != 0 {
                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l26, host)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l2, l3, s_i32_2, l24, l25, l14, host)?;
                                'blk_20: {
                                    if s_i32_0 != 0 {
                                        l28 = 1i32;
                                        return Ok(l28);
                                    } else {
                                    }
                                }
                            } else {
                            }
                        }
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l26, 1i64, host)?;
                        l26 = s_i64_0;
                        continue 'blk_17;
                        break 'blk_17;
                    }
                }
            }
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_14;
            break 'blk_14;
        }
    }
    l29 = 0i32;
    return Ok(l29);
    }

    #[inline(never)]
    pub fn f_37bffad2129b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    l6 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l6) != 0 {
                break 'blk_1;
            }
            l6 = 0i32;
            l7 = 0i64;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l7, l5)) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l7, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, ops::i64_extend_i32_u(l9), host)?;
                    'blk_5: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l7, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_extend_i32_u(l9), host)?;
                            l10 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l7, host)?;
                            l11 = s_i32_0;
                            l12 = 0i32;
                            l13 = l11;
                            s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                            l15 = s_i32_0;
                            l16 = 0i32;
                            'blk_7: {
                                'blk_8: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l16, l15) != 0 {
                                        break 'blk_7;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l14, ops::i32_mul(l16, 4i32)), 0u32)?;
                                    l17 = s_i32_0;
                                    'blk_9: {
                                        s_i32_6 = ops::i32_load(vm, 0, l17, 20u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, l1, l2, l3, l9, l10, s_i32_6, host)?;
                                        'blk_10: {
                                            if s_i32_0 != 0 {
                                                l12 = 1i32;
                                            } else {
                                            }
                                        }
                                    }
                                    l16 = ops::i32_add(l16, 1i32);
                                    continue 'blk_8;
                                    break 'blk_8;
                                }
                            }
                            'blk_11: {
                                if l12 != 0 {
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l3, l7, 1i32, host)?;
                                    l6 = 1i32;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l7, 1i64, host)?;
                    l7 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, l5, host)?;
    l18 = s_i32_0;
    l19 = 0i64;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, l5)) != 0 {
                break 'blk_12;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l19, host)?;
            l20 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, ops::i64_extend_i32_u(s_i32_1), host)?;
            'blk_14: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l19, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    s_i32_0 = l21;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l20, 16u32)?;
                }
            }
            l22 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
            l23 = s_i32_1;
            s_i32_1 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
            l24 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l20, 8u32)?;
            l25 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l20, 12u32)?;
            l26 = s_i32_1;
            l27 = l22;
            s_i32_1 = ops::i32_load(vm, 0, l20, 20u32)?;
            l28 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l20, 24u32)?;
            l29 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 28i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, l23)?;
            ops::i32_store8(vm, 0, l30, 4u32, l24)?;
            ops::i32_store(vm, 0, l30, 8u32, l25)?;
            ops::i32_store(vm, 0, l30, 12u32, l26)?;
            ops::i32_store(vm, 0, l30, 16u32, l27)?;
            ops::i32_store(vm, 0, l30, 20u32, l28)?;
            ops::i32_store(vm, 0, l30, 24u32, l29)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l18, l30, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l19, 1i64, host)?;
            l19 = s_i64_0;
            continue 'blk_13;
            break 'blk_13;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l18, host)?;
    l31 = s_i32_0;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_c2cc5971b26b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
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
    let mut l22: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            'blk_2: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l6 = s_i32_0;
            l7 = 0i64;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l7, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                    l9 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, l3) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l6, host)?;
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
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l10 = l5;
                            l11 = 4i32;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l7, host)?;
                            l12 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l13 = s_i32_1;
                            ops::i32_store(vm, 0, l13, 0u32, l10)?;
                            ops::i32_store8(vm, 0, l13, 4u32, l11)?;
                            ops::i32_store(vm, 0, l13, 8u32, l12)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l13, host)?;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l7, 1i64, host)?;
                    l7 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l7 = 0i64;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l7, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
                    l15 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                    'blk_11: {
                        if ops::i32_eq(s_i32_0, l3) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                                    'blk_13: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l6, host)?;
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
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l16 = l5;
                            l17 = 5i32;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l7, host)?;
                            l18 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l19 = s_i32_1;
                            ops::i32_store(vm, 0, l19, 0u32, l16)?;
                            ops::i32_store8(vm, 0, l19, 4u32, l17)?;
                            ops::i32_store(vm, 0, l19, 8u32, l18)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l19, host)?;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l7, 1i64, host)?;
                    l7 = s_i64_0;
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_15: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = l20;
        } else {
            s_i32_0 = l5;
        }
    }
    l21 = s_i32_0;
    l22 = 0i64;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l22, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_16;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l22, host)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            'blk_18: {
                if ops::i32_eq(s_i32_0, l3) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l20, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_20: {
                if s_i32_0 != 0 {
                    l24 = l21;
                    l25 = 4i32;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l22, host)?;
                    l26 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l27 = s_i32_1;
                    ops::i32_store(vm, 0, l27, 0u32, l24)?;
                    ops::i32_store8(vm, 0, l27, 4u32, l25)?;
                    ops::i32_store(vm, 0, l27, 8u32, l26)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l27, host)?;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l22, 1i64, host)?;
            l22 = s_i64_0;
            continue 'blk_17;
            break 'blk_17;
        }
    }
    l22 = 0i64;
    'blk_21: {
        'blk_22: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l22, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_21;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l22, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            'blk_23: {
                if ops::i32_eq(s_i32_0, l3) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l28, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l20, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_25: {
                if s_i32_0 != 0 {
                    l29 = l21;
                    l30 = 5i32;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l22, host)?;
                    l31 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l32 = s_i32_1;
                    ops::i32_store(vm, 0, l32, 0u32, l29)?;
                    ops::i32_store8(vm, 0, l32, 4u32, l30)?;
                    ops::i32_store(vm, 0, l32, 8u32, l31)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l32, host)?;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l22, 1i64, host)?;
            l22 = s_i64_0;
            continue 'blk_22;
            break 'blk_22;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_dc65d780e631(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l4, host)?;
    l5 = s_i32_0;
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l4)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l6, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
            l9 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l9, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l7, 36u32)?;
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
                        s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                        l15 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
                        l16 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l14, 12u32)?;
                        l17 = s_i32_0;
                        l18 = 0i64;
                        'blk_6: {
                            'blk_7: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_eqz(ops::i64_lt_u(l18, l6)) != 0 {
                                    break 'blk_6;
                                }
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l18, host)?;
                                l19 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l19, 24u32)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l19, 32u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l15, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_9: {
                                    if s_i32_0 != 0 {
                                        s_i32_3 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l18, host)?;
                                        dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l9, l2, l3, s_i32_3, l16, l17, host)?;
                                    } else {
                                    }
                                }
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l18, 1i64, host)?;
                                l18 = s_i64_0;
                                continue 'blk_7;
                                break 'blk_7;
                            }
                        }
                    }
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l20 = l8;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l9, host)?;
            l21 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l24 = s_i32_1;
            ops::i32_store(vm, 0, l24, 0u32, l20)?;
            ops::i32_store(vm, 0, l24, 4u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, l24, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l25 = s_i32_0;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_3c5be423beb1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    l5 = s_i32_0;
    l6 = l3;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 15i32, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l10, 40u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, 0i64, host)?;
                        l11 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l11, 16u32)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                        l12 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l11, 16u32)?;
                        l13 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                        l15 = s_i32_0;
                        l16 = 0i32;
                        'blk_5: {
                            'blk_6: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l16, l15) != 0 {
                                    break 'blk_5;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l14, ops::i32_mul(l16, 4i32)), 0u32)?;
                                l17 = s_i32_0;
                                'blk_7: {
                                    s_i32_4 = ops::i32_load(vm, 0, l17, 0u32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l1, 1i32, s_i32_4, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, s_i32_1, host)?;
                                }
                                l16 = ops::i32_add(l16, 1i32);
                                continue 'blk_6;
                                break 'blk_6;
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l11, 12u32)?;
                        l18 = s_i32_1;
                        s_i32_4 = ops::i32_load(vm, 0, l11, 8u32)?;
                        s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l1, 1i32, s_i32_4, host)?;
                        l19 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
                        l20 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
                        l21 = s_i32_1;
                        ops::i32_store(vm, 0, l21, 0u32, l18)?;
                        ops::i32_store(vm, 0, l21, 4u32, l19)?;
                        ops::i32_store(vm, 0, l21, 8u32, l20)?;
                        l22 = l21;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 20i32, host)?;
                        l23 = s_i32_1;
                        ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                        ops::i32_store(vm, 0, l23, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l23, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l23, 16u32, l22)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, l23, host)?;
                        l5 = s_i32_0;
                    } else {
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 0i32, host)?;
    l24 = s_i32_0;
    l25 = 0i32;
    l26 = l3;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    l28 = s_i32_0;
    l29 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l29, l28) != 0 {
                break 'blk_8;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
            l30 = s_i32_0;
            'blk_10: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                l31 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l31, 12i32, host)?;
                'blk_11: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l31, 13i32, host)?;
                    }
                }
                'blk_12: {
                    if s_i32_0 != 0 {
                        s_i32_3 = ops::i32_load(vm, 0, l30, 24u32)?;
                        s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_3, 0i64, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l1, 1i32, s_i32_3, host)?;
                        l32 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l30, 28u32)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        'blk_13: {
                            if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                s_i32_2 = ops::i32_load(vm, 0, l2, 0u32)?;
                                l33 = s_i32_2;
                                l34 = l4;
                                l35 = l5;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
                                l36 = s_i32_2;
                                ops::i32_store(vm, 0, l36, 0u32, l33)?;
                                ops::i32_store(vm, 0, l36, 4u32, l34)?;
                                ops::i32_store(vm, 0, l36, 8u32, l35)?;
                                s_i32_3 = ops::i32_load(vm, 0, l30, 28u32)?;
                                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_3, 0i64, host)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, l1, l36, s_i32_3, host)?;
                                l37 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                                'blk_14: {
                                    if s_i32_0 != 0 {
                                        l25 = 1i32;
                                    } else {
                                    }
                                }
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                        l38 = s_i32_1;
                        l39 = l32;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                        l40 = s_i32_1;
                        ops::i32_store(vm, 0, l40, 0u32, l38)?;
                        ops::i32_store(vm, 0, l40, 4u32, l39)?;
                        l41 = l40;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 20i32, host)?;
                        l42 = s_i32_1;
                        ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                        ops::i32_store(vm, 0, l42, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l42, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l42, 16u32, l41)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, l42, host)?;
                        l4 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 0i32, host)?;
                        l24 = s_i32_0;
                    } else {
                        s_i32_2 = ops::i32_load(vm, 0, l2, 0u32)?;
                        l43 = s_i32_2;
                        l44 = l4;
                        l45 = l5;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
                        l46 = s_i32_2;
                        ops::i32_store(vm, 0, l46, 0u32, l43)?;
                        ops::i32_store(vm, 0, l46, 4u32, l44)?;
                        ops::i32_store(vm, 0, l46, 8u32, l45)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, l1, l46, l30, host)?;
                        l47 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                        'blk_15: {
                            if s_i32_0 != 0 {
                                l25 = 1i32;
                            } else {
                            }
                        }
                        l24 = l47;
                    }
                }
            }
            l29 = ops::i32_add(l29, 1i32);
            continue 'blk_9;
            break 'blk_9;
        }
    }
    'blk_16: {
        if l25 != 0 {
            let __t0 = 1i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 9usize, __t0);
        } else {
            l48 = l24;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l48));
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_3c5be423beb1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_3c5be423beb1_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_26242b9c60f6_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            let __t0 = 1i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l3, 2524i32) != 0 {
            l6 = l5;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    'blk_3: {
        if ops::i32_ge_u(l3, 2529i32) != 0 {
            s_i32_0 = ops::i32_le_u(l3, 2531i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            let __t1 = 5i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l3, 2532i32) != 0 {
            let __t2 = 2i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t2);
        } else {
        }
    }
    'blk_6: {
        if ops::i32_eq(l3, 2543i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l3, 2572i32);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            let __t3 = 7i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t3);
        } else {
        }
    }
    'blk_8: {
        if ops::i32_eq(l3, 2559i32) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    let __t4 = 20i32;
                    let __t5 = l5;
                    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t4, __t5);
                } else {
                    s_i32_0 = l5;
                }
            }
            l7 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
        } else {
        }
    }
    'blk_10: {
        if ops::i32_ge_u(l3, 2566i32) != 0 {
            s_i32_0 = ops::i32_le_u(l3, 2569i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            let __t6 = 2i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t6);
        } else {
        }
    }
    'blk_12: {
        if ops::i32_eq(l3, 2585i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l5, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_1, 0i64, host)?;
            let __t7 = 16i32;
            let __t8 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t7, __t8);
        } else {
        }
    }
    'blk_13: {
        if ops::i32_eq(l3, 2610i32) != 0 {
            let __t9 = 12i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t9);
        } else {
        }
    }
    'blk_14: {
        if ops::i32_eq(l3, 2611i32) != 0 {
            let __t10 = 9i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t10);
        } else {
        }
    }
    'blk_15: {
        if ops::i32_eq(l3, 2612i32) != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 13i32, host)?;
            let __t11 = 20i32;
            let __t12 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t11, __t12);
        } else {
        }
    }
    'blk_16: {
        if ops::i32_eq(l3, 2613i32) != 0 {
            let __t13 = 14i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t13);
        } else {
        }
    }
    'blk_17: {
        if ops::i32_eq(l3, 2616i32) != 0 {
            let __t14 = 20i32;
            let __t15 = l5;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t14, __t15);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_26242b9c60f6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_26242b9c60f6_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_aede3514fce0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, l4, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, l5, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            let __t0 = 1i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l7;
        } else {
            s_i32_0 = l6;
        }
    }
    l8 = s_i32_0;
    'blk_4: {
        if ops::i32_ge_u(l3, 2518i32) != 0 {
            s_i32_0 = ops::i32_le_u(l3, 2523i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l9 = l8;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    'blk_6: {
        if ops::i32_ge_u(l3, 2527i32) != 0 {
            s_i32_0 = ops::i32_le_u(l3, 2528i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l10 = l6;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    'blk_8: {
        if ops::i32_ge_u(l3, 2533i32) != 0 {
            s_i32_0 = ops::i32_le_u(l3, 2540i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            let __t1 = 2i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
        } else {
        }
    }
    'blk_10: {
        if ops::i32_eq(l3, 2546i32) != 0 {
            l11 = l8;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
        } else {
        }
    }
    'blk_11: {
        if ops::i32_ge_u(l3, 2553i32) != 0 {
            s_i32_0 = ops::i32_le_u(l3, 2555i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    let __t2 = 20i32;
                    let __t3 = l8;
                    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t2, __t3);
                } else {
                    s_i32_0 = l8;
                }
            }
            l12 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
        } else {
        }
    }
    'blk_14: {
        if ops::i32_ge_u(l3, 2556i32) != 0 {
            s_i32_0 = ops::i32_le_u(l3, 2558i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            let __t4 = 20i32;
            let __t5 = l8;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t4, __t5);
        } else {
        }
    }
    'blk_16: {
        if ops::i32_ge_u(l3, 2560i32) != 0 {
            s_i32_0 = ops::i32_le_u(l3, 2561i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            let __t6 = 20i32;
            let __t7 = l6;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t6, __t7);
        } else {
        }
    }
    'blk_18: {
        if ops::i32_eq(l3, 2563i32) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    let __t8 = 1i32;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t8);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 13i32, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    let __t9 = 19i32;
                    let __t10 = s_i32_1;
                    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t9, __t10);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l6, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_1, 0i64, host)?;
            let __t11 = 19i32;
            let __t12 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t11, __t12);
        } else {
        }
    }
    'blk_21: {
        if ops::i32_eq(l3, 2570i32) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = l7;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, 0i64, host)?;
                }
            }
            l13 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
        } else {
        }
    }
    'blk_23: {
        if ops::i32_eq(l3, 2571i32) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    let __t13 = 1i32;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t13);
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l6, 8u32)?;
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_1, 0i64, host)?;
                    let __t14 = 20i32;
                    let __t15 = s_i32_1;
                    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t14, __t15);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_25: {
        if ops::i32_eq(l3, 2581i32) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
                }
            }
            'blk_27: {
                if s_i32_0 != 0 {
                    let __t16 = 1i32;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t16);
                } else {
                    let __t17 = 17i32;
                    let __t18 = l6;
                    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t17, __t18);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_28: {
        if ops::i32_eq(l3, 2582i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l3, 2583i32);
        }
    }
    'blk_29: {
        if s_i32_0 != 0 {
            let __t19 = 0i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t19);
        } else {
        }
    }
    'blk_30: {
        if ops::i32_eq(l3, 2609i32) != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 11i32, host)?;
            let __t20 = 20i32;
            let __t21 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t20, __t21);
        } else {
        }
    }
    'blk_31: {
        if ops::i32_eq(l3, 2614i32) != 0 {
            let __t22 = 16i32;
            let __t23 = l8;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t22, __t23);
        } else {
        }
    }
    'blk_32: {
        if ops::i32_eq(l3, 2615i32) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, 0i64, host)?;
                } else {
                    s_i32_0 = l6;
                }
            }
            l14 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_aede3514fce0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_aede3514fce0_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_27a45f684f1f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l4, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, s_i32_3, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            let __t0 = 1i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_eq(l3, 0i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            let __t1 = 1i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 1i32, host)?;
    l7 = s_i32_0;
    l8 = l5;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l10 = s_i32_0;
    l11 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l11, l10) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l9, ops::i32_mul(l11, 4i32)), 0u32)?;
            l12 = s_i32_0;
            'blk_6: {
                s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
                l13 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l12, 12u32)?;
                        l14 = s_i32_1;
                        s_i32_4 = ops::i32_load(vm, 0, l12, 8u32)?;
                        s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, l1, 1i32, s_i32_4, host)?;
                        l15 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                        l16 = s_i32_1;
                        ops::i32_store(vm, 0, l16, 0u32, l14)?;
                        ops::i32_store(vm, 0, l16, 4u32, l15)?;
                        l17 = l16;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 20i32, host)?;
                        l18 = s_i32_1;
                        ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                        ops::i32_store(vm, 0, l18, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l18, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l18, 16u32, l17)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l18, host)?;
                        l13 = s_i32_0;
                    } else {
                    }
                }
                s_i32_2 = ops::i32_load(vm, 0, l2, 0u32)?;
                l19 = s_i32_2;
                l20 = l13;
                s_i32_2 = ops::i32_load(vm, 0, l2, 8u32)?;
                l21 = s_i32_2;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                l22 = s_i32_2;
                ops::i32_store(vm, 0, l22, 0u32, l19)?;
                ops::i32_store(vm, 0, l22, 4u32, l20)?;
                ops::i32_store(vm, 0, l22, 8u32, l21)?;
                s_i32_3 = ops::i32_load(vm, 0, l12, 16u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, l22, s_i32_3, host)?;
                l23 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, l23, host)?;
                l7 = s_i32_0;
            }
            l11 = ops::i32_add(l11, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    'blk_8: {
        if ops::i32_eq(l3, 1i32) != 0 {
            s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l4, 1i64, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, s_i32_4, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, s_i32_1, host)?;
            l7 = s_i32_0;
        } else {
        }
    }
    l24 = l7;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
    }

    #[inline(never)]
    pub fn f_27a45f684f1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_27a45f684f1f_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bc5774ced5e5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l2, 2553i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l2, 2554i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
            l7 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l4, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l7, host)?;
            s_i32_0 = l0;
            'blk_3: {
                if ops::i32_eq(l2, 2553i32) != 0 {
                    s_i32_1 = 2518i32;
                } else {
                    s_i32_1 = 2519i32;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2537i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2521i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2523i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
            s_i32_0 = l0;
            'blk_4: {
                if ops::i32_eq(l2, 2553i32) != 0 {
                    s_i32_1 = l7;
                } else {
                    s_i32_1 = l6;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2523i32, host)?;
            s_i32_0 = l0;
            'blk_5: {
                if ops::i32_eq(l2, 2553i32) != 0 {
                    s_i32_1 = l6;
                } else {
                    s_i32_1 = l5;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l7, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, l4, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l3, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l3, l7, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l8 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 210i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l8, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2514i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2541i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 210i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2541i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 210i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2448i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2533i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2540i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l8, host)?;
    s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, 2147483648i64, 0i64, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, 210i32, 1i32, s_i32_3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2538i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l8, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, 210i32, 2147483647i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2215i32, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, 1i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2541i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l8, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 208i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, 203i32, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2216i32, host)?;
    let __t0 = l0;
    let __t1 = l3;
    let __t2 = 0i32;
    return dispatch.tail_step_p_i32_i32_i32_ret_void(c_map, 7usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_bc5774ced5e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_bc5774ced5e5_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5ff89b87c6b8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l2, 2553i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
            l7 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l4, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l7, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2518i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2540i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l7, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l3, l7, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l3, 0i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l2, 2554i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2540i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 8usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2519i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2216i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l3, 0i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l3, 7i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2535i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 8usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2216i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2538i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2515i32, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, -1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 8usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2520i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2216i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l3, 0i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l3, 3i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = 255i64;
        } else {
            s_i64_0 = 4294967295i64;
        }
    }
    l9 = s_i64_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 209i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l8, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2514i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2541i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l5, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 209i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2541i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 209i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2448i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2538i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l8, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, l9, host)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2215i32, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 8usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, 1i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2541i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l8, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2216i32, host)?;
    let __t0 = l0;
    let __t1 = l3;
    let __t2 = 0i32;
    return dispatch.tail_step_p_i32_i32_i32_ret_void(c_map, 7usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_5ff89b87c6b8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_5ff89b87c6b8_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c9fe23e42eec_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 2553i32, host)?;
    l14 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, 10i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, 8589982122i64, l14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l6, l4, l5, 3i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, 11i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, 8589982170i64, l14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l6, l4, l5, 4i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, 8i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, 8589980721i64, l14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l6, l4, l5, 1i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, 9i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, 8589980773i64, l14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l6, l4, l5, 2i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l10, 2555i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, 6i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2211i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 1i32, 8589980700i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2211i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 1i32, 8589980723i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 1i32, 8589980693i64, l1, l2, l3, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 1i32, 8589980693i64, l1, l2, l3, l7, l8, l9, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2212i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 8usize, l0, 1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2212i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l11, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l9, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l9, host)?;
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 15usize, l0, l9, l10, l11, l15, l16, l17, host)?;
        } else {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 16usize, l0, l9, l10, l11, l15, l16, l17, host)?;
        }
    }
    let __t0 = l0;
    let __t1 = 2214i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 5usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_c9fe23e42eec(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_c9fe23e42eec_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8fa8af57a94b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 11i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 4i32, 8589982173i64, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 10i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            'blk_3: {
                if ops::i32_eq(l10, 2556i32) != 0 {
                    s_i64_0 = 8589982127i64;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l10, 2557i32) != 0 {
                            s_i64_0 = 8589982129i64;
                        } else {
                            s_i64_0 = 8589982128i64;
                        }
                    }
                }
            }
            l14 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 3i32, l14, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 8i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            'blk_6: {
                if ops::i32_eq(l10, 2556i32) != 0 {
                    s_i64_0 = 8589980724i64;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l10, 2557i32) != 0 {
                            s_i64_0 = 8589980726i64;
                        } else {
                            s_i64_0 = 8589980725i64;
                        }
                    }
                }
            }
            l15 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 1i32, l15, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 9i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            'blk_9: {
                if ops::i32_eq(l10, 2556i32) != 0 {
                    s_i64_0 = 8589980792i64;
                } else {
                    s_i64_0 = 8589980793i64;
                }
            }
            l16 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 2i32, l16, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l11, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l19 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l18, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2535i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, l17, 0i64, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l11, 1i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l11, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            'blk_11: {
                if ops::i32_eq(l10, 2556i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2533i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2535i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l18, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2535i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l0, l11, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l11, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 15usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2515i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l18, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2535i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l0, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 15usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, l17, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                    'blk_12: {
                        if ops::i32_eq(l10, 2558i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 15usize, l0, 3i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2516i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l18, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
                            l20 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l17, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l20, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2516i32, host)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l18, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 15usize, l0, 3i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2540i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l20, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, l17, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l20, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2539i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, l17, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2518i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l20, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2519i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l20, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2214i32, host)?;
                        }
                    }
                }
            }
        } else {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 15usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
            s_i32_0 = l0;
            'blk_13: {
                if ops::i32_eq(l10, 2556i32) != 0 {
                    s_i32_1 = 2515i32;
                } else {
                    s_i32_1 = 2516i32;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l18, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
        }
    }
    let __t0 = l0;
    let __t1 = 2214i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 5usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_8fa8af57a94b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_8fa8af57a94b_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0eb50d540580_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i32 = p14;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l10, 2563i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l12, 13i32, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 6i32, 8589982143i64, l1, l2, l3, l7, l8, l9, l13, l14, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, 0i64, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l16 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l12, 17i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 209i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2537i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2543i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2544i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, l15, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
                    l17 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 209i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2537i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2543i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l17, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2544i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l17, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, l15, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2214i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l10, 2570i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, 0i64, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l20 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l19, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, l18, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l20, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l20, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2214i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, 0i64, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l23 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, l11, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l22, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 203i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l23, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2547i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l22, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 0i64, host)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 1i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2547i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l22, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 1i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, 203i32, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, l21, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l23, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
    let __t0 = l0;
    let __t1 = 2214i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 5usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_0eb50d540580(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_0eb50d540580_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ad6cd3866859_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 14i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 5i32, 8589982139i64, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 13i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 6i32, 8589982145i64, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l20 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l14, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, 209i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2543i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l14, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, 209i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2543i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2577i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2580i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, 4i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2448i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2535i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2198i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, 209i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2449i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2537i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2582i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2545i32, host)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2512i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, 1i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2201i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2512i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, 1i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2214i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2214i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2198i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, 209i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l20, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2198i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, 209i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2449i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2533i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2538i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2538i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2513i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2448i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2535i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2545i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2512i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l14, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2582i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2545i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2201i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2512i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2201i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2214i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2201i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2512i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 209i32, 1i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2582i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2545i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2214i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2585i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l18, host)?;
    let __t0 = l0;
    let __t1 = 2214i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_ad6cd3866859(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_ad6cd3866859_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cb59052faaf3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i32 = p14;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l12, 14i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 5i32, 8589982140i64, l1, l2, l3, l7, l8, l9, l13, l14, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l12, 13i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 6i32, 8589982146i64, l1, l2, l3, l7, l8, l9, l13, l14, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, 0i64, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l19 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l11, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2577i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2580i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l15, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 9usize, l0, 209i32, 16i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2198i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 209i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 9usize, l0, 209i32, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2449i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2537i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2543i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2539i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 9usize, l0, 209i32, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2583i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2455i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2583i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2544i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2201i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2512i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 9usize, l0, 209i32, 1i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2214i32, host)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2585i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l18, host)?;
    let __t0 = l0;
    let __t1 = 2214i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 5usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_cb59052faaf3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_cb59052faaf3_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0eeb15bbcd44_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l12 = s_i32_0;
    l13 = l11;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    l15 = s_i32_0;
    l16 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l16, l15) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l14, ops::i32_mul(l16, 4i32)), 0u32)?;
            l17 = s_i32_0;
            'blk_3: {
                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l1, l2, l3, l17, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l12, s_i32_1, host)?;
            }
            l16 = ops::i32_add(l16, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l1, l2, l3, l10, s_i32_4, host)?;
    l18 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2211i32, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l10, 8u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, s_i32_1, host)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, ops::i64_extend_i32_u(l19), host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 12u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 16u32)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                    'blk_6: {
                        if ops::i32_ne(l21, s_i32_1) != 0 {
                            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_2, ops::i64_extend_i32_u(l21), host)?;
                            s_i32_3 = ops::i32_load(vm, 0, l10, 4u32)?;
                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l7, l5, s_i32_2, s_i32_3, host)?;
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                    'blk_7: {
                        if ops::i32_eq(l21, s_i32_1) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l24, host)?;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_2, ops::i64_extend_i32_u(l21), host)?;
                                    s_i32_3 = ops::i32_load(vm, 0, l22, 4u32)?;
                                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l7, l5, s_i32_2, s_i32_3, host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l24, l23, host)?;
                                    'blk_9: {
                                        if s_i32_0 != 0 {
                                            s_i32_1 = ops::i32_load(vm, 0, l10, 8u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, s_i32_1, host)?;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, ops::i64_extend_i32_u(l21), host)?;
                                            l25 = s_i32_0;
                                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l8, 5i32, l19, l25, l24, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, s_i32_1, host)?;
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
    l26 = l11;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    l28 = s_i32_0;
    l29 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l29, l28) != 0 {
                break 'blk_10;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
            l30 = s_i32_0;
            'blk_12: {
                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l30, host)?;
            }
            l29 = ops::i32_add(l29, 1i32);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    let __t0 = l0;
    let __t1 = 2212i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 6usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_0eeb15bbcd44(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_0eeb15bbcd44_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d67e0424201a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l11 = s_i32_0;
    l12 = l11;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l13 = s_i32_0;
    l14 = l10;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l16) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
            l18 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                l19 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l19, 12i32, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l19, 13i32, host)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_3 = ops::i32_load(vm, 0, l18, 24u32)?;
                        s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_3, 0i64, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_3, host)?;
                        l20 = s_i32_0;
                        s_i32_1 = ops::i32_load(vm, 0, l18, 12u32)?;
                        l21 = s_i32_1;
                        l22 = l20;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                        l23 = s_i32_1;
                        ops::i32_store(vm, 0, l23, 0u32, l21)?;
                        ops::i32_store(vm, 0, l23, 4u32, l22)?;
                        l24 = l23;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                        l25 = s_i32_1;
                        ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                        ops::i32_store(vm, 0, l25, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l25, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l25, 16u32, l24)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l25, host)?;
                        l12 = s_i32_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l19, 15i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l18, 40u32)?;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, 0i64, host)?;
                                l26 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l26, 16u32)?;
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                l27 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l26, 16u32)?;
                                l28 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                                l29 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                                l30 = s_i32_0;
                                l31 = 0i32;
                                'blk_7: {
                                    'blk_8: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l31, l30) != 0 {
                                            break 'blk_7;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
                                        l32 = s_i32_0;
                                        'blk_9: {
                                            s_i32_4 = ops::i32_load(vm, 0, l32, 0u32)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_4, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l27, s_i32_1, host)?;
                                        }
                                        l31 = ops::i32_add(l31, 1i32);
                                        continue 'blk_8;
                                        break 'blk_8;
                                    }
                                }
                                s_i32_1 = ops::i32_load(vm, 0, l26, 12u32)?;
                                l33 = s_i32_1;
                                s_i32_4 = ops::i32_load(vm, 0, l26, 8u32)?;
                                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_4, host)?;
                                l34 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l27, host)?;
                                l35 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                l36 = s_i32_1;
                                ops::i32_store(vm, 0, l36, 0u32, l33)?;
                                ops::i32_store(vm, 0, l36, 4u32, l34)?;
                                ops::i32_store(vm, 0, l36, 8u32, l35)?;
                                l37 = l36;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                l38 = s_i32_1;
                                ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                                ops::i32_store(vm, 0, l38, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l38, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l38, 16u32, l37)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, l38, host)?;
                                l13 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, 2213i32, host)?;
    l39 = l10;
    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
    l41 = s_i32_0;
    l42 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l42, l41) != 0 {
                break 'blk_10;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l40, ops::i32_mul(l42, 4i32)), 0u32)?;
            l43 = s_i32_0;
            'blk_12: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                l44 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l44, 15i32, host)?;
                'blk_13: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l12;
                    } else {
                        s_i32_0 = l11;
                    }
                }
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
                l46 = s_i32_0;
                l47 = l45;
                l48 = l13;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                l49 = s_i32_0;
                ops::i32_store(vm, 0, l49, 0u32, l46)?;
                ops::i32_store(vm, 0, l49, 4u32, l47)?;
                ops::i32_store(vm, 0, l49, 8u32, l48)?;
                l50 = l49;
                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 10usize, l0, l1, l2, l50, l4, l5, l6, l7, l8, l9, l43, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l44, 12i32, host)?;
                'blk_14: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l44, 13i32, host)?;
                    }
                }
                'blk_15: {
                    if s_i32_0 != 0 {
                        s_i32_3 = ops::i32_load(vm, 0, l43, 24u32)?;
                        s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_3, 0i64, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_3, host)?;
                        l51 = s_i32_0;
                        s_i32_1 = ops::i32_load(vm, 0, l43, 12u32)?;
                        l52 = s_i32_1;
                        l53 = l51;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                        l54 = s_i32_1;
                        ops::i32_store(vm, 0, l54, 0u32, l52)?;
                        ops::i32_store(vm, 0, l54, 4u32, l53)?;
                        l55 = l54;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                        l56 = s_i32_1;
                        ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                        ops::i32_store(vm, 0, l56, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l56, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l56, 16u32, l55)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l56, host)?;
                        l11 = s_i32_0;
                    } else {
                    }
                }
            }
            l42 = ops::i32_add(l42, 1i32);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    let __t0 = l0;
    let __t1 = 2214i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 9usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d67e0424201a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_d67e0424201a_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0d99f03b9005_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i64_11: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_3 = ops::i32_load(vm, 0, l10, 20u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, 1i32, s_i32_3, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 22i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, ops::i64_extend_i32_u(l12), host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 16u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 32u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l16 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    'blk_2: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), l16) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l17 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l17, l16)) != 0 {
                break 'blk_3;
            }
            l18 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l18, l17)) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l15, l18, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l15, l17, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l18, 1i64, host)?;
                    l18 = s_i64_0;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l17, 1i64, host)?;
            l17 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l16, host)?;
    l19 = s_i32_0;
    l20 = 1i32;
    l21 = 0i64;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l21, l16)) != 0 {
                break 'blk_8;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l14, l21, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l22 = s_i32_0;
            l23 = 0i32;
            l24 = 0i64;
            l25 = 0i64;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l25, l16)) != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l15, l25, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l22, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l23 = 1i32;
                            l24 = l25;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l25, 1i64, host)?;
                    l25 = s_i64_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            'blk_13: {
                if ops::i32_eqz(l23) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            'blk_14: {
                if ops::i64_ne(l24, l21) != 0 {
                    l20 = 0i32;
                } else {
                }
            }
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l19, l24, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l21, 1i64, host)?;
            l21 = s_i64_0;
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l19, host)?;
    l26 = s_i32_0;
    'blk_15: {
        if l20 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l10, host)?;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l5, l7, l8, 1i32, l12, host)?;
            l27 = 0i64;
            'blk_17: {
                'blk_18: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l27, l16)) != 0 {
                        break 'blk_17;
                    }
                    s_i64_11 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l26, l27, host)?;
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l15, s_i64_11, host)?;
                    s_i32_10 = ops::i32_load(vm, 0, s_i32_10, 4u32)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l27, 1i64, host)?;
                    l27 = s_i64_0;
                    continue 'blk_18;
                    break 'blk_18;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 2220i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 14usize, l16, host)?;
    l28 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 2213i32, host)?;
    l29 = 0i64;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l29, l16)) != 0 {
                break 'blk_19;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l15, l29, host)?;
            l30 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 15usize, l13, s_i32_1, host)?;
            l31 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l14, l31, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l32 = s_i32_0;
            s_i32_3 = ops::i32_load(vm, 0, l30, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l1, l2, l3, s_i32_3, host)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, 1i32, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_10 = ops::i32_load(vm, 0, l30, 4u32)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 2214i32, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l9, host)?;
            l34 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l28, l34, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l1, l2, l4, l5, l6, l7, l8, l32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l0, l34, host)?;
            s_i32_10 = ops::i32_load(vm, 0, l30, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l29, 1i64, host)?;
            l29 = s_i64_0;
            continue 'blk_20;
            break 'blk_20;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l28, host)?;
    l35 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 2219i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l5, l7, l8, 1i32, l12, host)?;
    l36 = 0i64;
    'blk_22: {
        'blk_23: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l36, l16)) != 0 {
                break 'blk_22;
            }
            s_i64_2 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l26, l36, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l35, s_i64_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l0, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l36, 1i64, host)?;
            l36 = s_i64_0;
            continue 'blk_23;
            break 'blk_23;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 2220i32, host)?;
    let __t0 = l0;
    let __t1 = 2214i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 10usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_0d99f03b9005(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_0d99f03b9005_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_696bf4303355_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l10, 28u32)?;
    l11 = s_i32_0;
    s_i32_3 = ops::i32_load(vm, 0, l10, 20u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, 1i32, s_i32_3, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 24i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, ops::i64_extend_i32_u(l13), host)?;
    l14 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l14, s_i32_1, host)?;
    l15 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, l15, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_3: {
                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l11, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l1, l2, l3, s_i32_3, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l11, 0i64, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l16, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l17, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_6: {
                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, 2219i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 10usize, l0, l1, l2, l5, l7, l8, 3i32, l13, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, 207i32, l15, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l14, 20u32)?;
    l18 = s_i32_0;
    l19 = 0i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, l19, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 12u32)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l11, 0i64, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                } else {
                    s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l18, l19, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l19, 1i64, host)?;
            l19 = s_i64_0;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    let __t0 = l0;
    let __t1 = 2220i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 9usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_696bf4303355(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_696bf4303355_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5a7310198a7c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 33i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_3, host)?;
            l13 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 34i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l12, 0i64, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, l3, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 35i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_3, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l12, 0i64, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, l3, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l17, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 24i32, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2213i32, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l17, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2214i32, host)?;
                        }
                    }
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l17, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, 203i32, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
                }
            }
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 36i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_3, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l12, 0i64, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, l3, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l20, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l20, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l4, l5, l6, l7, l8, l19, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l20, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
                }
            }
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 37i32, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_3, host)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 23i32, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 5u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l12, 0i64, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, l3, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l24, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2219i32, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l22, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l5, l7, l8, 2i32, s_i32_7, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l24, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2220i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l12, 0i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, l3, l26, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l26, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 23i32, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 5u32)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_19: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2547i32, host)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l26, host)?;
    let __t0 = l0;
    let __t1 = 0i64;
    return dispatch.tail_step_p_i32_i64_ret_void(c_map, 5usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_5a7310198a7c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_5a7310198a7c_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d1204c9c0f96_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i32_12: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l11, 0i64, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l1, l2, l3, l13, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l1, l14, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l17 = s_i32_0;
    l18 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l18, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l12, l18, host)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l16, s_i32_1, host)?;
            l19 = s_i64_0;
            l20 = 0i64;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l20, l18)) != 0 {
                        break 'blk_4;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l17, l20, host)?;
                    'blk_6: {
                        if ops::i64_eq(s_i64_0, l19) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l20, 1i64, host)?;
                    l20 = s_i64_0;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l17, l19, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l18, 1i64, host)?;
            l18 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l17, host)?;
    l21 = s_i32_0;
    'blk_7: {
        if ops::i32_eq(l10, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
            'blk_8: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
            'blk_9: {
                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l9, host)?;
    l22 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l22, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    'blk_10: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            'blk_11: {
                if ops::i32_eq(l10, 1i32) != 0 {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l11, 1i64, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, 2454i32, host)?;
                }
            }
        } else {
            'blk_12: {
                if ops::i32_eq(l10, 1i32) != 0 {
                    l23 = 0i64;
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l23, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_13;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l21, l23, host)?;
                            l24 = s_i64_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, 2448i32, host)?;
                            dispatch.call_p_i32_i32_i32_i64_ret_void(vm, c_map, 17usize, l0, l15, l22, l24, host)?;
                            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l16, l24, host)?;
                            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l12, l23, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 18usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l22, s_i32_11, s_i32_12, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l23, 1i64, host)?;
                            l23 = s_i64_0;
                            continue 'blk_14;
                            break 'blk_14;
                        }
                    }
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l11, 1i64, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 19usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
                    l25 = s_i64_0;
                    l26 = 0i64;
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l26, l25)) != 0 {
                                break 'blk_15;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l21, l26, host)?;
                            l27 = s_i64_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, 2448i32, host)?;
                            dispatch.call_p_i32_i32_i32_i64_ret_void(vm, c_map, 17usize, l0, l15, l22, l27, host)?;
                            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l16, l27, host)?;
                            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l12, l26, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 18usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l22, s_i32_11, s_i32_12, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
                            l26 = s_i64_0;
                            continue 'blk_16;
                            break 'blk_16;
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l21, l25, host)?;
                    l28 = s_i64_0;
                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l16, l28, host)?;
                    s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l12, l25, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 18usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l22, s_i32_11, s_i32_12, host)?;
                }
            }
        }
    }
    let __t0 = l0;
    let __t1 = 2214i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 13usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d1204c9c0f96(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_d1204c9c0f96_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

}
