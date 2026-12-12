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

//! Generated native Rust WebAssembly substitute chunk `85899_92792_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_3ae04b356b76(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l2, host)?;
    l3 = s_i64_0;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = l2;
    l7 = 0i64;
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l6, l7, l11, host)?;
    l12 = s_i32_0;
    l13 = l12;
    l14 = 1116304i64;
    l15 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l17, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l18 = l12;
            l19 = 1116333i64;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l18, l22, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l23 = l12;
                    l24 = 1116315i64;
                    l25 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l23, l27, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l28 = l12;
                            l29 = 1116329i64;
                            l30 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l31 = s_i32_0;
                            ops::i64_store(vm, 0, l31, 0u32, l29)?;
                            ops::i64_store(vm, 0, l31, 8u32, l30)?;
                            l32 = l31;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l28, l32, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l33 = l12;
                                    l34 = 1116335i64;
                                    l35 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l36 = s_i32_0;
                                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                    l37 = l36;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l33, l37, host)?;
                                    'blk_6: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l38 = l12;
                                            l39 = 1116336i64;
                                            l40 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l41 = s_i32_0;
                                            ops::i64_store(vm, 0, l41, 0u32, l39)?;
                                            ops::i64_store(vm, 0, l41, 8u32, l40)?;
                                            l42 = l41;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l38, l42, host)?;
                                            'blk_7: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l43 = l12;
                                                    l44 = 1116342i64;
                                                    l45 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                    l46 = s_i32_0;
                                                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                                                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                                                    l47 = l46;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l43, l47, host)?;
                                                    'blk_8: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l48 = l12;
                                                            l49 = 1116311i64;
                                                            l50 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                            l51 = s_i32_0;
                                                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                                            l52 = l51;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l48, l52, host)?;
                                                            'blk_9: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l53 = l12;
                                                                    l54 = 1116312i64;
                                                                    l55 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                                    l56 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                                                                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                                                                    l57 = l56;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l53, l57, host)?;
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
    l58 = s_i32_0;
    return Ok(l58);
    }

    #[inline(never)]
    pub fn f_b9937d52fae1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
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
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l2, ops::i32_mul(l4, 4i32)), 0u32)?;
            l5 = s_i32_0;
            'blk_3: {
                l6 = l5;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
                l7 = s_i32_0;
                l8 = l7;
                l9 = 1114112i64;
                l10 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l11 = s_i32_0;
                ops::i64_store(vm, 0, l11, 0u32, l9)?;
                ops::i64_store(vm, 0, l11, 8u32, l10)?;
                l12 = l11;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l12, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l13 = l7;
                        l14 = 1116040i64;
                        l15 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l16 = s_i32_0;
                        ops::i64_store(vm, 0, l16, 0u32, l14)?;
                        ops::i64_store(vm, 0, l16, 8u32, l15)?;
                        l17 = l16;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l17, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l18 = l7;
                        l19 = 1114112i64;
                        l20 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l21 = s_i32_0;
                        ops::i64_store(vm, 0, l21, 0u32, l19)?;
                        ops::i64_store(vm, 0, l21, 8u32, l20)?;
                        l22 = l21;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, l22, host)?;
                        l23 = s_i32_0;
                        l24 = l23;
                        l25 = 647i64;
                        l26 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l27 = s_i32_0;
                        ops::i64_store(vm, 0, l27, 0u32, l25)?;
                        ops::i64_store(vm, 0, l27, 8u32, l26)?;
                        l28 = l27;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l24, l28, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l29 = l23;
                                l30 = 1928i64;
                                l31 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l32 = s_i32_0;
                                ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                l33 = l32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l29, l33, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l34 = 1i32;
                                return Ok(l34);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l35 = 0i32;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_4debd8b4f6ee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 1114726i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    l7 = 1114683i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l10 = l9;
    l11 = 1114723i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 16u32, l6)?;
    ops::i32_store(vm, 0, l15, 20u32, l10)?;
    ops::i32_store(vm, 0, l15, 24u32, l14)?;
    l16 = l15;
    l17 = l16;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l20, l19) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
            l21 = s_i32_0;
            'blk_3: {
                l22 = l2;
                l23 = l1;
                l24 = l21;
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l22, l23, l24, host)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l26 = l2;
                        l27 = 2i32;
                        s_i32_0 = ops::i32_load(vm, 0, l25, 12u32)?;
                        l28 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l29 = s_i32_0;
                        ops::i32_store(vm, 0, l29, 0u32, l26)?;
                        ops::i32_store8(vm, 0, l29, 4u32, l27)?;
                        ops::i32_store(vm, 0, l29, 8u32, l28)?;
                        l30 = l29;
                        return Ok(l30);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                l33 = s_i32_0;
                l34 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l34, l33) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
                        l35 = s_i32_0;
                        'blk_7: {
                            l36 = l2;
                            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                            l37 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l36, l37, host)?;
                            l38 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l39 = l2;
                                    l40 = 2i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                                    l41 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l42 = s_i32_0;
                                    ops::i32_store(vm, 0, l42, 0u32, l39)?;
                                    ops::i32_store8(vm, 0, l42, 4u32, l40)?;
                                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                                    l43 = l42;
                                    return Ok(l43);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 5u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                                    l44 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l44, host)?;
                                    l45 = s_i32_0;
                                    l46 = l45;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l46, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l47 = l2;
                                            l48 = l45;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l47, l48, host)?;
                                            l49 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                                            l2 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                                            l50 = s_i32_0;
                                            l51 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l50, l51, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    l52 = l49;
                                                    return Ok(l52);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                                            l53 = s_i32_0;
                                            l54 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l53, l54, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                                                    l55 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l55, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    l56 = l2;
                                                    l57 = 1i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                                                    l58 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                    l59 = s_i32_0;
                                                    ops::i32_store(vm, 0, l59, 0u32, l56)?;
                                                    ops::i32_store8(vm, 0, l59, 4u32, l57)?;
                                                    ops::i32_store(vm, 0, l59, 8u32, l58)?;
                                                    l60 = l59;
                                                    return Ok(l60);
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l34 = ops::i32_add(l34, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l61 = l2;
    l62 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    l64 = l63;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, l61)?;
    ops::i32_store8(vm, 0, l65, 4u32, l62)?;
    ops::i32_store(vm, 0, l65, 8u32, l64)?;
    l66 = l65;
    return Ok(l66);
    }

    #[inline(never)]
    pub fn f_51e08c57a800(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    l5 = l2;
    l6 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    l13 = l2;
    l14 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l14, host)?;
    l15 = s_i32_0;
    l16 = l0;
    l17 = 1114723i64;
    l18 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    l21 = 1114683i64;
    l22 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    l24 = l23;
    l25 = 1114726i64;
    l26 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l27 = s_i32_0;
    ops::i64_store(vm, 0, l27, 0u32, l25)?;
    ops::i64_store(vm, 0, l27, 8u32, l26)?;
    l28 = l27;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l29, 16u32, l20)?;
    ops::i32_store(vm, 0, l29, 20u32, l24)?;
    ops::i32_store(vm, 0, l29, 24u32, l28)?;
    l30 = l29;
    l31 = l30;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l33 = s_i32_0;
    l34 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l34, l33) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
            l35 = s_i32_0;
            'blk_4: {
                l36 = l16;
                l37 = l1;
                l38 = l35;
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l36, l37, l38, host)?;
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                l16 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l40 = l16;
                        l41 = 2i32;
                        s_i32_0 = ops::i32_load(vm, 0, l39, 12u32)?;
                        l42 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                        l43 = s_i32_0;
                        ops::i32_store(vm, 0, l43, 0u32, l40)?;
                        ops::i32_store8(vm, 0, l43, 4u32, l41)?;
                        ops::i32_store(vm, 0, l43, 8u32, l42)?;
                        l44 = l43;
                        return Ok(l44);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                l46 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                l47 = s_i32_0;
                l48 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l48, l47) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l46, ops::i32_mul(l48, 4i32)), 0u32)?;
                        l49 = s_i32_0;
                        'blk_8: {
                            l50 = l16;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                            l51 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l50, l51, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                            l16 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l53 = l16;
                                    l54 = 2i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                                    l55 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, l53)?;
                                    ops::i32_store8(vm, 0, l56, 4u32, l54)?;
                                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                                    l57 = l56;
                                    return Ok(l57);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 5u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                    l58 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l58, host)?;
                                    l59 = s_i32_0;
                                    l60 = l59;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l60, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l61 = l16;
                                            l62 = l59;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l61, l62, host)?;
                                            l63 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
                                            l16 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
                                            l64 = s_i32_0;
                                            l65 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l64, l65, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    l66 = l63;
                                                    return Ok(l66);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
                                            l67 = s_i32_0;
                                            l68 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l67, l68, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                                                    l69 = s_i32_0;
                                                    l70 = l69;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l70, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            l71 = l69;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l71, host)?;
                                                            'blk_15: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l72 = l69;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l72, host)?;
                                                                    'blk_16: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l69, host)?;
                                                                            l73 = s_i64_0;
                                                                            l74 = 1i64;
                                                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l73, l74, host)?;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            l75 = l69;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l75, host)?;
                                                            'blk_18: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l76 = l69;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l76, host)?;
                                                                }
                                                            }
                                                            'blk_19: {
                                                                if s_i32_0 != 0 {
                                                                    l77 = l16;
                                                                    l78 = 1i32;
                                                                    l79 = l69;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                    l80 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l80, 0u32, l77)?;
                                                                    ops::i32_store8(vm, 0, l80, 4u32, l78)?;
                                                                    ops::i32_store(vm, 0, l80, 8u32, l79)?;
                                                                    l81 = l80;
                                                                    return Ok(l81);
                                                                } else {
                                                                }
                                                            }
                                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l69, host)?;
                                                            l82 = s_i64_0;
                                                            l83 = 1i64;
                                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l82, l83, host)?;
                                                            'blk_20: {
                                                                if s_i32_0 != 0 {
                                                                    l84 = l69;
                                                                    l85 = 0i64;
                                                                    l86 = 1114112i64;
                                                                    l87 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l88 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l88, 0u32, l86)?;
                                                                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                                                                    l89 = l88;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 16usize, l84, l85, l89, host)?;
                                                                    l90 = s_i32_0;
                                                                    l91 = 1114372i64;
                                                                    l92 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l93 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l93, 0u32, l91)?;
                                                                    ops::i64_store(vm, 0, l93, 8u32, l92)?;
                                                                    l94 = l93;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l90, l94, host)?;
                                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_21: {
                                                                if s_i32_0 != 0 {
                                                                    l95 = l69;
                                                                    l96 = 0i64;
                                                                    l97 = 1114112i64;
                                                                    l98 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l99 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l99, 0u32, l97)?;
                                                                    ops::i64_store(vm, 0, l99, 8u32, l98)?;
                                                                    l100 = l99;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 16usize, l95, l96, l100, host)?;
                                                                    l101 = s_i32_0;
                                                                    l102 = l16;
                                                                    l103 = l101;
                                                                    l104 = l15;
                                                                    vm.enter_call()?;
                                                                    let __call_res = Self::f_51e08c57a800(vm, dispatch, g_map, c_map, l102, l103, l104, host);
                                                                    vm.exit_call();
                                                                    s_i32_0 = __call_res?;
                                                                    l105 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
                                                                    l16 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l105, 4u32)?;
                                                                    l106 = s_i32_0;
                                                                    l107 = 2i32;
                                                                    vm.deduct_1(host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l106, l107, host)?;
                                                                    'blk_22: {
                                                                        if s_i32_0 != 0 {
                                                                            l108 = l105;
                                                                            return Ok(l108);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l105, 4u32)?;
                                                                    l109 = s_i32_0;
                                                                    l110 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l109, l110, host)?;
                                                                    'blk_23: {
                                                                        if s_i32_0 != 0 {
                                                                            l111 = l16;
                                                                            l112 = 1i32;
                                                                            l113 = l69;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                            l114 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l114, 0u32, l111)?;
                                                                            ops::i32_store8(vm, 0, l114, 4u32, l112)?;
                                                                            ops::i32_store(vm, 0, l114, 8u32, l113)?;
                                                                            l115 = l114;
                                                                            return Ok(l115);
                                                                        } else {
                                                                        }
                                                                    }
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                            l116 = l16;
                                            s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                            l117 = s_i32_0;
                                            l118 = l15;
                                            vm.enter_call()?;
                                            let __call_res = Self::f_51e08c57a800(vm, dispatch, g_map, c_map, l116, l117, l118, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l119 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l119, 0u32)?;
                                            l16 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l119, 4u32)?;
                                            l120 = s_i32_0;
                                            l121 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l120, l121, host)?;
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    l122 = l119;
                                                    return Ok(l122);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l119, 4u32)?;
                                            l123 = s_i32_0;
                                            l124 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l123, l124, host)?;
                                            'blk_25: {
                                                if s_i32_0 != 0 {
                                                    l125 = l119;
                                                    return Ok(l125);
                                                } else {
                                                }
                                            }
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l48 = ops::i32_add(l48, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l34 = ops::i32_add(l34, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l126 = l16;
    l127 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l128 = s_i32_0;
    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
    ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
    l129 = l128;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l130 = s_i32_0;
    ops::i32_store(vm, 0, l130, 0u32, l126)?;
    ops::i32_store8(vm, 0, l130, 4u32, l127)?;
    ops::i32_store(vm, 0, l130, 8u32, l129)?;
    l131 = l130;
    return Ok(l131);
    }

    #[inline(never)]
    pub fn f_1a3cbbd586f8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    l5 = l4;
    let __t0 = l2;
    let __t1 = l3;
    let __t2 = l5;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_1a3cbbd586f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1a3cbbd586f8_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1fe670b8fd25(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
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
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            return Ok(l4);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l5 = s_i64_0;
    l6 = l5;
    l7 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = l0;
            return Ok(l8);
        } else {
        }
    }
    l9 = l0;
    l10 = 0i64;
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l9, l10, l14, host)?;
    l15 = s_i32_0;
    l16 = 1116039i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l15, l19, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l20 = l0;
            l21 = l5;
            l22 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l21, l22, host)?;
            l23 = s_i64_0;
            l24 = 1114112i64;
            l25 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l20, l23, l27, host)?;
            l28 = s_i32_0;
            l29 = 1116040i64;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l28, l32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l33 = l0;
            l34 = 1i64;
            l35 = l5;
            l36 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l35, l36, host)?;
            l37 = s_i64_0;
            l38 = l34;
            l39 = l37;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l38, l39, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l40 = l37;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l33, host)?;
                    l41 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l40, l41, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l42 = 1i32;
                    l43 = l33;
                    l44 = l34;
                    l45 = l37;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l43, l44, l45, host)?;
                    l46 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store8(vm, 0, l47, 0u32, l42)?;
                    ops::i32_store(vm, 0, l47, 4u32, l46)?;
                    s_i32_0 = l47;
                } else {
                    l48 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    l50 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l48)?;
                    ops::i32_store(vm, 0, l51, 4u32, l50)?;
                    s_i32_0 = l51;
                }
            }
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = l53;
                } else {
                    s_i32_0 = l0;
                }
            }
        } else {
            s_i32_0 = l0;
        }
    }
    l54 = s_i32_0;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_57bee76122df(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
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
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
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
    let mut l184: i64 = 0i64;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i64 = 0i64;
    let mut l204: i64 = 0i64;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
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
    let mut l244: i64 = 0i64;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i64 = 0i64;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i64 = 0i64;
    let mut l256: i64 = 0i64;
    let mut l257: i32 = 0i32;
    let mut l258: i64 = 0i64;
    let mut l259: i64 = 0i64;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i64 = 0i64;
    let mut l264: i64 = 0i64;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i64 = 0i64;
    let mut l268: i64 = 0i64;
    let mut l269: i32 = 0i32;
    let mut l270: i64 = 0i64;
    let mut l271: i64 = 0i64;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i64 = 0i64;
    let mut l276: i64 = 0i64;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i64 = 0i64;
    let mut l280: i64 = 0i64;
    let mut l281: i64 = 0i64;
    let mut l282: i64 = 0i64;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i64 = 0i64;
    let mut l286: i64 = 0i64;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    l6 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l7 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l8 = s_i64_0;
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l10 = l9;
            l11 = l8;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l10, l11, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l12 = l1;
            l13 = l9;
            l14 = 1114112i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l12, l13, l17, host)?;
            l18 = s_i32_0;
            l19 = l18;
            l20 = 1114367i64;
            l21 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l19, l23, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l24 = l7;
                    l25 = l18;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l24, l25, host)?;
                    l26 = l9;
                    l27 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l26, l27, host)?;
                    l28 = s_i64_0;
                    l29 = l28;
                    l30 = l8;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l29, l30, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l31 = l7;
                            l32 = l1;
                            l33 = l28;
                            l34 = 1114112i64;
                            l35 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l36 = s_i32_0;
                            ops::i64_store(vm, 0, l36, 0u32, l34)?;
                            ops::i64_store(vm, 0, l36, 8u32, l35)?;
                            l37 = l36;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l32, l33, l37, host)?;
                            l38 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l31, l38, host)?;
                            l39 = l28;
                            l40 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l39, l40, host)?;
                            l9 = s_i64_0;
                        } else {
                            l9 = l28;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l41 = l18;
            l42 = 1114315i64;
            l43 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i64_store(vm, 0, l44, 0u32, l42)?;
            ops::i64_store(vm, 0, l44, 8u32, l43)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l41, l45, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l46 = l7;
                    l47 = l18;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l46, l47, host)?;
                    l48 = l9;
                    l49 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l48, l49, host)?;
                    l9 = s_i64_0;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            l50 = l9;
                            l51 = l8;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l50, l51, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_6;
                            }
                            l52 = l1;
                            l53 = l9;
                            l54 = 1114112i64;
                            l55 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i64_store(vm, 0, l56, 0u32, l54)?;
                            ops::i64_store(vm, 0, l56, 8u32, l55)?;
                            l57 = l56;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l52, l53, l57, host)?;
                            l58 = s_i32_0;
                            l59 = l7;
                            l60 = l58;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l59, l60, host)?;
                            l61 = l9;
                            l62 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l61, l62, host)?;
                            l9 = s_i64_0;
                            l63 = l58;
                            l64 = 1114316i64;
                            l65 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l66 = s_i32_0;
                            ops::i64_store(vm, 0, l66, 0u32, l64)?;
                            ops::i64_store(vm, 0, l66, 8u32, l65)?;
                            l67 = l66;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l63, l67, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    break 'blk_6;
                                } else {
                                }
                            }
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l68 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l68, host)?;
            l69 = s_i32_0;
            l70 = l69;
            l71 = 1114111i64;
            l72 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i64_store(vm, 0, l73, 0u32, l71)?;
            ops::i64_store(vm, 0, l73, 8u32, l72)?;
            l74 = l73;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l70, l74, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l75 = l7;
                    l76 = l18;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l75, l76, host)?;
                    l77 = l9;
                    l78 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l77, l78, host)?;
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l79 = l69;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l79, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l80 = l3;
                    l81 = l69;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l80, l81, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l82 = l5;
                            l83 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 47i32, host)?;
                            l84 = s_i32_0;
                            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                            ops::i32_store(vm, 0, l84, 4u32, 31i32)?;
                            ops::i32_store(vm, 0, l84, 8u32, 31i32)?;
                            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l84, 16u32, 8675375877181372739i64)?;
                            ops::i64_store(vm, 0, l84, 24u32, 2334956330750468464i64)?;
                            ops::i64_store(vm, 0, l84, 32u32, 4708267568373264999i64)?;
                            ops::i32_store8(vm, 0, l84, 40u32, 83i32)?;
                            ops::i32_store8(vm, 0, l84, 41u32, 77i32)?;
                            ops::i32_store8(vm, 0, l84, 42u32, 32i32)?;
                            ops::i32_store8(vm, 0, l84, 43u32, 110i32)?;
                            ops::i32_store8(vm, 0, l84, 44u32, 111i32)?;
                            ops::i32_store8(vm, 0, l84, 45u32, 100i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l84, 46u32, 101i32)?;
                            l85 = l84;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l85, host)?;
                            l86 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store(vm, 0, l87, 0u32, l82)?;
                            ops::i32_store8(vm, 0, l87, 4u32, l83)?;
                            ops::i32_store(vm, 0, l87, 8u32, l86)?;
                            l88 = l87;
                            return Ok(l88);
                        } else {
                        }
                    }
                    l89 = l5;
                    l90 = l69;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l89, l90, host)?;
                    l91 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 4u32)?;
                    l92 = s_i32_0;
                    l93 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l92, l93, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l94 = l5;
                            l95 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l91, 8u32)?;
                            l96 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l97 = s_i32_0;
                            ops::i32_store(vm, 0, l97, 0u32, l94)?;
                            ops::i32_store8(vm, 0, l97, 4u32, l95)?;
                            ops::i32_store(vm, 0, l97, 8u32, l96)?;
                            l98 = l97;
                            return Ok(l98);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 4u32)?;
                    l99 = s_i32_0;
                    l100 = 1i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l99, l100, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l101 = l5;
                            l102 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 54i32, host)?;
                            l103 = s_i32_0;
                            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                            ops::i32_store(vm, 0, l103, 4u32, 38i32)?;
                            ops::i32_store(vm, 0, l103, 8u32, 38i32)?;
                            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l103, 16u32, 4708267568373264967i64)?;
                            ops::i64_store(vm, 0, l103, 24u32, 2334382411613228371i64)?;
                            ops::i64_store(vm, 0, l103, 32u32, 7598543892943762281i64)?;
                            ops::i64_store(vm, 0, l103, 40u32, 7955925892589447022i64)?;
                            ops::i32_store8(vm, 0, l103, 48u32, 97i32)?;
                            ops::i32_store8(vm, 0, l103, 49u32, 99i32)?;
                            ops::i32_store8(vm, 0, l103, 50u32, 116i32)?;
                            ops::i32_store8(vm, 0, l103, 51u32, 105i32)?;
                            ops::i32_store8(vm, 0, l103, 52u32, 118i32)?;
                            ops::i32_store8(vm, 0, l103, 53u32, 101i32)?;
                            l104 = l103;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l104, host)?;
                            l105 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store(vm, 0, l106, 0u32, l101)?;
                            ops::i32_store8(vm, 0, l106, 4u32, l102)?;
                            ops::i32_store(vm, 0, l106, 8u32, l105)?;
                            l107 = l106;
                            return Ok(l107);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l91, 8u32)?;
                    l108 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l108, host)?;
                    l109 = s_i64_0;
                    l110 = 3i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l109, l110, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l111 = l108;
                            l112 = 0i64;
                            l113 = 1114112i64;
                            l114 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l115 = s_i32_0;
                            ops::i64_store(vm, 0, l115, 0u32, l113)?;
                            ops::i64_store(vm, 0, l115, 8u32, l114)?;
                            l116 = l115;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l111, l112, l116, host)?;
                            l117 = s_i32_0;
                            l118 = 1114698i64;
                            l119 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l120 = s_i32_0;
                            ops::i64_store(vm, 0, l120, 0u32, l118)?;
                            ops::i64_store(vm, 0, l120, 8u32, l119)?;
                            l121 = l120;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l117, l121, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    l122 = l108;
                                    l123 = 1i64;
                                    l124 = 1114112i64;
                                    l125 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l126 = s_i32_0;
                                    ops::i64_store(vm, 0, l126, 0u32, l124)?;
                                    ops::i64_store(vm, 0, l126, 8u32, l125)?;
                                    l127 = l126;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l122, l123, l127, host)?;
                                    l128 = s_i32_0;
                                    l129 = 1114727i64;
                                    l130 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l131 = s_i32_0;
                                    ops::i64_store(vm, 0, l131, 0u32, l129)?;
                                    ops::i64_store(vm, 0, l131, 8u32, l130)?;
                                    l132 = l131;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l128, l132, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l133 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l135 = s_i32_0;
                    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                    ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                    l134 = l135;
                    l137 = l3;
                    l138 = l69;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l137, l138, host)?;
                    l136 = s_i32_0;
                    l139 = l4;
                    'blk_16: {
                        if l133 != 0 {
                            l140 = l4;
                            l141 = l69;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l140, l141, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    l142 = l5;
                                    l143 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 59i32, host)?;
                                    l144 = s_i32_0;
                                    ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
                                    ops::i32_store(vm, 0, l144, 4u32, 43i32)?;
                                    ops::i32_store(vm, 0, l144, 8u32, 43i32)?;
                                    ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l144, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l144, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l144, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l144, 40u32, 8388363798446099795i64)?;
                                    ops::i64_store(vm, 0, l144, 48u32, 7526766700062253177i64)?;
                                    ops::i32_store8(vm, 0, l144, 56u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l144, 57u32, 110i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l144, 58u32, 100i32)?;
                                    l145 = l144;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l145, host)?;
                                    l146 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l147 = s_i32_0;
                                    ops::i32_store(vm, 0, l147, 0u32, l142)?;
                                    ops::i32_store8(vm, 0, l147, 4u32, l143)?;
                                    ops::i32_store(vm, 0, l147, 8u32, l146)?;
                                    l148 = l147;
                                    return Ok(l148);
                                } else {
                                }
                            }
                            l149 = l4;
                            l150 = l69;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l149, l150, host)?;
                            l139 = s_i32_0;
                            l151 = l5;
                            l152 = l18;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l151, l152, host)?;
                            l153 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l153, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l153, 4u32)?;
                            l154 = s_i32_0;
                            l155 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l154, l155, host)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    l156 = l5;
                                    l157 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l153, 8u32)?;
                                    l158 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l159 = s_i32_0;
                                    ops::i32_store(vm, 0, l159, 0u32, l156)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l159, 4u32, l157)?;
                                    ops::i32_store(vm, 0, l159, 8u32, l158)?;
                                    l160 = l159;
                                    return Ok(l160);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l153, 4u32)?;
                            l161 = s_i32_0;
                            l162 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l161, l162, host)?;
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    l163 = l5;
                                    l164 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 61i32, host)?;
                                    vm.deduct_1(host)?;
                                    l165 = s_i32_0;
                                    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                                    ops::i32_store(vm, 0, l165, 4u32, 45i32)?;
                                    ops::i32_store(vm, 0, l165, 8u32, 45i32)?;
                                    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l165, 16u32, 7954799949753971271i64)?;
                                    ops::i64_store(vm, 0, l165, 24u32, 8314040875788560756i64)?;
                                    ops::i64_store(vm, 0, l165, 32u32, 7598807740088020512i64)?;
                                    ops::i64_store(vm, 0, l165, 40u32, 2327608122520135030i64)?;
                                    ops::i64_store(vm, 0, l165, 48u32, 8317990652099126628i64)?;
                                    ops::i32_store8(vm, 0, l165, 56u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l165, 57u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l165, 58u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l165, 59u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l165, 60u32, 110i32)?;
                                    l166 = l165;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l166, host)?;
                                    l167 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l168 = s_i32_0;
                                    ops::i32_store(vm, 0, l168, 0u32, l163)?;
                                    ops::i32_store8(vm, 0, l168, 4u32, l164)?;
                                    ops::i32_store(vm, 0, l168, 8u32, l167)?;
                                    l169 = l168;
                                    return Ok(l169);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l153, 8u32)?;
                            l134 = s_i32_0;
                        } else {
                            l170 = l5;
                            l171 = l108;
                            l172 = l69;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l173 = s_i32_0;
                            ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
                            ops::i32_store(vm, 0, l173, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l173, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l173, 16u32, l172)?;
                            l174 = l173;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 20usize, l170, l171, l174, host)?;
                            l175 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l175, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l175, 4u32)?;
                            l176 = s_i32_0;
                            l177 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l176, l177, host)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    l178 = l5;
                                    l179 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l175, 8u32)?;
                                    vm.deduct_1(host)?;
                                    l180 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l181 = s_i32_0;
                                    ops::i32_store(vm, 0, l181, 0u32, l178)?;
                                    ops::i32_store8(vm, 0, l181, 4u32, l179)?;
                                    ops::i32_store(vm, 0, l181, 8u32, l180)?;
                                    l182 = l181;
                                    return Ok(l182);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l175, 8u32)?;
                            l134 = s_i32_0;
                        }
                    }
                    l183 = l134;
                    vm.deduct_1(host)?;
                    l184 = l6;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, l183, l184, host)?;
                    l185 = s_i32_0;
                    l186 = l5;
                    l187 = l185;
                    l188 = l6;
                    l189 = l136;
                    l190 = l139;
                    vm.enter_call()?;
                    let __call_res = Self::f_57bee76122df(vm, dispatch, g_map, c_map, l186, l187, l188, l189, l190, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l191 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l191, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l191, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            l192 = l191;
                            return Ok(l192);
                        } else {
                        }
                    }
                    l193 = l7;
                    s_i32_0 = ops::i32_load(vm, 0, l191, 8u32)?;
                    l194 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l193, l194, host)?;
                    l195 = l9;
                    l196 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l195, l196, host)?;
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l197 = l69;
            l198 = 1114112i64;
            l199 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l200 = s_i32_0;
            ops::i64_store(vm, 0, l200, 0u32, l198)?;
            ops::i64_store(vm, 0, l200, 8u32, l199)?;
            l201 = l200;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l197, l201, host)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    l202 = l69;
                    l203 = 8589934592i64;
                    l204 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l205 = s_i32_0;
                    ops::i64_store(vm, 0, l205, 0u32, l203)?;
                    ops::i64_store(vm, 0, l205, 8u32, l204)?;
                    l206 = l205;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l202, l206, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    l207 = l69;
                    l208 = 2228223i64;
                    l209 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l210 = s_i32_0;
                    ops::i64_store(vm, 0, l210, 0u32, l208)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l210, 8u32, l209)?;
                    l211 = l210;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l207, l211, host)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l212 = l69;
                            l213 = 1114112i64;
                            l214 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l215 = s_i32_0;
                            ops::i64_store(vm, 0, l215, 0u32, l213)?;
                            ops::i64_store(vm, 0, l215, 8u32, l214)?;
                            l216 = l215;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l212, l216, host)?;
                            l217 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 27usize, l217, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l218 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l218, host)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            l219 = l4;
                            l220 = l69;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l219, l220, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l221 = l5;
                                    l222 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 52i32, host)?;
                                    l223 = s_i32_0;
                                    ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
                                    ops::i32_store(vm, 0, l223, 4u32, 36i32)?;
                                    ops::i32_store(vm, 0, l223, 8u32, 36i32)?;
                                    ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l223, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l223, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l223, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l223, 40u32, 8390891550143434067i64)?;
                                    ops::i32_store8(vm, 0, l223, 48u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l223, 49u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l223, 50u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l223, 51u32, 100i32)?;
                                    l224 = l223;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l224, host)?;
                                    l225 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l226 = s_i32_0;
                                    ops::i32_store(vm, 0, l226, 0u32, l221)?;
                                    ops::i32_store8(vm, 0, l226, 4u32, l222)?;
                                    ops::i32_store(vm, 0, l226, 8u32, l225)?;
                                    l227 = l226;
                                    return Ok(l227);
                                } else {
                                }
                            }
                            l228 = l5;
                            l229 = l18;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l228, l229, host)?;
                            l230 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l230, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l230, 4u32)?;
                            l231 = s_i32_0;
                            l232 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l231, l232, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l233 = l5;
                                    l234 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l230, 8u32)?;
                                    l235 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l236 = s_i32_0;
                                    ops::i32_store(vm, 0, l236, 0u32, l233)?;
                                    ops::i32_store8(vm, 0, l236, 4u32, l234)?;
                                    ops::i32_store(vm, 0, l236, 8u32, l235)?;
                                    l237 = l236;
                                    return Ok(l237);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l230, 4u32)?;
                            l238 = s_i32_0;
                            l239 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l238, l239, host)?;
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    l240 = l4;
                                    l241 = l69;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l240, l241, host)?;
                                    l242 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l230, 8u32)?;
                                    l243 = s_i32_0;
                                    l244 = l6;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, l243, l244, host)?;
                                    l245 = s_i32_0;
                                    l246 = l5;
                                    l247 = l245;
                                    l248 = l6;
                                    l249 = l3;
                                    l250 = l242;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_57bee76122df(vm, dispatch, g_map, c_map, l246, l247, l248, l249, l250, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l251 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l251, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l251, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            l252 = l251;
                                            return Ok(l252);
                                        } else {
                                        }
                                    }
                                    l253 = l7;
                                    s_i32_0 = ops::i32_load(vm, 0, l251, 8u32)?;
                                    l254 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l253, l254, host)?;
                                    l255 = l9;
                                    l256 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l255, l256, host)?;
                                    l9 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l257 = l18;
            l258 = 1116039i64;
            l259 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l260 = s_i32_0;
            ops::i64_store(vm, 0, l260, 0u32, l258)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l260, 8u32, l259)?;
            l261 = l260;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l257, l261, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l262 = l18;
                    l263 = 1114372i64;
                    l264 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l265 = s_i32_0;
                    ops::i64_store(vm, 0, l265, 0u32, l263)?;
                    ops::i64_store(vm, 0, l265, 8u32, l264)?;
                    l266 = l265;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l262, l266, host)?;
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    l267 = l6;
                    l268 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l267, l268, host)?;
                    l6 = s_i64_0;
                } else {
                    l269 = l18;
                    l270 = 1116040i64;
                    l271 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l272 = s_i32_0;
                    ops::i64_store(vm, 0, l272, 0u32, l270)?;
                    ops::i64_store(vm, 0, l272, 8u32, l271)?;
                    l273 = l272;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l269, l273, host)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l274 = l18;
                            l275 = 1114373i64;
                            l276 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l277 = s_i32_0;
                            ops::i64_store(vm, 0, l277, 0u32, l275)?;
                            ops::i64_store(vm, 0, l277, 8u32, l276)?;
                            l278 = l277;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l274, l278, host)?;
                        }
                    }
                    'blk_33: {
                        if s_i32_0 != 0 {
                            l279 = l6;
                            l280 = 0i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 28usize, l279, l280, host)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    l281 = l6;
                                    l282 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 29usize, l281, l282, host)?;
                                    l6 = s_i64_0;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                }
            }
            l283 = l7;
            l284 = l18;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l283, l284, host)?;
            l285 = l9;
            l286 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l285, l286, host)?;
            l9 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l287 = l5;
    l288 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l7, host)?;
    l289 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l290 = s_i32_0;
    ops::i32_store(vm, 0, l290, 0u32, l287)?;
    ops::i32_store8(vm, 0, l290, 4u32, l288)?;
    ops::i32_store(vm, 0, l290, 8u32, l289)?;
    l291 = l290;
    return Ok(l291);
    }

    #[inline(never)]
    pub fn f_467ce8c1f706_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    l6 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    l8 = l7;
    let __t0 = l2;
    let __t1 = l3;
    let __t2 = l4;
    let __t3 = l6;
    let __t4 = l8;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_467ce8c1f706(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_467ce8c1f706_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_99f15ca185a0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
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
    let mut l73: i64 = 0i64;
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
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = l3;
    l5 = 2228224i64;
    l6 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l8, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l9 = l3;
            l10 = 3342335i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l13, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l0;
            l15 = 1i32;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l14)?;
            ops::i32_store8(vm, 0, l19, 4u32, l15)?;
            ops::i32_store8(vm, 0, l19, 5u32, l16)?;
            ops::i32_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    l21 = l0;
    l22 = 1i32;
    l23 = 1114698i64;
    l24 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    l27 = 1i32;
    l28 = l1;
    l29 = 0i32;
    l30 = 1114112i64;
    l31 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i64_store(vm, 0, l32, 0u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l21, l22, l26, l27, l28, l29, l33, host)?;
    l34 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l36 = l35;
            l37 = 0i32;
            l38 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l34, 12u32)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l36)?;
            ops::i32_store8(vm, 0, l40, 4u32, l37)?;
            ops::i32_store8(vm, 0, l40, 5u32, l38)?;
            ops::i32_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            return Ok(l41);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
    l44 = s_i32_0;
    l45 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l45, l44) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l43, ops::i32_mul(l45, 4i32)), 0u32)?;
            l46 = s_i32_0;
            'blk_6: {
                s_i32_0 = ops::i32_load(vm, 0, l46, 12u32)?;
                l47 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l47, host)?;
                l48 = s_i32_0;
                l49 = l48;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l49, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        l50 = l35;
                        l51 = l48;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l50, l51, host)?;
                        l52 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                        l35 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                        l53 = s_i32_0;
                        l54 = 2i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l53, l54, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l55 = l35;
                                l56 = 0i32;
                                l57 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                                l58 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l59 = s_i32_0;
                                ops::i32_store(vm, 0, l59, 0u32, l55)?;
                                ops::i32_store8(vm, 0, l59, 4u32, l56)?;
                                ops::i32_store8(vm, 0, l59, 5u32, l57)?;
                                ops::i32_store(vm, 0, l59, 8u32, l58)?;
                                l60 = l59;
                                return Ok(l60);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                        l61 = s_i32_0;
                        l62 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l61, l62, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                                l63 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l63, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l64 = l35;
                                l65 = 1i32;
                                l66 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l67 = s_i32_0;
                                ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                                ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                                l68 = l67;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l69 = s_i32_0;
                                ops::i32_store(vm, 0, l69, 0u32, l64)?;
                                ops::i32_store8(vm, 0, l69, 4u32, l65)?;
                                ops::i32_store8(vm, 0, l69, 5u32, l66)?;
                                ops::i32_store(vm, 0, l69, 8u32, l68)?;
                                l70 = l69;
                                return Ok(l70);
                            } else {
                            }
                        }
                        l71 = l35;
                        s_i32_0 = ops::i32_load(vm, 0, l46, 12u32)?;
                        l72 = s_i32_0;
                        l73 = 1114684i64;
                        l74 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l75 = s_i32_0;
                        ops::i64_store(vm, 0, l75, 0u32, l73)?;
                        ops::i64_store(vm, 0, l75, 8u32, l74)?;
                        l76 = l75;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l71, l72, l76, host)?;
                        l77 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
                        l35 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                        'blk_11: {
                            if s_i32_0 != 0 {
                                l78 = l35;
                                l79 = 0i32;
                                l80 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l77, 12u32)?;
                                l81 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l82 = s_i32_0;
                                ops::i32_store(vm, 0, l82, 0u32, l78)?;
                                ops::i32_store8(vm, 0, l82, 4u32, l79)?;
                                ops::i32_store8(vm, 0, l82, 5u32, l80)?;
                                ops::i32_store(vm, 0, l82, 8u32, l81)?;
                                l83 = l82;
                                return Ok(l83);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                        l84 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
                        l85 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
                        l86 = s_i32_0;
                        l87 = 0i32;
                        'blk_12: {
                            'blk_13: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l87, l86) != 0 {
                                    break 'blk_12;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l85, ops::i32_mul(l87, 4i32)), 0u32)?;
                                l88 = s_i32_0;
                                'blk_14: {
                                    s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
                                    l89 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l89, host)?;
                                    l90 = s_i32_0;
                                    l91 = l90;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l91, host)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            l92 = l35;
                                            l93 = l90;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l92, l93, host)?;
                                            l94 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
                                            l35 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
                                            l95 = s_i32_0;
                                            l96 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l95, l96, host)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    l97 = l35;
                                                    l98 = 0i32;
                                                    l99 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                                                    l100 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l101 = s_i32_0;
                                                    ops::i32_store(vm, 0, l101, 0u32, l97)?;
                                                    ops::i32_store8(vm, 0, l101, 4u32, l98)?;
                                                    ops::i32_store8(vm, 0, l101, 5u32, l99)?;
                                                    ops::i32_store(vm, 0, l101, 8u32, l100)?;
                                                    l102 = l101;
                                                    return Ok(l102);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
                                            l103 = s_i32_0;
                                            l104 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l103, l104, host)?;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                                                    l105 = s_i32_0;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 12usize, l105, host)?;
                                                    l106 = s_i64_0;
                                                    l107 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l106, l107, host)?;
                                                    'blk_18: {
                                                        if s_i32_0 != 0 {
                                                            l108 = l105;
                                                            l109 = 0i64;
                                                            l110 = 1114112i64;
                                                            l111 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l112 = s_i32_0;
                                                            ops::i64_store(vm, 0, l112, 0u32, l110)?;
                                                            ops::i64_store(vm, 0, l112, 8u32, l111)?;
                                                            l113 = l112;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l108, l109, l113, host)?;
                                                            l114 = s_i32_0;
                                                            l115 = 1114372i64;
                                                            l116 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l117 = s_i32_0;
                                                            ops::i64_store(vm, 0, l117, 0u32, l115)?;
                                                            ops::i64_store(vm, 0, l117, 8u32, l116)?;
                                                            l118 = l117;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l114, l118, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            l119 = l105;
                                                            l120 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l119, l120, host)?;
                                                            l121 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                                                            l122 = s_i32_0;
                                                            l123 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l122, l123, host)?;
                                                            'blk_20: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
                                                                    l124 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                                                                    l105 = s_i32_0;
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l121, 8u32)?;
                                                                    l125 = s_i32_0;
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                    l126 = l105;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l126, host)?;
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            l127 = l35;
                                                            l128 = 1i32;
                                                            l129 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l130 = s_i32_0;
                                                            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                                                            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                                                            l131 = l130;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l132 = s_i32_0;
                                                            ops::i32_store(vm, 0, l132, 0u32, l127)?;
                                                            ops::i32_store8(vm, 0, l132, 4u32, l128)?;
                                                            ops::i32_store8(vm, 0, l132, 5u32, l129)?;
                                                            ops::i32_store(vm, 0, l132, 8u32, l131)?;
                                                            l133 = l132;
                                                            return Ok(l133);
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l87 = ops::i32_add(l87, 1i32);
                                continue 'blk_13;
                                break 'blk_13;
                            }
                        }
                    } else {
                    }
                }
            }
            l45 = ops::i32_add(l45, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l134 = l35;
    l135 = 1i32;
    l136 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l137 = s_i32_0;
    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
    ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
    l138 = l137;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l139 = s_i32_0;
    ops::i32_store(vm, 0, l139, 0u32, l134)?;
    ops::i32_store8(vm, 0, l139, 4u32, l135)?;
    ops::i32_store8(vm, 0, l139, 5u32, l136)?;
    ops::i32_store(vm, 0, l139, 8u32, l138)?;
    l140 = l139;
    return Ok(l140);
    }

    #[inline(never)]
    pub fn f_0fccedf63951(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 1114696i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    l7 = l1;
    l8 = 1114682i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l2, l6, l7, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l14 = l12;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 5u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l15 = l12;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1114723i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    l20 = 1114683i64;
    l21 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    l23 = l22;
    l24 = 1114726i64;
    l25 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l28, 16u32, l19)?;
    ops::i32_store(vm, 0, l28, 20u32, l23)?;
    ops::i32_store(vm, 0, l28, 24u32, l27)?;
    l29 = l28;
    l30 = l29;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    l32 = s_i32_0;
    l33 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l33, l32) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
            l34 = s_i32_0;
            'blk_5: {
                l35 = l13;
                l36 = l1;
                l37 = l34;
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l35, l36, l37, host)?;
                l38 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                l13 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l39 = l13;
                        l40 = 0i32;
                        l41 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l38, 12u32)?;
                        l42 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l43 = s_i32_0;
                        ops::i32_store(vm, 0, l43, 0u32, l39)?;
                        ops::i32_store8(vm, 0, l43, 4u32, l40)?;
                        ops::i32_store8(vm, 0, l43, 5u32, l41)?;
                        ops::i32_store(vm, 0, l43, 8u32, l42)?;
                        l44 = l43;
                        return Ok(l44);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                l46 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                l47 = s_i32_0;
                l48 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l48, l47) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l46, ops::i32_mul(l48, 4i32)), 0u32)?;
                        l49 = s_i32_0;
                        'blk_9: {
                            l50 = l13;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                            l51 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l50, l51, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                            l13 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l53 = l52;
                                    return Ok(l53);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 5u32)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l54 = l52;
                                    return Ok(l54);
                                } else {
                                }
                            }
                        }
                        l48 = ops::i32_add(l48, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l33 = ops::i32_add(l33, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l55 = l13;
    l56 = 1i32;
    l57 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l58 = s_i32_0;
    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
    l59 = l58;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, l55)?;
    ops::i32_store8(vm, 0, l60, 4u32, l56)?;
    ops::i32_store8(vm, 0, l60, 5u32, l57)?;
    ops::i32_store(vm, 0, l60, 8u32, l59)?;
    l61 = l60;
    return Ok(l61);
    }

    #[inline(never)]
    pub fn f_1fa8bd227afc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 1114696i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    l7 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
    l8 = s_i32_0;
    l9 = 1114682i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    let __t0 = l2;
    let __t1 = l6;
    let __t2 = l8;
    let __t3 = l12;
    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3);
    }

    #[inline(never)]
    pub fn f_1fa8bd227afc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1fa8bd227afc_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8a3041a5c7b9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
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
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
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
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l1, host)?;
    l5 = s_i32_0;
    l6 = l5;
    l7 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l7, host)?;
    l8 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l9 = l8;
            l10 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l11 = l8;
            l12 = l11;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l14 = 1i32;
                    l15 = l5;
                    l16 = l11;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, l16, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l14)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i32;
                    l20 = 0i64;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = 0i64;
                    l25 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    l28 = 0i64;
                    l29 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    l32 = 0i64;
                    l33 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    l35 = l34;
                    l36 = 0i32;
                    l37 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, l23)?;
                    ops::i32_store(vm, 0, l40, 4u32, l27)?;
                    ops::i32_store(vm, 0, l40, 8u32, l31)?;
                    ops::i32_store(vm, 0, l40, 12u32, l35)?;
                    ops::i32_store8(vm, 0, l40, 16u32, l36)?;
                    ops::i32_store8(vm, 0, l40, 17u32, l37)?;
                    ops::i32_store(vm, 0, l40, 20u32, l39)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l19)?;
                    ops::i32_store(vm, 0, l42, 4u32, l41)?;
                    s_i32_0 = l42;
                }
            }
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                    l44 = s_i32_0;
                    s_i32_0 = l44;
                } else {
                    break 'blk_2;
                }
            }
            l45 = s_i32_0;
            l46 = l8;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    l47 = l46;
                    l48 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l47, l48, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_6;
                    }
                    l49 = l46;
                    l50 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l49, l50, host)?;
                    l51 = s_i64_0;
                    l52 = l51;
                    l53 = l52;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
                    l54 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l53, l54, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l55 = 1i32;
                            l56 = l5;
                            l57 = l52;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l56, l57, host)?;
                            l58 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store8(vm, 0, l59, 0u32, l55)?;
                            ops::i32_store(vm, 0, l59, 4u32, l58)?;
                            s_i32_0 = l59;
                        } else {
                            l60 = 0i32;
                            l61 = 0i64;
                            l62 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l63 = s_i32_0;
                            ops::i64_store(vm, 0, l63, 0u32, l61)?;
                            ops::i64_store(vm, 0, l63, 8u32, l62)?;
                            l64 = l63;
                            l65 = 0i64;
                            l66 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l67 = s_i32_0;
                            ops::i64_store(vm, 0, l67, 0u32, l65)?;
                            ops::i64_store(vm, 0, l67, 8u32, l66)?;
                            l68 = l67;
                            l69 = 0i64;
                            l70 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l71 = s_i32_0;
                            ops::i64_store(vm, 0, l71, 0u32, l69)?;
                            ops::i64_store(vm, 0, l71, 8u32, l70)?;
                            l72 = l71;
                            l73 = 0i64;
                            l74 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l75 = s_i32_0;
                            ops::i64_store(vm, 0, l75, 0u32, l73)?;
                            ops::i64_store(vm, 0, l75, 8u32, l74)?;
                            l76 = l75;
                            l77 = 0i32;
                            l78 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l79 = s_i32_0;
                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                            l80 = l79;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, l64)?;
                            ops::i32_store(vm, 0, l81, 4u32, l68)?;
                            ops::i32_store(vm, 0, l81, 8u32, l72)?;
                            ops::i32_store(vm, 0, l81, 12u32, l76)?;
                            ops::i32_store8(vm, 0, l81, 16u32, l77)?;
                            ops::i32_store8(vm, 0, l81, 17u32, l78)?;
                            ops::i32_store(vm, 0, l81, 20u32, l80)?;
                            l82 = l81;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store8(vm, 0, l83, 0u32, l60)?;
                            ops::i32_store(vm, 0, l83, 4u32, l82)?;
                            s_i32_0 = l83;
                        }
                    }
                    l84 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
                            l85 = s_i32_0;
                            s_i32_0 = l85;
                        } else {
                            break 'blk_6;
                        }
                    }
                    l86 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 16u32)?;
                    l87 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 16u32)?;
                    l88 = s_i32_0;
                    'blk_10: {
                        if l87 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l88, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l89 = l87;
                            l90 = l88;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l89, l90, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                                    l91 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                                    l92 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l91, l92, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l93 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l93, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                    l94 = l46;
                    l95 = l86;
                    l96 = l94;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
                    l97 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l96, l97, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l98 = l5;
                            l99 = l94;
                            l100 = l95;
                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 14usize, l98, l99, l100, host)?;
                            l101 = 1i32;
                            l102 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                            l103 = s_i32_0;
                            ops::i32_store8(vm, 0, l103, 0u32, l101)?;
                            ops::i32_store8(vm, 0, l103, 1u32, l102)?;
                            s_i32_0 = l103;
                        } else {
                            l104 = 0i32;
                            l105 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store8(vm, 0, l106, 0u32, l104)?;
                            ops::i32_store8(vm, 0, l106, 1u32, l105)?;
                            s_i32_0 = l106;
                        }
                    }
                    l107 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l107, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 1u32)?;
                            l108 = s_i32_0;
                            break 'blk_6;
                        }
                    }
                    l46 = l51;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l109 = l46;
            l110 = l45;
            l111 = l109;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
            l112 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l111, l112, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l113 = l5;
                    l114 = l109;
                    l115 = l110;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 14usize, l113, l114, l115, host)?;
                    l116 = 1i32;
                    l117 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store8(vm, 0, l118, 0u32, l116)?;
                    ops::i32_store8(vm, 0, l118, 1u32, l117)?;
                    s_i32_0 = l118;
                } else {
                    l119 = 0i32;
                    l120 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                    l121 = s_i32_0;
                    ops::i32_store8(vm, 0, l121, 0u32, l119)?;
                    ops::i32_store8(vm, 0, l121, 1u32, l120)?;
                    s_i32_0 = l121;
                }
            }
            l122 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 1u32)?;
                    l123 = s_i32_0;
                    break 'blk_2;
                }
            }
            l124 = l8;
            l125 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l124, l125, host)?;
            l8 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l5, host)?;
    l126 = s_i32_0;
    return Ok(l126);
    }

    #[inline(never)]
    pub fn f_01db0c65f4ee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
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
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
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
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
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
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 1i32;
    l3 = 1114696i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    l7 = 0i32;
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    l12 = 1i32;
    l13 = 1114707i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l1, l2, l6, l7, l11, l12, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l19 = l18;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l19)?;
            ops::i32_store8(vm, 0, l24, 4u32, l20)?;
            ops::i32_store(vm, 0, l24, 8u32, l22)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l27 = l28;
    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    l31 = s_i32_0;
    l32 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l32, l31) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
            l33 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                l34 = s_i32_0;
                l35 = l34;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l35, host)?;
                l36 = s_i32_0;
                l37 = l27;
                l38 = l36;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l37, l38, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l39 = l27;
                l40 = l36;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l39, l40, host)?;
                l27 = s_i32_0;
                l41 = l18;
                l42 = l36;
                l43 = 1114392i64;
                l44 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l45 = s_i32_0;
                ops::i64_store(vm, 0, l45, 0u32, l43)?;
                ops::i64_store(vm, 0, l45, 8u32, l44)?;
                l46 = l45;
                l47 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l41, l42, l46, l47, host)?;
                l48 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l49 = l18;
                        l50 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l51 = s_i32_0;
                        ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                        ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                        l52 = l51;
                        s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                        l53 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l54 = s_i32_0;
                        ops::i32_store(vm, 0, l54, 0u32, l49)?;
                        ops::i32_store8(vm, 0, l54, 4u32, l50)?;
                        ops::i32_store(vm, 0, l54, 8u32, l52)?;
                        ops::i32_store(vm, 0, l54, 12u32, l53)?;
                        l55 = l54;
                        return Ok(l55);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l48, 5u32)?;
                l56 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l56, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        l57 = l18;
                        l58 = l34;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l57, l58, host)?;
                        l59 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                        l18 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l60 = l18;
                                l61 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l62 = s_i32_0;
                                ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                                ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                                l63 = l62;
                                s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
                                l64 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l65 = s_i32_0;
                                ops::i32_store(vm, 0, l65, 0u32, l60)?;
                                ops::i32_store8(vm, 0, l65, 4u32, l61)?;
                                ops::i32_store(vm, 0, l65, 8u32, l63)?;
                                ops::i32_store(vm, 0, l65, 12u32, l64)?;
                                l66 = l65;
                                return Ok(l66);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l59, 5u32)?;
                        l56 = s_i32_0;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l56, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l67 = l18;
                l68 = 1i32;
                l69 = 1114722i64;
                l70 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l71 = s_i32_0;
                ops::i64_store(vm, 0, l71, 0u32, l69)?;
                ops::i64_store(vm, 0, l71, 8u32, l70)?;
                l72 = l71;
                l73 = 1i32;
                s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                l74 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l74, host)?;
                l75 = s_i32_0;
                l76 = 0i32;
                l77 = 1114112i64;
                l78 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l79 = s_i32_0;
                ops::i64_store(vm, 0, l79, 0u32, l77)?;
                ops::i64_store(vm, 0, l79, 8u32, l78)?;
                l80 = l79;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l67, l68, l72, l73, l75, l76, l80, host)?;
                l81 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l81, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        l82 = l18;
                        l83 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l84 = s_i32_0;
                        vm.deduct_1(host)?;
                        ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                        ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                        l85 = l84;
                        s_i32_0 = ops::i32_load(vm, 0, l81, 12u32)?;
                        l86 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l87 = s_i32_0;
                        ops::i32_store(vm, 0, l87, 0u32, l82)?;
                        ops::i32_store8(vm, 0, l87, 4u32, l83)?;
                        ops::i32_store(vm, 0, l87, 8u32, l85)?;
                        ops::i32_store(vm, 0, l87, 12u32, l86)?;
                        l88 = l87;
                        return Ok(l88);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, s_i32_0, host)?;
                l89 = s_i64_0;
                l90 = 0i64;
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l89, l90, host)?;
                'blk_11: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
                l91 = s_i32_0;
                l92 = 0i64;
                l93 = l92;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l91, host)?;
                l94 = s_i64_0;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l93, l94, host)?;
                'blk_12: {
                    if s_i32_0 != 0 {
                        l95 = 1i32;
                        l96 = l91;
                        l97 = l92;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l96, l97, host)?;
                        l98 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l99 = s_i32_0;
                        ops::i32_store8(vm, 0, l99, 0u32, l95)?;
                        ops::i32_store(vm, 0, l99, 4u32, l98)?;
                        s_i32_0 = l99;
                    } else {
                        l100 = 0i32;
                        l101 = 0i64;
                        l102 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l103 = s_i32_0;
                        ops::i64_store(vm, 0, l103, 0u32, l101)?;
                        ops::i64_store(vm, 0, l103, 8u32, l102)?;
                        l104 = l103;
                        l105 = 0i64;
                        l106 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l107 = s_i32_0;
                        ops::i64_store(vm, 0, l107, 0u32, l105)?;
                        ops::i64_store(vm, 0, l107, 8u32, l106)?;
                        l108 = l107;
                        l109 = 0i64;
                        l110 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l111 = s_i32_0;
                        ops::i64_store(vm, 0, l111, 0u32, l109)?;
                        ops::i64_store(vm, 0, l111, 8u32, l110)?;
                        l112 = l111;
                        l113 = 0i64;
                        l114 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l115 = s_i32_0;
                        ops::i64_store(vm, 0, l115, 0u32, l113)?;
                        ops::i64_store(vm, 0, l115, 8u32, l114)?;
                        l116 = l115;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l117 = s_i32_0;
                        ops::i32_store(vm, 0, l117, 0u32, l104)?;
                        ops::i32_store(vm, 0, l117, 4u32, l108)?;
                        ops::i32_store(vm, 0, l117, 8u32, l112)?;
                        ops::i32_store(vm, 0, l117, 12u32, l116)?;
                        l118 = l117;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l119 = s_i32_0;
                        ops::i32_store8(vm, 0, l119, 0u32, l100)?;
                        ops::i32_store(vm, 0, l119, 4u32, l118)?;
                        s_i32_0 = l119;
                    }
                }
                l120 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l120, 0u32)?;
                'blk_13: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
                        l121 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l121, 12u32)?;
                    } else {
                        break 'blk_4;
                    }
                }
                l122 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l122, host)?;
                l123 = s_i32_0;
                l124 = l123;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l124, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_14: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l125 = l18;
                l126 = l123;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l125, l126, host)?;
                l127 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l127, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l127, 4u32)?;
                l128 = s_i32_0;
                l129 = 2i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l128, l129, host)?;
                'blk_15: {
                    if s_i32_0 != 0 {
                        l130 = l18;
                        l131 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l132 = s_i32_0;
                        ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
                        ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
                        l133 = l132;
                        s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
                        l134 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l135 = s_i32_0;
                        ops::i32_store(vm, 0, l135, 0u32, l130)?;
                        ops::i32_store8(vm, 0, l135, 4u32, l131)?;
                        ops::i32_store(vm, 0, l135, 8u32, l133)?;
                        ops::i32_store(vm, 0, l135, 12u32, l134)?;
                        l136 = l135;
                        return Ok(l136);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l127, 4u32)?;
                l137 = s_i32_0;
                l138 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l137, l138, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
                l139 = s_i32_0;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l139, host)?;
                l140 = s_i64_0;
                l141 = 3i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l140, l141, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l142 = l139;
                        l143 = 0i64;
                        l144 = 1114112i64;
                        l145 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l146 = s_i32_0;
                        ops::i64_store(vm, 0, l146, 0u32, l144)?;
                        ops::i64_store(vm, 0, l146, 8u32, l145)?;
                        l147 = l146;
                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l142, l143, l147, host)?;
                        l148 = s_i32_0;
                        l149 = 1114414i64;
                        l150 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l151 = s_i32_0;
                        ops::i64_store(vm, 0, l151, 0u32, l149)?;
                        ops::i64_store(vm, 0, l151, 8u32, l150)?;
                        l152 = l151;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l148, l152, host)?;
                        vm.deduct_1(host)?;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                    }
                }
                'blk_18: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l153 = l139;
                l154 = 1i64;
                l155 = 1114112i64;
                l156 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l157 = s_i32_0;
                ops::i64_store(vm, 0, l157, 0u32, l155)?;
                ops::i64_store(vm, 0, l157, 8u32, l156)?;
                l158 = l157;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l153, l154, l158, host)?;
                l159 = s_i32_0;
                l160 = l139;
                l161 = 2i64;
                l162 = 1114112i64;
                l163 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l164 = s_i32_0;
                ops::i64_store(vm, 0, l164, 0u32, l162)?;
                vm.deduct_1(host)?;
                ops::i64_store(vm, 0, l164, 8u32, l163)?;
                l165 = l164;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l160, l161, l165, host)?;
                l166 = s_i32_0;
                l167 = l18;
                l168 = l34;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l167, l168, host)?;
                l169 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l169, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l169, 4u32)?;
                l170 = s_i32_0;
                l171 = 2i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l170, l171, host)?;
                'blk_19: {
                    if s_i32_0 != 0 {
                        l172 = l18;
                        l173 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l174 = s_i32_0;
                        ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                        ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                        l175 = l174;
                        s_i32_0 = ops::i32_load(vm, 0, l169, 8u32)?;
                        l176 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l177 = s_i32_0;
                        ops::i32_store(vm, 0, l177, 0u32, l172)?;
                        ops::i32_store8(vm, 0, l177, 4u32, l173)?;
                        ops::i32_store(vm, 0, l177, 8u32, l175)?;
                        ops::i32_store(vm, 0, l177, 12u32, l176)?;
                        l178 = l177;
                        return Ok(l178);
                    } else {
                    }
                }
                l179 = 0i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l181 = s_i32_0;
                ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
                ops::i32_store(vm, 0, l181, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l181, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
                l180 = l181;
                l182 = 0i32;
                s_i32_0 = ops::i32_load8_u(vm, 0, l169, 4u32)?;
                l183 = s_i32_0;
                l184 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l183, l184, host)?;
                'blk_20: {
                    if s_i32_0 != 0 {
                        l179 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l169, 8u32)?;
                        l180 = s_i32_0;
                        l182 = 1i32;
                    } else {
                        l185 = l18;
                        l186 = l34;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l185, l186, host)?;
                        l187 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l187, 0u32)?;
                        l18 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l187, 4u32)?;
                        l188 = s_i32_0;
                        l189 = 2i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l188, l189, host)?;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                l190 = l18;
                                l191 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l192 = s_i32_0;
                                ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                                ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                                l193 = l192;
                                s_i32_0 = ops::i32_load(vm, 0, l187, 8u32)?;
                                l194 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l195 = s_i32_0;
                                ops::i32_store(vm, 0, l195, 0u32, l190)?;
                                ops::i32_store8(vm, 0, l195, 4u32, l191)?;
                                ops::i32_store(vm, 0, l195, 8u32, l193)?;
                                ops::i32_store(vm, 0, l195, 12u32, l194)?;
                                l196 = l195;
                                return Ok(l196);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l187, 4u32)?;
                        l197 = s_i32_0;
                        l198 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l197, l198, host)?;
                        'blk_22: {
                            if s_i32_0 != 0 {
                                l179 = 1i32;
                                s_i32_0 = ops::i32_load(vm, 0, l187, 8u32)?;
                                l180 = s_i32_0;
                                l182 = 1i32;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l182, host)?;
                'blk_23: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l199 = l18;
                l200 = l34;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l199, l200, host)?;
                l201 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l201, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l201, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_24: {
                    if s_i32_0 != 0 {
                        l202 = l18;
                        l203 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l204 = s_i32_0;
                        ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
                        ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
                        l205 = l204;
                        s_i32_0 = ops::i32_load(vm, 0, l201, 8u32)?;
                        l206 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l207 = s_i32_0;
                        ops::i32_store(vm, 0, l207, 0u32, l202)?;
                        ops::i32_store8(vm, 0, l207, 4u32, l203)?;
                        ops::i32_store(vm, 0, l207, 8u32, l205)?;
                        ops::i32_store(vm, 0, l207, 12u32, l206)?;
                        l208 = l207;
                        return Ok(l208);
                    } else {
                    }
                }
                l209 = l26;
                l210 = l34;
                vm.deduct_1(host)?;
                l211 = l36;
                l212 = l159;
                l213 = l166;
                s_i32_0 = ops::i32_load8_u(vm, 0, l201, 5u32)?;
                l214 = s_i32_0;
                l215 = l179;
                l216 = l180;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                l217 = s_i32_0;
                ops::i32_store(vm, 0, l217, 0u32, l210)?;
                ops::i32_store(vm, 0, l217, 4u32, l211)?;
                ops::i32_store(vm, 0, l217, 8u32, l212)?;
                ops::i32_store(vm, 0, l217, 12u32, l213)?;
                ops::i32_store8(vm, 0, l217, 16u32, l214)?;
                ops::i32_store8(vm, 0, l217, 17u32, l215)?;
                ops::i32_store(vm, 0, l217, 20u32, l216)?;
                l218 = l217;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l209, l218, host)?;
            }
            l32 = ops::i32_add(l32, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l219 = l18;
    l220 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l26, host)?;
    l221 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 27usize, l221, host)?;
    l222 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l223 = s_i32_0;
    ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
    ops::i32_store(vm, 0, l223, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l223, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
    l224 = l223;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l225 = s_i32_0;
    ops::i32_store(vm, 0, l225, 0u32, l219)?;
    ops::i32_store8(vm, 0, l225, 4u32, l220)?;
    ops::i32_store(vm, 0, l225, 8u32, l222)?;
    ops::i32_store(vm, 0, l225, 12u32, l224)?;
    l226 = l225;
    return Ok(l226);
    }

    #[inline(never)]
    pub fn f_6b51006bc7f5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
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
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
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
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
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
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i64 = 0i64;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i64 = 0i64;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i64 = 0i64;
    let mut l222: i64 = 0i64;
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
    let mut l265: i64 = 0i64;
    let mut l266: i32 = 0i32;
    let mut l267: i64 = 0i64;
    let mut l268: i64 = 0i64;
    let mut l269: i64 = 0i64;
    let mut l270: i64 = 0i64;
    let mut l271: i64 = 0i64;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l4 = s_i64_0;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l6)?;
            ops::i32_store8(vm, 0, l12, 4u32, l7)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    l14 = l0;
    l15 = l14;
    l16 = l2;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l18 = l14;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l18)?;
            ops::i32_store8(vm, 0, l23, 4u32, l19)?;
            ops::i32_store(vm, 0, l23, 8u32, l21)?;
            ops::i32_store(vm, 0, l23, 12u32, l22)?;
            l24 = l23;
            return Ok(l24);
        } else {
        }
    }
    l25 = l14;
    l26 = l3;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l25, l26, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l28 = l14;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = ops::i32_load(vm, 0, l27, 12u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l28)?;
            ops::i32_store8(vm, 0, l33, 4u32, l29)?;
            ops::i32_store(vm, 0, l33, 8u32, l31)?;
            ops::i32_store(vm, 0, l33, 12u32, l32)?;
            l34 = l33;
            return Ok(l34);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
    l35 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l36 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l38 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    l39 = l40;
    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
    l43 = s_i32_0;
    l44 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l44, l43) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l42, ops::i32_mul(l44, 4i32)), 0u32)?;
            l45 = s_i32_0;
            'blk_6: {
                l46 = l36;
                l47 = l45;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l46, l47, host)?;
                l48 = l37;
                l49 = -1i64;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l48, l49, host)?;
                l50 = l38;
                l51 = -1i64;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l50, l51, host)?;
                l52 = l39;
                l53 = l45;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l52, l53, host)?;
                l39 = s_i32_0;
            }
            l44 = ops::i32_add(l44, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l54 = 0i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            l55 = l54;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l36, host)?;
            l56 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l55, l56, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_7;
            }
            l57 = l54;
            l58 = l57;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l36, host)?;
            l59 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l58, l59, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l60 = 1i32;
                    l61 = l36;
                    l62 = l57;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l61, l62, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store8(vm, 0, l64, 0u32, l60)?;
                    ops::i32_store(vm, 0, l64, 4u32, l63)?;
                    s_i32_0 = l64;
                } else {
                    l65 = 0i32;
                    l66 = 0i64;
                    l67 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store8(vm, 0, l70, 0u32, l65)?;
                    ops::i32_store(vm, 0, l70, 4u32, l69)?;
                    s_i32_0 = l70;
                }
            }
            l71 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
                    l72 = s_i32_0;
                    s_i32_0 = l72;
                } else {
                    break 'blk_7;
                }
            }
            l73 = s_i32_0;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
            l74 = s_i64_0;
            l75 = 0i64;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    l76 = l75;
                    l77 = l74;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l76, l77, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_11;
                    }
                    l78 = l1;
                    l79 = l75;
                    l80 = l79;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l78, host)?;
                    l81 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l80, l81, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l82 = 1i32;
                            l83 = l78;
                            l84 = l79;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l83, l84, host)?;
                            l85 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l86 = s_i32_0;
                            ops::i32_store8(vm, 0, l86, 0u32, l82)?;
                            ops::i32_store(vm, 0, l86, 4u32, l85)?;
                            s_i32_0 = l86;
                        } else {
                            l87 = 0i32;
                            l88 = 0i64;
                            l89 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l90 = s_i32_0;
                            ops::i64_store(vm, 0, l90, 0u32, l88)?;
                            ops::i64_store(vm, 0, l90, 8u32, l89)?;
                            l91 = l90;
                            l92 = 0i64;
                            l93 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l94 = s_i32_0;
                            ops::i64_store(vm, 0, l94, 0u32, l92)?;
                            ops::i64_store(vm, 0, l94, 8u32, l93)?;
                            l95 = l94;
                            l96 = 0i64;
                            l97 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l98 = s_i32_0;
                            ops::i64_store(vm, 0, l98, 0u32, l96)?;
                            ops::i64_store(vm, 0, l98, 8u32, l97)?;
                            l99 = l98;
                            l100 = 0i64;
                            l101 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l102 = s_i32_0;
                            ops::i64_store(vm, 0, l102, 0u32, l100)?;
                            ops::i64_store(vm, 0, l102, 8u32, l101)?;
                            l103 = l102;
                            l104 = 0i32;
                            l105 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                            l107 = l106;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, l91)?;
                            ops::i32_store(vm, 0, l108, 4u32, l95)?;
                            ops::i32_store(vm, 0, l108, 8u32, l99)?;
                            ops::i32_store(vm, 0, l108, 12u32, l103)?;
                            ops::i32_store8(vm, 0, l108, 16u32, l104)?;
                            ops::i32_store8(vm, 0, l108, 17u32, l105)?;
                            ops::i32_store(vm, 0, l108, 20u32, l107)?;
                            l109 = l108;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store8(vm, 0, l110, 0u32, l87)?;
                            ops::i32_store(vm, 0, l110, 4u32, l109)?;
                            s_i32_0 = l110;
                        }
                    }
                    l111 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                            l112 = s_i32_0;
                            s_i32_0 = l112;
                        } else {
                            break 'blk_11;
                        }
                    }
                    l113 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l113, 8u32)?;
                    l114 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l114, host)?;
                    l115 = s_i32_0;
                    l116 = l73;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l115, l116, host)?;
                    l117 = s_i32_0;
                    'blk_15: {
                        if l117 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l113, 12u32)?;
                            l118 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l118, host)?;
                            l119 = s_i32_0;
                            l120 = l35;
                            l121 = l119;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l120, l121, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
                                    l122 = s_i32_0;
                                    l123 = l122;
                                    l124 = l113;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l123, l124, host)?;
                                    l125 = l54;
                                    'blk_17: {
                                        'blk_18: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(1i32) != 0 {
                                                break 'blk_17;
                                            }
                                            l126 = l125;
                                            l127 = l126;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l38, host)?;
                                            l128 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l127, l128, host)?;
                                            'blk_19: {
                                                if s_i32_0 != 0 {
                                                    l129 = 1i32;
                                                    l130 = l38;
                                                    l131 = l126;
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l130, l131, host)?;
                                                    l132 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l133 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l133, 0u32, l129)?;
                                                    ops::i64_store(vm, 0, l133, 8u32, l132)?;
                                                    s_i32_0 = l133;
                                                } else {
                                                    l134 = 0i32;
                                                    l135 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l136 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l136, 0u32, l134)?;
                                                    ops::i64_store(vm, 0, l136, 8u32, l135)?;
                                                    s_i32_0 = l136;
                                                }
                                            }
                                            l137 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l137, 0u32)?;
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = ops::i64_load(vm, 0, l137, 8u32)?;
                                                    l138 = s_i64_0;
                                                    s_i64_0 = l138;
                                                } else {
                                                    break 'blk_17;
                                                }
                                            }
                                            l139 = s_i64_0;
                                            l140 = l139;
                                            l141 = -1i64;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l140, l141, host)?;
                                            'blk_21: {
                                                if s_i32_0 != 0 {
                                                    break 'blk_17;
                                                } else {
                                                }
                                            }
                                            l142 = l1;
                                            l143 = l139;
                                            l144 = l143;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l142, host)?;
                                            l145 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l144, l145, host)?;
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    l146 = 1i32;
                                                    l147 = l142;
                                                    l148 = l143;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l147, l148, host)?;
                                                    l149 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l150 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l150, 0u32, l146)?;
                                                    ops::i32_store(vm, 0, l150, 4u32, l149)?;
                                                    s_i32_0 = l150;
                                                } else {
                                                    l151 = 0i32;
                                                    l152 = 0i64;
                                                    l153 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l154 = s_i32_0;
                                                    ops::i64_store(vm, 0, l154, 0u32, l152)?;
                                                    ops::i64_store(vm, 0, l154, 8u32, l153)?;
                                                    l155 = l154;
                                                    l156 = 0i64;
                                                    l157 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l158 = s_i32_0;
                                                    ops::i64_store(vm, 0, l158, 0u32, l156)?;
                                                    ops::i64_store(vm, 0, l158, 8u32, l157)?;
                                                    l159 = l158;
                                                    l160 = 0i64;
                                                    l161 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l162 = s_i32_0;
                                                    ops::i64_store(vm, 0, l162, 0u32, l160)?;
                                                    ops::i64_store(vm, 0, l162, 8u32, l161)?;
                                                    l163 = l162;
                                                    l164 = 0i64;
                                                    l165 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l166 = s_i32_0;
                                                    ops::i64_store(vm, 0, l166, 0u32, l164)?;
                                                    ops::i64_store(vm, 0, l166, 8u32, l165)?;
                                                    l167 = l166;
                                                    l168 = 0i32;
                                                    l169 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l170 = s_i32_0;
                                                    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                                                    ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                                                    l171 = l170;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                    l172 = s_i32_0;
                                                    ops::i32_store(vm, 0, l172, 0u32, l155)?;
                                                    ops::i32_store(vm, 0, l172, 4u32, l159)?;
                                                    ops::i32_store(vm, 0, l172, 8u32, l163)?;
                                                    ops::i32_store(vm, 0, l172, 12u32, l167)?;
                                                    ops::i32_store8(vm, 0, l172, 16u32, l168)?;
                                                    ops::i32_store8(vm, 0, l172, 17u32, l169)?;
                                                    ops::i32_store(vm, 0, l172, 20u32, l171)?;
                                                    l173 = l172;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l174 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l174, 0u32, l151)?;
                                                    ops::i32_store(vm, 0, l174, 4u32, l173)?;
                                                    s_i32_0 = l174;
                                                }
                                            }
                                            l175 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l175, 0u32)?;
                                            'blk_23: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l175, 4u32)?;
                                                    l176 = s_i32_0;
                                                    l177 = l122;
                                                    l178 = l176;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l177, l178, host)?;
                                                } else {
                                                    break 'blk_17;
                                                }
                                            }
                                            l179 = l125;
                                            l180 = l179;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l37, host)?;
                                            l181 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l180, l181, host)?;
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    l182 = 1i32;
                                                    l183 = l37;
                                                    l184 = l179;
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l183, l184, host)?;
                                                    l185 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l186 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l186, 0u32, l182)?;
                                                    ops::i64_store(vm, 0, l186, 8u32, l185)?;
                                                    s_i32_0 = l186;
                                                } else {
                                                    l187 = 0i32;
                                                    l188 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l189 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l189, 0u32, l187)?;
                                                    ops::i64_store(vm, 0, l189, 8u32, l188)?;
                                                    s_i32_0 = l189;
                                                }
                                            }
                                            l190 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l190, 0u32)?;
                                            'blk_25: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = ops::i64_load(vm, 0, l190, 8u32)?;
                                                    l191 = s_i64_0;
                                                    s_i64_0 = l191;
                                                } else {
                                                    break 'blk_17;
                                                }
                                            }
                                            l125 = s_i64_0;
                                            continue 'blk_18;
                                            break 'blk_18;
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l122, host)?;
                                    l192 = s_i32_0;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l192, host)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
                                    l193 = s_i32_0;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l192, host)?;
                                    l194 = s_i64_0;
                                    'blk_26: {
                                        'blk_27: loop {
                                            vm.deduct_1(host)?;
                                            l195 = l194;
                                            l196 = 0i64;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 20usize, l195, l196, host)?;
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_26;
                                            }
                                            l197 = l194;
                                            l198 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 21usize, l197, l198, host)?;
                                            l194 = s_i64_0;
                                            l199 = l192;
                                            l200 = l194;
                                            l201 = l200;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l199, host)?;
                                            l202 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l201, l202, host)?;
                                            'blk_28: {
                                                if s_i32_0 != 0 {
                                                    l203 = 1i32;
                                                    l204 = l199;
                                                    l205 = l200;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l204, l205, host)?;
                                                    l206 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l207 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l207, 0u32, l203)?;
                                                    ops::i32_store(vm, 0, l207, 4u32, l206)?;
                                                    s_i32_0 = l207;
                                                } else {
                                                    l208 = 0i32;
                                                    l209 = 0i64;
                                                    l210 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l211 = s_i32_0;
                                                    ops::i64_store(vm, 0, l211, 0u32, l209)?;
                                                    ops::i64_store(vm, 0, l211, 8u32, l210)?;
                                                    l212 = l211;
                                                    l213 = 0i64;
                                                    l214 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l215 = s_i32_0;
                                                    ops::i64_store(vm, 0, l215, 0u32, l213)?;
                                                    ops::i64_store(vm, 0, l215, 8u32, l214)?;
                                                    l216 = l215;
                                                    l217 = 0i64;
                                                    l218 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l219 = s_i32_0;
                                                    ops::i64_store(vm, 0, l219, 0u32, l217)?;
                                                    ops::i64_store(vm, 0, l219, 8u32, l218)?;
                                                    l220 = l219;
                                                    l221 = 0i64;
                                                    l222 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l223 = s_i32_0;
                                                    ops::i64_store(vm, 0, l223, 0u32, l221)?;
                                                    ops::i64_store(vm, 0, l223, 8u32, l222)?;
                                                    l224 = l223;
                                                    l225 = 0i32;
                                                    l226 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l227 = s_i32_0;
                                                    ops::i32_store(vm, 0, l227, 0u32, ops::i32_add(l227, 16i32))?;
                                                    ops::i32_store(vm, 0, l227, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l227, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l227, 12u32, 1i32)?;
                                                    l228 = l227;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                    l229 = s_i32_0;
                                                    ops::i32_store(vm, 0, l229, 0u32, l212)?;
                                                    ops::i32_store(vm, 0, l229, 4u32, l216)?;
                                                    ops::i32_store(vm, 0, l229, 8u32, l220)?;
                                                    ops::i32_store(vm, 0, l229, 12u32, l224)?;
                                                    ops::i32_store8(vm, 0, l229, 16u32, l225)?;
                                                    ops::i32_store8(vm, 0, l229, 17u32, l226)?;
                                                    ops::i32_store(vm, 0, l229, 20u32, l228)?;
                                                    l230 = l229;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l231 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l231, 0u32, l208)?;
                                                    ops::i32_store(vm, 0, l231, 4u32, l230)?;
                                                    s_i32_0 = l231;
                                                }
                                            }
                                            l232 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l232, 0u32)?;
                                            'blk_29: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l232, 4u32)?;
                                                    l233 = s_i32_0;
                                                    l234 = l193;
                                                    l235 = l233;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l234, l235, host)?;
                                                } else {
                                                }
                                            }
                                            continue 'blk_27;
                                            break 'blk_27;
                                        }
                                    }
                                    l236 = l14;
                                    l237 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l193, host)?;
                                    l238 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l239 = s_i32_0;
                                    ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
                                    ops::i32_store(vm, 0, l239, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l239, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
                                    l240 = l239;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l241 = s_i32_0;
                                    ops::i32_store(vm, 0, l241, 0u32, l236)?;
                                    ops::i32_store8(vm, 0, l241, 4u32, l237)?;
                                    ops::i32_store(vm, 0, l241, 8u32, l238)?;
                                    ops::i32_store(vm, 0, l241, 12u32, l240)?;
                                    l242 = l241;
                                    return Ok(l242);
                                } else {
                                }
                            }
                            l243 = l14;
                            s_i32_0 = ops::i32_load(vm, 0, l113, 12u32)?;
                            l244 = s_i32_0;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l243, l244, host)?;
                            l245 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l245, 0u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l245, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    l246 = l14;
                                    l247 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l248 = s_i32_0;
                                    ops::i32_store(vm, 0, l248, 0u32, ops::i32_add(l248, 16i32))?;
                                    ops::i32_store(vm, 0, l248, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l248, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l248, 12u32, 1i32)?;
                                    l249 = l248;
                                    s_i32_0 = ops::i32_load(vm, 0, l245, 12u32)?;
                                    l250 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l251 = s_i32_0;
                                    ops::i32_store(vm, 0, l251, 0u32, l246)?;
                                    ops::i32_store8(vm, 0, l251, 4u32, l247)?;
                                    ops::i32_store(vm, 0, l251, 8u32, l249)?;
                                    ops::i32_store(vm, 0, l251, 12u32, l250)?;
                                    l252 = l251;
                                    return Ok(l252);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l245, 8u32)?;
                            l253 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l253, 0u32)?;
                            l254 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l253, 4u32)?;
                            l255 = s_i32_0;
                            l256 = 0i32;
                            'blk_31: {
                                'blk_32: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l256, l255) != 0 {
                                        break 'blk_31;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l254, ops::i32_mul(l256, 4i32)), 0u32)?;
                                    l257 = s_i32_0;
                                    'blk_33: {
                                        l258 = l39;
                                        l259 = l257;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l258, l259, host)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                        'blk_34: {
                                            if s_i32_0 != 0 {
                                                l260 = l39;
                                                l261 = l257;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l260, l261, host)?;
                                                l39 = s_i32_0;
                                                l262 = l36;
                                                l263 = l257;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l262, l263, host)?;
                                                l264 = l37;
                                                l265 = l54;
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l264, l265, host)?;
                                                l266 = l38;
                                                l267 = l75;
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l266, l267, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l256 = ops::i32_add(l256, 1i32);
                                    continue 'blk_32;
                                    break 'blk_32;
                                }
                            }
                        } else {
                        }
                    }
                    l268 = l75;
                    l269 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 22usize, l268, l269, host)?;
                    l75 = s_i64_0;
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            l270 = l54;
            l271 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 22usize, l270, l271, host)?;
            l54 = s_i64_0;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l272 = l14;
    l273 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l274 = s_i32_0;
    ops::i32_store(vm, 0, l274, 0u32, ops::i32_add(l274, 16i32))?;
    ops::i32_store(vm, 0, l274, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l274, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l274, 12u32, 1i32)?;
    l275 = l274;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l276 = s_i32_0;
    ops::i32_store(vm, 0, l276, 0u32, ops::i32_add(l276, 16i32))?;
    ops::i32_store(vm, 0, l276, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l276, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l276, 12u32, 1i32)?;
    l277 = l276;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l278 = s_i32_0;
    ops::i32_store(vm, 0, l278, 0u32, l272)?;
    ops::i32_store8(vm, 0, l278, 4u32, l273)?;
    ops::i32_store(vm, 0, l278, 8u32, l275)?;
    ops::i32_store(vm, 0, l278, 12u32, l277)?;
    l279 = l278;
    return Ok(l279);
    }

    #[inline(never)]
    pub fn f_e7feccd8f898(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l1 = s_i32_0;
    l2 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l3 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l4 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l5 = l2;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l5, l6, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l7 = l1;
                    l8 = 47i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l8, host)?;
                } else {
                }
            }
            l9 = l0;
            l10 = l2;
            l11 = l10;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l9, host)?;
            l12 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l11, l12, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l13 = 1i32;
                    l14 = l9;
                    l15 = l10;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l14, l15, host)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l13)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    s_i32_0 = l17;
                } else {
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l18)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                }
            }
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                    l23 = s_i32_0;
                    l24 = l1;
                    l25 = l23;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l24, l25, host)?;
                } else {
                }
            }
            l26 = l2;
            l27 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, l27, host)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1, host)?;
    l28 = s_i32_0;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_6ca08229b082(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l3;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    l7 = l6;
                    l8 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_3;
                    }
                    l9 = l0;
                    l10 = l6;
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l9, l10, l11, host)?;
                    l12 = s_i32_0;
                    l13 = 47i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            break 'blk_3;
                        } else {
                        }
                    }
                    l14 = l6;
                    l15 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l14, l15, host)?;
                    l6 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l16 = l6;
            l17 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l16, l17, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l18 = l0;
                    l19 = l3;
                    l20 = l6;
                    l21 = l19;
                    l22 = l20;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l21, l22, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l23 = l20;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l18, host)?;
                            l24 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l23, l24, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l25 = 1i32;
                            l26 = l18;
                            l27 = l19;
                            l28 = l20;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l26, l27, l28, host)?;
                            l29 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                            l30 = s_i32_0;
                            ops::i32_store8(vm, 0, l30, 0u32, l25)?;
                            ops::i32_store(vm, 0, l30, 4u32, l29)?;
                            s_i32_0 = l30;
                        } else {
                            l31 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                            l33 = l32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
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
                            l37 = l2;
                            l38 = l36;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l37, l38, host)?;
                        } else {
                        }
                    }
                } else {
                }
            }
            l39 = l6;
            l40 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l39, l40, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l2, host)?;
    l41 = s_i32_0;
    return Ok(l41);
    }

    #[inline(never)]
    pub fn f_a0a65ba26e1c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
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
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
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
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i64 = 0i64;
    let mut l182: i64 = 0i64;
    let mut l183: i64 = 0i64;
    let mut l184: i64 = 0i64;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i64 = 0i64;
    let mut l193: i64 = 0i64;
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
    let mut l211: i64 = 0i64;
    let mut l212: i64 = 0i64;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i64 = 0i64;
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
    let mut l226: i32 = 0i32;
    let mut l227: i64 = 0i64;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i64 = 0i64;
    let mut l234: i64 = 0i64;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i64 = 0i64;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i64 = 0i64;
    let mut l246: i64 = 0i64;
    let mut l247: i64 = 0i64;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l4 = l0;
    l5 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l4, l5, host)?;
    l3 = s_i64_0;
    l6 = l3;
    l7 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, l7, host)?;
    l8 = s_i64_0;
    l9 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l10 = l0;
            l11 = l3;
            l12 = 1114112i64;
            l13 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l10, l11, l15, host)?;
            l16 = s_i32_0;
            l17 = 1114623i64;
            l18 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l16, l20, host)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l21 = l0;
                    l22 = l3;
                    l23 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l22, l23, host)?;
                    l24 = s_i64_0;
                    l25 = 1114112i64;
                    l26 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l21, l24, l28, host)?;
                    l29 = s_i32_0;
                    l30 = 2228453i64;
                    l31 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    l33 = l32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, l33, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            l37 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store8(vm, 0, l38, 0u32, l34)?;
            ops::i32_store(vm, 0, l38, 4u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    l40 = l0;
    l41 = l3;
    l42 = 2i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l41, l42, host)?;
    l43 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l40, l43, host)?;
    l3 = s_i64_0;
    l44 = l3;
    l45 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l44, l45, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l46 = l0;
            l47 = l3;
            l48 = 1114112i64;
            l49 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l46, l47, l51, host)?;
            l52 = s_i32_0;
            l53 = 1114422i64;
            l54 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i64_store(vm, 0, l55, 0u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l52, l56, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l57 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            l59 = l58;
            l60 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i32_store8(vm, 0, l61, 0u32, l57)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l61, 4u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            return Ok(l62);
        } else {
        }
    }
    l63 = l0;
    l64 = l3;
    l65 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l64, l65, host)?;
    l66 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l63, l66, host)?;
    l3 = s_i64_0;
    l67 = l3;
    l68 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l67, l68, host)?;
    l69 = s_i64_0;
    l70 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l69, l70, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l71 = l0;
            vm.deduct_1(host)?;
            l72 = l3;
            l73 = 1114112i64;
            l74 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i64_store(vm, 0, l75, 0u32, l73)?;
            ops::i64_store(vm, 0, l75, 8u32, l74)?;
            l76 = l75;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l71, l72, l76, host)?;
            l77 = s_i32_0;
            l78 = 1114628i64;
            l79 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i64_store(vm, 0, l80, 0u32, l78)?;
            ops::i64_store(vm, 0, l80, 8u32, l79)?;
            l81 = l80;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l77, l81, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l82 = l0;
                    l83 = l3;
                    l84 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l83, l84, host)?;
                    l85 = s_i64_0;
                    l86 = 1114112i64;
                    l87 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i64_store(vm, 0, l88, 0u32, l86)?;
                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                    l89 = l88;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l82, l85, l89, host)?;
                    l90 = s_i32_0;
                    l91 = 2228452i64;
                    l92 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i64_store(vm, 0, l93, 0u32, l91)?;
                    ops::i64_store(vm, 0, l93, 8u32, l92)?;
                    l94 = l93;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l90, l94, host)?;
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
            vm.deduct_1(host)?;
            l95 = l3;
            l96 = 2i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l95, l96, host)?;
            l3 = s_i64_0;
            l97 = l3;
            l98 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l97, l98, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l99 = l0;
                    l100 = l3;
                    l101 = 1114112i64;
                    l102 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i64_store(vm, 0, l103, 0u32, l101)?;
                    ops::i64_store(vm, 0, l103, 8u32, l102)?;
                    l104 = l103;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l99, l100, l104, host)?;
                    l105 = s_i32_0;
                    l106 = 1114625i64;
                    l107 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i64_store(vm, 0, l108, 0u32, l106)?;
                    ops::i64_store(vm, 0, l108, 8u32, l107)?;
                    l109 = l108;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l105, l109, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    l110 = l3;
                    l111 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l110, l111, host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 4i64, host)?;
    l112 = s_i32_0;
    l113 = 0i32;
    l114 = 0i32;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l113, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_11;
            }
            l115 = l0;
            l116 = l3;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l115, l116, host)?;
            l3 = s_i64_0;
            l117 = l3;
            l118 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l117, l118, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l114 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            l119 = l0;
            l120 = l3;
            l121 = 1114112i64;
            l122 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l123 = s_i32_0;
            ops::i64_store(vm, 0, l123, 0u32, l121)?;
            ops::i64_store(vm, 0, l123, 8u32, l122)?;
            l124 = l123;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l119, l120, l124, host)?;
            l125 = s_i32_0;
            l126 = l125;
            l127 = 1114423i64;
            l128 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l129 = s_i32_0;
            ops::i64_store(vm, 0, l129, 0u32, l127)?;
            ops::i64_store(vm, 0, l129, 8u32, l128)?;
            l130 = l129;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l126, l130, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l131 = l3;
                    l132 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l131, l132, host)?;
                    l3 = s_i64_0;
                    l113 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            l133 = l125;
            l134 = 1114625i64;
            l135 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l136 = s_i32_0;
            ops::i64_store(vm, 0, l136, 0u32, l134)?;
            ops::i64_store(vm, 0, l136, 8u32, l135)?;
            l137 = l136;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l133, l137, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l138 = l0;
                    l139 = l3;
                    l140 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l139, l140, host)?;
                    l141 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l138, l141, host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
            l142 = l3;
            l143 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l142, l143, host)?;
            l144 = s_i64_0;
            l145 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l144, l145, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l146 = l0;
                    l147 = l3;
                    l148 = 1114112i64;
                    l149 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l150 = s_i32_0;
                    ops::i64_store(vm, 0, l150, 0u32, l148)?;
                    ops::i64_store(vm, 0, l150, 8u32, l149)?;
                    l151 = l150;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l146, l147, l151, host)?;
                    l152 = s_i32_0;
                    l153 = 1114623i64;
                    l154 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l155 = s_i32_0;
                    ops::i64_store(vm, 0, l155, 0u32, l153)?;
                    ops::i64_store(vm, 0, l155, 8u32, l154)?;
                    l156 = l155;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l152, l156, host)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l157 = l0;
                            l158 = l3;
                            l159 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l158, l159, host)?;
                            l160 = s_i64_0;
                            l161 = 1114112i64;
                            l162 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l163 = s_i32_0;
                            ops::i64_store(vm, 0, l163, 0u32, l161)?;
                            ops::i64_store(vm, 0, l163, 8u32, l162)?;
                            l164 = l163;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l157, l160, l164, host)?;
                            l165 = s_i32_0;
                            l166 = 2228452i64;
                            l167 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l168 = s_i32_0;
                            ops::i64_store(vm, 0, l168, 0u32, l166)?;
                            ops::i64_store(vm, 0, l168, 8u32, l167)?;
                            l169 = l168;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l165, l169, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l114 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            l170 = l0;
            l171 = l3;
            l172 = 2i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l171, l172, host)?;
            l173 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l170, l173, host)?;
            l174 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l174, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l174, 4u32)?;
                    l175 = s_i32_0;
                    l176 = 1114376i64;
                    l177 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l178 = s_i32_0;
                    ops::i64_store(vm, 0, l178, 0u32, l176)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l178, 8u32, l177)?;
                    l179 = l178;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l175, l179, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_20: {
                if s_i32_0 != 0 {
                    l114 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            l180 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l174, 16u32)?;
            l181 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l180, l181, host)?;
            vm.deduct_1(host)?;
            l182 = s_i64_0;
            l183 = l182;
            l184 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l183, l184, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l185 = l0;
                    l186 = l182;
                    l187 = 1114112i64;
                    l188 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l189 = s_i32_0;
                    ops::i64_store(vm, 0, l189, 0u32, l187)?;
                    ops::i64_store(vm, 0, l189, 8u32, l188)?;
                    l190 = l189;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l185, l186, l190, host)?;
                    l191 = s_i32_0;
                    l192 = 1114624i64;
                    l193 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l194 = s_i32_0;
                    ops::i64_store(vm, 0, l194, 0u32, l192)?;
                    ops::i64_store(vm, 0, l194, 8u32, l193)?;
                    l195 = l194;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l191, l195, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_22: {
                if s_i32_0 != 0 {
                    l114 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l174, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, s_i64_0, host)?;
            l196 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l174, 8u32)?;
            l197 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l197, 0u32)?;
            l198 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l197, 4u32)?;
            l199 = s_i32_0;
            l200 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l200, l199) != 0 {
                        break 'blk_23;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l198, ops::i32_mul(l200, 4i32)), 0u32)?;
                    l201 = s_i32_0;
                    'blk_25: {
                        l202 = l201;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l202, host)?;
                        l203 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l203, host)?;
                        l204 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l204, 0u32)?;
                        'blk_26: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l204, 1u32)?;
                                l205 = s_i32_0;
                                l206 = l196;
                                l207 = l205;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l206, l207, host)?;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l204, 2u32)?;
                                l208 = s_i32_0;
                            }
                        }
                    }
                    l200 = ops::i32_add(l200, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            l209 = l112;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l196, host)?;
            l210 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l209, l210, host)?;
            l211 = l182;
            l212 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l211, l212, host)?;
            l3 = s_i64_0;
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l112, host)?;
    l213 = s_i32_0;
    'blk_27: {
        if l114 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l213, host)?;
            l214 = s_i64_0;
            l215 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 18usize, l214, l215, host)?;
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            l216 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l217 = s_i32_0;
            ops::i32_store(vm, 0, l217, 0u32, ops::i32_add(l217, 16i32))?;
            ops::i32_store(vm, 0, l217, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l217, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l217, 12u32, 1i32)?;
            l218 = l217;
            l219 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l220 = s_i32_0;
            ops::i32_store8(vm, 0, l220, 0u32, l216)?;
            ops::i32_store(vm, 0, l220, 4u32, l218)?;
            ops::i64_store(vm, 0, l220, 8u32, l219)?;
            l221 = l220;
            return Ok(l221);
        } else {
        }
    }
    l222 = l0;
    l223 = l3;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l222, l223, host)?;
    l3 = s_i64_0;
    l224 = l3;
    l225 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l224, l225, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l226 = l0;
            l227 = l3;
            l228 = 1114112i64;
            l229 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l230 = s_i32_0;
            ops::i64_store(vm, 0, l230, 0u32, l228)?;
            ops::i64_store(vm, 0, l230, 8u32, l229)?;
            l231 = l230;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l226, l227, l231, host)?;
            l232 = s_i32_0;
            l233 = 1114624i64;
            l234 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l235 = s_i32_0;
            ops::i64_store(vm, 0, l235, 0u32, l233)?;
            ops::i64_store(vm, 0, l235, 8u32, l234)?;
            l236 = l235;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l232, l236, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l237 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l238 = s_i32_0;
            ops::i32_store(vm, 0, l238, 0u32, ops::i32_add(l238, 16i32))?;
            ops::i32_store(vm, 0, l238, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l238, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l238, 12u32, 1i32)?;
            l239 = l238;
            l240 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l241 = s_i32_0;
            ops::i32_store8(vm, 0, l241, 0u32, l237)?;
            ops::i32_store(vm, 0, l241, 4u32, l239)?;
            ops::i64_store(vm, 0, l241, 8u32, l240)?;
            l242 = l241;
            return Ok(l242);
        } else {
        }
    }
    l243 = 1i32;
    l244 = l213;
    l245 = l3;
    l246 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l245, l246, host)?;
    l247 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l248 = s_i32_0;
    ops::i32_store8(vm, 0, l248, 0u32, l243)?;
    ops::i32_store(vm, 0, l248, 4u32, l244)?;
    ops::i64_store(vm, 0, l248, 8u32, l247)?;
    l249 = l248;
    return Ok(l249);
    }

    #[inline(never)]
    pub fn f_2da2564ba1a8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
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
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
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
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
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
    let mut l100: i64 = 0i64;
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
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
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
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l4 = s_i32_0;
    l5 = l4;
    l6 = 1114623i64;
    l7 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l9, host)?;
    l10 = l4;
    l11 = 2228453i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l14, host)?;
    l15 = l4;
    l16 = 1114422i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l15, l19, host)?;
    l20 = l3;
    l21 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l20, l21, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l22 = l4;
            l23 = 1114628i64;
            l24 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l22, l26, host)?;
            l27 = l4;
            l28 = 2228452i64;
            l29 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l27, l31, host)?;
        } else {
        }
    }
    l32 = l3;
    l33 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l32, l33, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l34 = l4;
            l35 = 1114625i64;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l34, l38, host)?;
        } else {
        }
    }
    l39 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            l40 = l39;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l0, host)?;
            l41 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l40, l41, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_3;
            }
            l42 = l39;
            l43 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l42, l43, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l44 = l4;
                    l45 = 1114625i64;
                    l46 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                    l48 = l47;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l44, l48, host)?;
                } else {
                }
            }
            l49 = l4;
            l50 = 1114623i64;
            l51 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l49, l53, host)?;
            l54 = l4;
            l55 = 2228452i64;
            l56 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i64_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            l58 = l57;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l54, l58, host)?;
            l59 = l0;
            l60 = l39;
            l61 = l60;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l59, host)?;
            l62 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l61, l62, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l63 = 1i32;
                    l64 = l59;
                    l65 = l60;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l64, l65, host)?;
                    l66 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store8(vm, 0, l67, 0u32, l63)?;
                    ops::i32_store(vm, 0, l67, 4u32, l66)?;
                    s_i32_0 = l67;
                } else {
                    l68 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l68)?;
                    ops::i32_store(vm, 0, l71, 4u32, l70)?;
                    s_i32_0 = l71;
                }
            }
            l72 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                    l73 = s_i32_0;
                    s_i32_0 = l73;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    s_i32_0 = l74;
                }
            }
            l75 = s_i32_0;
            l76 = l1;
            l77 = l39;
            l78 = l77;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l76, host)?;
            l79 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l78, l79, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l80 = 1i32;
                    l81 = l76;
                    l82 = l77;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l81, l82, host)?;
                    l83 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store8(vm, 0, l84, 0u32, l80)?;
                    ops::i32_store(vm, 0, l84, 4u32, l83)?;
                    s_i32_0 = l84;
                } else {
                    l85 = 0i32;
                    l86 = 0i64;
                    l87 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i64_store(vm, 0, l88, 0u32, l86)?;
                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                    l89 = l88;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store8(vm, 0, l90, 0u32, l85)?;
                    ops::i32_store(vm, 0, l90, 4u32, l89)?;
                    s_i32_0 = l90;
                }
            }
            l91 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                    l92 = s_i32_0;
                    s_i32_0 = l92;
                } else {
                    l93 = 0i64;
                    l94 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l95 = s_i32_0;
                    ops::i64_store(vm, 0, l95, 0u32, l93)?;
                    ops::i64_store(vm, 0, l95, 8u32, l94)?;
                    s_i32_0 = l95;
                }
            }
            l96 = s_i32_0;
            l97 = l2;
            l98 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l97, l98, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l99 = l96;
                    l100 = 0i64;
                    l101 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i64_store(vm, 0, l102, 0u32, l100)?;
                    ops::i64_store(vm, 0, l102, 8u32, l101)?;
                    l103 = l102;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l99, l103, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l104 = l4;
                    l105 = l96;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l105, host)?;
                    l106 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l104, l106, host)?;
                } else {
                    l107 = l2;
                    l108 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l107, l108, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l109 = l96;
                            l110 = 0i64;
                            l111 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l112 = s_i32_0;
                            ops::i64_store(vm, 0, l112, 0u32, l110)?;
                            ops::i64_store(vm, 0, l112, 8u32, l111)?;
                            vm.deduct_1(host)?;
                            l113 = l112;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l109, l113, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l114 = l4;
                            l115 = 1114372i64;
                            l116 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l117 = s_i32_0;
                            ops::i64_store(vm, 0, l117, 0u32, l115)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l117, 8u32, l116)?;
                            l118 = l117;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l114, l118, host)?;
                            l119 = l4;
                            l120 = 1114374i64;
                            l121 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l122 = s_i32_0;
                            ops::i64_store(vm, 0, l122, 0u32, l120)?;
                            ops::i64_store(vm, 0, l122, 8u32, l121)?;
                            l123 = l122;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l119, l123, host)?;
                            l124 = l4;
                            l125 = 1114376i64;
                            l126 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l127 = s_i32_0;
                            ops::i64_store(vm, 0, l127, 0u32, l125)?;
                            ops::i64_store(vm, 0, l127, 8u32, l126)?;
                            l128 = l127;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l124, l128, host)?;
                            l129 = l4;
                            l130 = 1114375i64;
                            l131 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l132 = s_i32_0;
                            ops::i64_store(vm, 0, l132, 0u32, l130)?;
                            ops::i64_store(vm, 0, l132, 8u32, l131)?;
                            l133 = l132;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l129, l133, host)?;
                            l134 = l4;
                            l135 = l96;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l135, host)?;
                            l136 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l134, l136, host)?;
                            l137 = l4;
                            l138 = 1114373i64;
                            l139 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l140 = s_i32_0;
                            ops::i64_store(vm, 0, l140, 0u32, l138)?;
                            ops::i64_store(vm, 0, l140, 8u32, l139)?;
                            l141 = l140;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l137, l141, host)?;
                        } else {
                            l142 = l4;
                            l143 = 1114376i64;
                            l144 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l145 = s_i32_0;
                            ops::i64_store(vm, 0, l145, 0u32, l143)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l145, 8u32, l144)?;
                            l146 = l145;
                            l147 = l75;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l147, host)?;
                            l148 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l146, l148, host)?;
                            l149 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l142, l149, host)?;
                        }
                    }
                }
            }
            l150 = l4;
            l151 = 1114624i64;
            l152 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l153 = s_i32_0;
            ops::i64_store(vm, 0, l153, 0u32, l151)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l153, 8u32, l152)?;
            l154 = l153;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l150, l154, host)?;
            l155 = l39;
            l156 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l155, l156, host)?;
            l39 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l157 = l4;
    l158 = 1114423i64;
    l159 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l160 = s_i32_0;
    ops::i64_store(vm, 0, l160, 0u32, l158)?;
    ops::i64_store(vm, 0, l160, 8u32, l159)?;
    l161 = l160;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l157, l161, host)?;
    l162 = l4;
    l163 = 1114624i64;
    l164 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l165 = s_i32_0;
    ops::i64_store(vm, 0, l165, 0u32, l163)?;
    ops::i64_store(vm, 0, l165, 8u32, l164)?;
    l166 = l165;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l162, l166, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l4, host)?;
    l167 = s_i32_0;
    return Ok(l167);
    }

    #[inline(never)]
    pub fn f_549ffc6863ba(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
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
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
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
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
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
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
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
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l4 = s_i32_0;
    l5 = 1i32;
    l6 = 1i32;
    l7 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
            l11 = s_i32_0;
            'blk_3: {
                l12 = l11;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l12, host)?;
                l13 = s_i32_0;
                l14 = 1114376i64;
                l15 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                l16 = s_i32_0;
                ops::i64_store(vm, 0, l16, 0u32, l14)?;
                ops::i64_store(vm, 0, l16, 8u32, l15)?;
                l17 = l16;
                l18 = l13;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
                l19 = s_i32_0;
                l20 = l2;
                l21 = l19;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l20, l21, host)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l23 = l22;
                        return Ok(l23);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host)?;
                l24 = s_i64_0;
                l25 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l24, l25, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l26 = l3;
                        s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                        l27 = s_i32_0;
                        l28 = 0i64;
                        l29 = l28;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l27, host)?;
                        l30 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l29, l30, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l31 = 1i32;
                                l32 = l27;
                                l33 = l28;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l32, l33, host)?;
                                l34 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l35 = s_i32_0;
                                ops::i32_store8(vm, 0, l35, 0u32, l31)?;
                                ops::i32_store(vm, 0, l35, 4u32, l34)?;
                                s_i32_0 = l35;
                            } else {
                                l36 = 0i32;
                                l37 = 0i64;
                                l38 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l39 = s_i32_0;
                                ops::i64_store(vm, 0, l39, 0u32, l37)?;
                                ops::i64_store(vm, 0, l39, 8u32, l38)?;
                                l40 = l39;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l41 = s_i32_0;
                                ops::i32_store8(vm, 0, l41, 0u32, l36)?;
                                ops::i32_store(vm, 0, l41, 4u32, l40)?;
                                s_i32_0 = l41;
                            }
                        }
                        l42 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                                l43 = s_i32_0;
                                s_i32_0 = l43;
                            } else {
                                l44 = 0i64;
                                l45 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l46 = s_i32_0;
                                ops::i64_store(vm, 0, l46, 0u32, l44)?;
                                ops::i64_store(vm, 0, l46, 8u32, l45)?;
                                s_i32_0 = l46;
                            }
                        }
                        l47 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l26, l47, host)?;
                    } else {
                        l5 = 0i32;
                        l48 = l3;
                        l49 = 0i64;
                        l50 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l51 = s_i32_0;
                        ops::i64_store(vm, 0, l51, 0u32, l49)?;
                        ops::i64_store(vm, 0, l51, 8u32, l50)?;
                        l52 = l51;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l48, l52, host)?;
                    }
                }
                l53 = l2;
                l54 = l13;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l53, l54, host)?;
                l55 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                'blk_8: {
                    if s_i32_0 != 0 {
                        l56 = l55;
                        return Ok(l56);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host)?;
                l57 = s_i64_0;
                l58 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l57, l58, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        l59 = l4;
                        s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                        l60 = s_i32_0;
                        l61 = 0i64;
                        l62 = l61;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l60, host)?;
                        l63 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l62, l63, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l64 = 1i32;
                                l65 = l60;
                                l66 = l61;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l65, l66, host)?;
                                l67 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l68 = s_i32_0;
                                ops::i32_store8(vm, 0, l68, 0u32, l64)?;
                                ops::i32_store(vm, 0, l68, 4u32, l67)?;
                                s_i32_0 = l68;
                            } else {
                                l69 = 0i32;
                                l70 = 0i64;
                                l71 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l72 = s_i32_0;
                                ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                l73 = l72;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l74 = s_i32_0;
                                ops::i32_store8(vm, 0, l74, 0u32, l69)?;
                                ops::i32_store(vm, 0, l74, 4u32, l73)?;
                                s_i32_0 = l74;
                            }
                        }
                        l75 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                        'blk_11: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                                l76 = s_i32_0;
                                s_i32_0 = l76;
                            } else {
                                l77 = 0i64;
                                l78 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l79 = s_i32_0;
                                ops::i64_store(vm, 0, l79, 0u32, l77)?;
                                ops::i64_store(vm, 0, l79, 8u32, l78)?;
                                s_i32_0 = l79;
                            }
                        }
                        l80 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l59, l80, host)?;
                    } else {
                        l6 = 0i32;
                        l81 = l4;
                        l82 = 0i64;
                        l83 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l84 = s_i32_0;
                        ops::i64_store(vm, 0, l84, 0u32, l82)?;
                        ops::i64_store(vm, 0, l84, 8u32, l83)?;
                        l85 = l84;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l81, l85, host)?;
                    }
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l3, host)?;
    l86 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l4, host)?;
    l87 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l89 = s_i32_0;
    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
    l88 = l89;
    l90 = 0i32;
    l91 = 1i32;
    l92 = 2i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 19i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
    ops::i32_store(vm, 0, l93, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l93, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l93, 16u32, l90)?;
    ops::i32_store8(vm, 0, l93, 17u32, l91)?;
    ops::i32_store8(vm, 0, l93, 18u32, l92)?;
    l94 = l93;
    l95 = l94;
    s_i32_0 = ops::i32_load(vm, 0, l95, 0u32)?;
    l96 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
    l97 = s_i32_0;
    l98 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l98, l97) != 0 {
                break 'blk_12;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l96, ops::i32_mul(l98, 1i32)), 0u32)?;
            l99 = s_i32_0;
            'blk_14: {
                'blk_15: {
                    if l5 != 0 {
                        l100 = l1;
                        l101 = l86;
                        l102 = 1i32;
                        l103 = l99;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l100, l101, l102, l103, host)?;
                        l104 = s_i32_0;
                        l105 = l2;
                        l106 = l104;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l105, l106, host)?;
                        l107 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l107, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                        'blk_16: {
                            if s_i32_0 != 0 {
                                l108 = l107;
                                return Ok(l108);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
                        l109 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l109, 0u32)?;
                        l110 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l109, 4u32)?;
                        l111 = s_i32_0;
                        l112 = 0i32;
                        'blk_17: {
                            'blk_18: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l112, l111) != 0 {
                                    break 'blk_17;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l110, ops::i32_mul(l112, 4i32)), 0u32)?;
                                l113 = s_i32_0;
                                'blk_19: {
                                    l114 = l88;
                                    l115 = l113;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l114, l115, host)?;
                                    l88 = s_i32_0;
                                }
                                l112 = ops::i32_add(l112, 1i32);
                                continue 'blk_18;
                                break 'blk_18;
                            }
                        }
                    } else {
                    }
                }
                'blk_20: {
                    if l6 != 0 {
                        l116 = l1;
                        l117 = l87;
                        l118 = 2i32;
                        l119 = l99;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l116, l117, l118, l119, host)?;
                        l120 = s_i32_0;
                        l121 = l2;
                        l122 = l120;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l121, l122, host)?;
                        l123 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l123, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                l124 = l123;
                                return Ok(l124);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l123, 8u32)?;
                        l125 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                        l126 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l125, 4u32)?;
                        l127 = s_i32_0;
                        l128 = 0i32;
                        'blk_22: {
                            'blk_23: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l128, l127) != 0 {
                                    break 'blk_22;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l126, ops::i32_mul(l128, 4i32)), 0u32)?;
                                l129 = s_i32_0;
                                'blk_24: {
                                    l130 = l88;
                                    l131 = l129;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l130, l131, host)?;
                                    l88 = s_i32_0;
                                }
                                l128 = ops::i32_add(l128, 1i32);
                                continue 'blk_23;
                                break 'blk_23;
                            }
                        }
                    } else {
                    }
                }
                l132 = l1;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                l133 = s_i32_0;
                ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                l134 = l133;
                l135 = 0i32;
                l136 = l99;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l132, l134, l135, l136, host)?;
                l137 = s_i32_0;
                l138 = l2;
                l139 = l137;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l138, l139, host)?;
                l140 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l140, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l140, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                'blk_25: {
                    if s_i32_0 != 0 {
                        l141 = l140;
                        return Ok(l141);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l140, 8u32)?;
                l142 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l142, 0u32)?;
                l143 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l142, 4u32)?;
                l144 = s_i32_0;
                l145 = 0i32;
                'blk_26: {
                    'blk_27: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l145, l144) != 0 {
                            break 'blk_26;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l143, ops::i32_mul(l145, 4i32)), 0u32)?;
                        l146 = s_i32_0;
                        'blk_28: {
                            l147 = l88;
                            l148 = l146;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l147, l148, host)?;
                            l88 = s_i32_0;
                        }
                        l145 = ops::i32_add(l145, 1i32);
                        continue 'blk_27;
                        break 'blk_27;
                    }
                }
            }
            l98 = ops::i32_add(l98, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l149 = l2;
    l150 = 1i32;
    l151 = l88;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l152 = s_i32_0;
    ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
    ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
    l153 = l152;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l154 = s_i32_0;
    ops::i32_store(vm, 0, l154, 0u32, l149)?;
    ops::i32_store8(vm, 0, l154, 4u32, l150)?;
    ops::i32_store(vm, 0, l154, 8u32, l151)?;
    ops::i32_store(vm, 0, l154, 12u32, l153)?;
    l155 = l154;
    return Ok(l155);
    }

    #[inline(never)]
    pub fn f_a424eae9d55a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    l4 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            l6 = 0i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l5)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    l15 = l0;
    l16 = l1;
    l17 = 1114112i64;
    l18 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l15, l16, l20, host)?;
    l21 = s_i32_0;
    l22 = l21;
    l23 = 1114367i64;
    l24 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l22, l26, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l27 = l1;
            l28 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l27, l28, host)?;
            l29 = s_i64_0;
            l30 = l29;
            l31 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l30, l31, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l32 = 0i32;
                    l33 = 0i64;
                    l34 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    l37 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l36)?;
                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l32)?;
                    ops::i32_store(vm, 0, l40, 4u32, l39)?;
                    l41 = l40;
                    return Ok(l41);
                } else {
                }
            }
            l42 = 1i32;
            l43 = l0;
            l44 = l29;
            l45 = 1114112i64;
            l46 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i64_store(vm, 0, l47, 0u32, l45)?;
            ops::i64_store(vm, 0, l47, 8u32, l46)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l43, l44, l48, host)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l49, host)?;
            l50 = s_i32_0;
            l51 = l29;
            l52 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l51, l52, host)?;
            l53 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l50)?;
            ops::i64_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l42)?;
            ops::i32_store(vm, 0, l56, 4u32, l55)?;
            l57 = l56;
            return Ok(l57);
        } else {
        }
    }
    l58 = 1i32;
    l59 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l59, host)?;
    l60 = s_i32_0;
    l61 = l1;
    l62 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l61, l62, host)?;
    l63 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, l60)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    l65 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l66 = s_i32_0;
    ops::i32_store8(vm, 0, l66, 0u32, l58)?;
    ops::i32_store(vm, 0, l66, 4u32, l65)?;
    vm.deduct_1(host)?;
    l67 = l66;
    return Ok(l67);
    }

    #[inline(never)]
    pub fn f_8f424faf24d9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            l5 = l1;
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, l5, l9, host)?;
            l10 = s_i32_0;
            l11 = 1114428i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l14, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l15 = 1i32;
            l16 = 0i64;
            l17 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            l20 = l1;
            l21 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l20, l21, host)?;
            l22 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l19)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l15)?;
            ops::i32_store(vm, 0, l25, 4u32, l24)?;
            l26 = l25;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l26));
        } else {
        }
    }
    l27 = l0;
    l28 = l1;
    let __t0 = l27;
    let __t1 = l28;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 7usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_8f424faf24d9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8f424faf24d9_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7277f39ccc80(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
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
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l4 = s_i64_0;
    l6 = l1;
    l7 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l6, l7, host)?;
    l5 = s_i64_0;
    l8 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l9 = l5;
            l10 = l4;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l9, l10, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l11 = l8;
                    l12 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l13 = l0;
            l14 = l5;
            l15 = 1114112i64;
            l16 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l13, l14, l18, host)?;
            l19 = s_i32_0;
            l20 = l19;
            l21 = 1114367i64;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l20, l24, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l25 = l5;
                    l26 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l25, l26, host)?;
                    l5 = s_i64_0;
                    l27 = l5;
                    l28 = l4;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l27, l28, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l5 = l4;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l29 = l19;
            l30 = l2;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, l30, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l31 = l8;
                    l32 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l31, l32, host)?;
                    l8 = s_i64_0;
                } else {
                    l33 = l19;
                    l34 = l3;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l33, l34, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l35 = l8;
                            l36 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l35, l36, host)?;
                            l8 = s_i64_0;
                        } else {
                        }
                    }
                }
            }
            l37 = l5;
            l38 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l37, l38, host)?;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l39 = l5;
    return Ok(l39);
    }

    #[inline(never)]
    pub fn f_0fb7ddb96643(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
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
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    l4 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l5 = l3;
            l6 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l7 = l4;
                    l8 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l9 = l0;
            l10 = l3;
            l11 = 1114112i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l9, l10, l14, host)?;
            l15 = s_i32_0;
            l16 = l15;
            l17 = 1116688i64;
            l18 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l16, l20, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l21 = l15;
                    l22 = 1116689i64;
                    l23 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l25, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l26 = l15;
                            l27 = 1116786i64;
                            l28 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l29 = s_i32_0;
                            ops::i64_store(vm, 0, l29, 0u32, l27)?;
                            ops::i64_store(vm, 0, l29, 8u32, l28)?;
                            l30 = l29;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l26, l30, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l31 = l15;
                                    l32 = 1116787i64;
                                    l33 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l34 = s_i32_0;
                                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                                    l35 = l34;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l31, l35, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l36 = l15;
                                            l37 = 1116789i64;
                                            l38 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l39 = s_i32_0;
                                            ops::i64_store(vm, 0, l39, 0u32, l37)?;
                                            ops::i64_store(vm, 0, l39, 8u32, l38)?;
                                            l40 = l39;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l36, l40, host)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l41 = l15;
                                                    l42 = 1116790i64;
                                                    l43 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                    l44 = s_i32_0;
                                                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                                                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                                    l45 = l44;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l41, l45, host)?;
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
            'blk_9: {
                if s_i32_0 != 0 {
                    l46 = l3;
                    l47 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l46, l47, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l48 = l15;
            l49 = 1114374i64;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l48, l52, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l53 = l0;
                    l54 = l3;
                    l55 = 1114374i64;
                    l56 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    l58 = l57;
                    l59 = 1114375i64;
                    l60 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l53, l54, l58, l62, host)?;
                    l3 = s_i64_0;
                    l63 = l4;
                    l64 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l63, l64, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l65 = l15;
            l66 = 1116784i64;
            l67 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l68 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l68, 0u32, l66)?;
            ops::i64_store(vm, 0, l68, 8u32, l67)?;
            l69 = l68;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l65, l69, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l70 = l0;
                    l71 = l3;
                    l72 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l71, l72, host)?;
                    l73 = s_i64_0;
                    l74 = 1114422i64;
                    l75 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i64_store(vm, 0, l76, 0u32, l74)?;
                    ops::i64_store(vm, 0, l76, 8u32, l75)?;
                    l77 = l76;
                    l78 = 1114423i64;
                    l79 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i64_store(vm, 0, l80, 0u32, l78)?;
                    ops::i64_store(vm, 0, l80, 8u32, l79)?;
                    l81 = l80;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l70, l73, l77, l81, host)?;
                    l3 = s_i64_0;
                    l82 = l4;
                    l83 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l82, l83, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l84 = l15;
            l85 = 1116785i64;
            l86 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i64_store(vm, 0, l87, 0u32, l85)?;
            ops::i64_store(vm, 0, l87, 8u32, l86)?;
            l88 = l87;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l84, l88, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l89 = l15;
                    l90 = 1116791i64;
                    l91 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l92 = s_i32_0;
                    ops::i64_store(vm, 0, l92, 0u32, l90)?;
                    ops::i64_store(vm, 0, l92, 8u32, l91)?;
                    l93 = l92;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l89, l93, host)?;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    l94 = l3;
                    l95 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l94, l95, host)?;
                    l3 = s_i64_0;
                    l96 = l3;
                    l97 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l96, l97, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l98 = l0;
                            l99 = l3;
                            l100 = 1114112i64;
                            l101 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l102 = s_i32_0;
                            ops::i64_store(vm, 0, l102, 0u32, l100)?;
                            ops::i64_store(vm, 0, l102, 8u32, l101)?;
                            l103 = l102;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l98, l99, l103, host)?;
                            l104 = s_i32_0;
                            l105 = 1114382i64;
                            l106 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l107 = s_i32_0;
                            ops::i64_store(vm, 0, l107, 0u32, l105)?;
                            ops::i64_store(vm, 0, l107, 8u32, l106)?;
                            l108 = l107;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l104, l108, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    l109 = l0;
                                    l110 = l3;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l109, l110, host)?;
                                    l111 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l111, 8u32)?;
                                    l3 = s_i64_0;
                                } else {
                                    l112 = l0;
                                    l113 = l3;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l112, l113, host)?;
                                    l114 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l114, 0u32)?;
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l114, 4u32)?;
                                            l115 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l115, 8u32)?;
                                            l3 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                    l116 = l4;
                    l117 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l116, l117, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l118 = l3;
            l119 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l118, l119, host)?;
            l3 = s_i64_0;
            l120 = l4;
            l121 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l120, l121, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l122 = l3;
    return Ok(l122);
    }

    #[inline(never)]
    pub fn f_74368bd3c4cc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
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
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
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
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i64 = 0i64;
    let mut l170: i64 = 0i64;
    let mut l171: i64 = 0i64;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l3 = s_i32_0;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l5 = l4;
            l6 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l7 = l0;
            l8 = l4;
            l9 = 1114112i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l7, l8, l12, host)?;
            l13 = s_i32_0;
            l14 = l13;
            l15 = 1114367i64;
            l16 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l18, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l19 = l4;
                    l20 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l19, l20, host)?;
                    l4 = s_i64_0;
                    l21 = l4;
                    l22 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l21, l22, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l23 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l23, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l24 = l13;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l24, host)?;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l25 = l0;
                    l26 = l4;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l25, l26, host)?;
                    l4 = s_i64_0;
                    l27 = l4;
                    l28 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l27, l28, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l29 = l13;
            l30 = 1114315i64;
            l31 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i64_store(vm, 0, l32, 0u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l29, l33, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l34 = l4;
                    l35 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l34, l35, host)?;
                    l4 = s_i64_0;
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            l36 = l4;
                            l37 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l36, l37, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_9;
                            }
                            l38 = l0;
                            l39 = l4;
                            l40 = 1114112i64;
                            l41 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l42 = s_i32_0;
                            ops::i64_store(vm, 0, l42, 0u32, l40)?;
                            ops::i64_store(vm, 0, l42, 8u32, l41)?;
                            l43 = l42;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l38, l39, l43, host)?;
                            l44 = s_i32_0;
                            l45 = l4;
                            l46 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l45, l46, host)?;
                            l4 = s_i64_0;
                            l47 = l44;
                            l48 = 1114316i64;
                            l49 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l50 = s_i32_0;
                            ops::i64_store(vm, 0, l50, 0u32, l48)?;
                            ops::i64_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l47, l51, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            continue 'blk_10;
                            break 'blk_10;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l52 = l13;
            l53 = 1114382i64;
            l54 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i64_store(vm, 0, l55, 0u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l52, l56, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l57 = l0;
                    l58 = l4;
                    l59 = 1114382i64;
                    l60 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    l63 = 1114383i64;
                    l64 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    l66 = l65;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 11usize, l57, l58, l62, l66, host)?;
                    l4 = s_i64_0;
                    l67 = l4;
                    l68 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l67, l68, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l69 = l13;
            l70 = 1114372i64;
            l71 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i64_store(vm, 0, l72, 0u32, l70)?;
            ops::i64_store(vm, 0, l72, 8u32, l71)?;
            l73 = l72;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l69, l73, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l74 = l0;
                    l75 = l4;
                    l76 = 1114372i64;
                    l77 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                    l79 = l78;
                    l80 = 1114373i64;
                    l81 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l82 = s_i32_0;
                    ops::i64_store(vm, 0, l82, 0u32, l80)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l82, 8u32, l81)?;
                    l83 = l82;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 11usize, l74, l75, l79, l83, host)?;
                    l4 = s_i64_0;
                    l84 = l4;
                    l85 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l84, l85, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l86 = l13;
            l87 = 1116785i64;
            l88 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i64_store(vm, 0, l89, 0u32, l87)?;
            ops::i64_store(vm, 0, l89, 8u32, l88)?;
            l90 = l89;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l86, l90, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l91 = l13;
                    l92 = 1116791i64;
                    l93 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l94 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l94, 0u32, l92)?;
                    ops::i64_store(vm, 0, l94, 8u32, l93)?;
                    l95 = l94;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l91, l95, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l96 = l13;
                            l97 = 1116323i64;
                            l98 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l99 = s_i32_0;
                            ops::i64_store(vm, 0, l99, 0u32, l97)?;
                            ops::i64_store(vm, 0, l99, 8u32, l98)?;
                            l100 = l99;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l96, l100, host)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l101 = l13;
                                    l102 = 1116331i64;
                                    l103 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l104 = s_i32_0;
                                    ops::i64_store(vm, 0, l104, 0u32, l102)?;
                                    ops::i64_store(vm, 0, l104, 8u32, l103)?;
                                    l105 = l104;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l101, l105, host)?;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l106 = l13;
                                            l107 = 1116339i64;
                                            l108 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l109 = s_i32_0;
                                            ops::i64_store(vm, 0, l109, 0u32, l107)?;
                                            ops::i64_store(vm, 0, l109, 8u32, l108)?;
                                            l110 = l109;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l106, l110, host)?;
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l111 = l13;
                                                    l112 = 1116345i64;
                                                    l113 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l114 = s_i32_0;
                                                    ops::i64_store(vm, 0, l114, 0u32, l112)?;
                                                    ops::i64_store(vm, 0, l114, 8u32, l113)?;
                                                    l115 = l114;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l111, l115, host)?;
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l116 = l13;
                                                            l117 = 1116309i64;
                                                            l118 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l119 = s_i32_0;
                                                            ops::i64_store(vm, 0, l119, 0u32, l117)?;
                                                            ops::i64_store(vm, 0, l119, 8u32, l118)?;
                                                            l120 = l119;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l116, l120, host)?;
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
            'blk_22: {
                if s_i32_0 != 0 {
                    l121 = l4;
                    l122 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l121, l122, host)?;
                    vm.deduct_1(host)?;
                    l4 = s_i64_0;
                    l123 = l4;
                    l124 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l123, l124, host)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            l125 = l0;
                            l126 = l4;
                            l127 = 1114112i64;
                            l128 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l129 = s_i32_0;
                            ops::i64_store(vm, 0, l129, 0u32, l127)?;
                            ops::i64_store(vm, 0, l129, 8u32, l128)?;
                            l130 = l129;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l125, l126, l130, host)?;
                            l131 = s_i32_0;
                            l132 = 1114382i64;
                            l133 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l134 = s_i32_0;
                            ops::i64_store(vm, 0, l134, 0u32, l132)?;
                            ops::i64_store(vm, 0, l134, 8u32, l133)?;
                            l135 = l134;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l131, l135, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l136 = l0;
                            l137 = l4;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l136, l137, host)?;
                            l138 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l138, 4u32)?;
                                    l139 = s_i32_0;
                                    l140 = l3;
                                    s_i32_0 = ops::i32_load(vm, 0, l139, 0u32)?;
                                    l141 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l140, l141, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l139, 8u32)?;
                                    l4 = s_i64_0;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l142 = l13;
            l143 = 1116314i64;
            l144 = 0i64;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l145 = s_i32_0;
            ops::i64_store(vm, 0, l145, 0u32, l143)?;
            ops::i64_store(vm, 0, l145, 8u32, l144)?;
            l146 = l145;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l142, l146, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    l147 = l4;
                    l148 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l147, l148, host)?;
                    l4 = s_i64_0;
                    l149 = l4;
                    l150 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l149, l150, host)?;
                    'blk_27: {
                        if s_i32_0 != 0 {
                            l151 = l0;
                            l152 = l4;
                            l153 = 1114112i64;
                            l154 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l155 = s_i32_0;
                            ops::i64_store(vm, 0, l155, 0u32, l153)?;
                            ops::i64_store(vm, 0, l155, 8u32, l154)?;
                            l156 = l155;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l151, l152, l156, host)?;
                            l157 = s_i32_0;
                            l158 = 1114428i64;
                            l159 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l160 = s_i32_0;
                            ops::i64_store(vm, 0, l160, 0u32, l158)?;
                            ops::i64_store(vm, 0, l160, 8u32, l159)?;
                            l161 = l160;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l157, l161, host)?;
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    l162 = l4;
                                    l163 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l162, l163, host)?;
                                    l4 = s_i64_0;
                                } else {
                                    l164 = l0;
                                    l165 = l4;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 14usize, l164, l165, host)?;
                                    l4 = s_i64_0;
                                }
                            }
                            l166 = l4;
                            l167 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l166, l167, host)?;
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    l168 = l0;
                                    l169 = l4;
                                    l170 = 1114112i64;
                                    l171 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l172 = s_i32_0;
                                    ops::i64_store(vm, 0, l172, 0u32, l170)?;
                                    ops::i64_store(vm, 0, l172, 8u32, l171)?;
                                    l173 = l172;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l168, l169, l173, host)?;
                                    l174 = s_i32_0;
                                    l175 = 1114382i64;
                                    l176 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l177 = s_i32_0;
                                    ops::i64_store(vm, 0, l177, 0u32, l175)?;
                                    ops::i64_store(vm, 0, l177, 8u32, l176)?;
                                    l178 = l177;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l174, l178, host)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    l179 = l0;
                                    l180 = l4;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l179, l180, host)?;
                                    l181 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l181, 0u32)?;
                                    'blk_31: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l181, 4u32)?;
                                            l182 = s_i32_0;
                                            l183 = l3;
                                            s_i32_0 = ops::i32_load(vm, 0, l182, 0u32)?;
                                            l184 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l183, l184, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l182, 8u32)?;
                                            l4 = s_i64_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l185 = l4;
            l186 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l185, l186, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l3, host)?;
    l187 = s_i32_0;
    return Ok(l187);
    }

    #[inline(never)]
    pub fn f_fec7ea1d0a85(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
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
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i64 = 0i64;
    let mut l179: i64 = 0i64;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i64 = 0i64;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i64 = 0i64;
    let mut l191: i64 = 0i64;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut l207: i64 = 0i64;
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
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
    let mut l233: i64 = 0i64;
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
    let mut l247: i64 = 0i64;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l3, l4, host)?;
    l2 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l5 = s_i64_0;
    l6 = l2;
    l7 = l5;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = 0i32;
            l9 = 0i32;
            l10 = 2i32;
            l11 = 0i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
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
            l19 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l8)?;
            ops::i32_store8(vm, 0, l20, 1u32, l9)?;
            ops::i32_store8(vm, 0, l20, 2u32, l10)?;
            ops::i32_store(vm, 0, l20, 4u32, l14)?;
            ops::i32_store(vm, 0, l20, 8u32, l16)?;
            ops::i32_store(vm, 0, l20, 12u32, l18)?;
            ops::i64_store(vm, 0, l20, 16u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    l22 = l0;
    l23 = l2;
    l24 = 1114112i64;
    l25 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l22, l23, l27, host)?;
    l28 = s_i32_0;
    l29 = 0i32;
    l30 = 0i32;
    l31 = 2i32;
    l33 = 0i64;
    l34 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i64_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    l32 = l35;
    l36 = 0i32;
    l37 = l2;
    l38 = l28;
    l39 = 1116311i64;
    l40 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    l42 = l41;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l38, l42, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l43 = l28;
            l44 = 1116312i64;
            l45 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i64_store(vm, 0, l46, 0u32, l44)?;
            ops::i64_store(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l43, l47, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l48 = l28;
            l49 = 1116312i64;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l48, l52, host)?;
            l29 = s_i32_0;
            l31 = 1i32;
            l54 = l2;
            l55 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l54, l55, host)?;
            l53 = s_i64_0;
            l56 = l53;
            l57 = l5;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l56, l57, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l58 = l0;
                    l59 = l53;
                    l60 = 1114112i64;
                    l61 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i64_store(vm, 0, l62, 0u32, l60)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    vm.deduct_1(host)?;
                    l63 = l62;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l58, l59, l63, host)?;
                    l64 = s_i32_0;
                    l65 = 1114428i64;
                    l66 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l64, l68, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l69 = s_i32_0;
            l70 = l0;
            l71 = l53;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l70, l71, host)?;
            l72 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                    l73 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l69, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l36 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
                            l32 = s_i32_0;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l73, 8u32)?;
                    l53 = s_i64_0;
                } else {
                    l74 = 0i32;
                    l75 = 0i32;
                    vm.deduct_1(host)?;
                    l76 = 2i32;
                    l77 = 0i64;
                    l78 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l79 = s_i32_0;
                    ops::i64_store(vm, 0, l79, 0u32, l77)?;
                    ops::i64_store(vm, 0, l79, 8u32, l78)?;
                    l80 = l79;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    l82 = l81;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    l84 = l83;
                    l85 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                    l86 = s_i32_0;
                    ops::i32_store8(vm, 0, l86, 0u32, l74)?;
                    ops::i32_store8(vm, 0, l86, 1u32, l75)?;
                    ops::i32_store8(vm, 0, l86, 2u32, l76)?;
                    ops::i32_store(vm, 0, l86, 4u32, l80)?;
                    ops::i32_store(vm, 0, l86, 8u32, l82)?;
                    ops::i32_store(vm, 0, l86, 12u32, l84)?;
                    ops::i64_store(vm, 0, l86, 16u32, l85)?;
                    l87 = l86;
                    return Ok(l87);
                }
            }
            l88 = l0;
            l89 = l53;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l88, l89, host)?;
            l53 = s_i64_0;
            l90 = l53;
            l91 = l5;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l90, l91, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l92 = l0;
                    l93 = l53;
                    l94 = 1114112i64;
                    l95 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l96 = s_i32_0;
                    ops::i64_store(vm, 0, l96, 0u32, l94)?;
                    ops::i64_store(vm, 0, l96, 8u32, l95)?;
                    l97 = l96;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l92, l93, l97, host)?;
                    l98 = s_i32_0;
                    l99 = 1114382i64;
                    l100 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l101 = s_i32_0;
                    ops::i64_store(vm, 0, l101, 0u32, l99)?;
                    ops::i64_store(vm, 0, l101, 8u32, l100)?;
                    l102 = l101;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l98, l102, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l103 = 0i32;
                    l104 = 0i32;
                    l105 = 2i32;
                    l106 = 0i64;
                    l107 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i64_store(vm, 0, l108, 0u32, l106)?;
                    ops::i64_store(vm, 0, l108, 8u32, l107)?;
                    l109 = l108;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    l111 = l110;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                    l113 = l112;
                    l114 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store8(vm, 0, l115, 0u32, l103)?;
                    ops::i32_store8(vm, 0, l115, 1u32, l104)?;
                    ops::i32_store8(vm, 0, l115, 2u32, l105)?;
                    ops::i32_store(vm, 0, l115, 4u32, l109)?;
                    ops::i32_store(vm, 0, l115, 8u32, l111)?;
                    ops::i32_store(vm, 0, l115, 12u32, l113)?;
                    ops::i64_store(vm, 0, l115, 16u32, l114)?;
                    l116 = l115;
                    return Ok(l116);
                } else {
                }
            }
            l117 = l0;
            l118 = l53;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l117, l118, host)?;
            l119 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l119, 8u32)?;
            l53 = s_i64_0;
            l120 = 1i32;
            l121 = l29;
            l122 = l31;
            'blk_9: {
                if l36 != 0 {
                    s_i32_0 = l32;
                } else {
                    l123 = 0i64;
                    vm.deduct_1(host)?;
                    l124 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l125 = s_i32_0;
                    ops::i64_store(vm, 0, l125, 0u32, l123)?;
                    ops::i64_store(vm, 0, l125, 8u32, l124)?;
                    s_i32_0 = l125;
                }
            }
            l126 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            l128 = l127;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l129 = s_i32_0;
            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
            ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
            l130 = l129;
            l131 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l132 = s_i32_0;
            ops::i32_store8(vm, 0, l132, 0u32, l120)?;
            ops::i32_store8(vm, 0, l132, 1u32, l121)?;
            ops::i32_store8(vm, 0, l132, 2u32, l122)?;
            ops::i32_store(vm, 0, l132, 4u32, l126)?;
            ops::i32_store(vm, 0, l132, 8u32, l128)?;
            ops::i32_store(vm, 0, l132, 12u32, l130)?;
            ops::i64_store(vm, 0, l132, 16u32, l131)?;
            l133 = l132;
            return Ok(l133);
        } else {
        }
    }
    l134 = l28;
    l135 = 1116315i64;
    l136 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l137 = s_i32_0;
    ops::i64_store(vm, 0, l137, 0u32, l135)?;
    ops::i64_store(vm, 0, l137, 8u32, l136)?;
    l138 = l137;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l134, l138, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l139 = l28;
            l140 = 1116329i64;
            l141 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l142 = s_i32_0;
            ops::i64_store(vm, 0, l142, 0u32, l140)?;
            ops::i64_store(vm, 0, l142, 8u32, l141)?;
            l143 = l142;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l139, l143, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l144 = l28;
                    l145 = 1116335i64;
                    l146 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l147 = s_i32_0;
                    ops::i64_store(vm, 0, l147, 0u32, l145)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l147, 8u32, l146)?;
                    l148 = l147;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l144, l148, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l149 = l28;
                            l150 = 1116336i64;
                            l151 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l152 = s_i32_0;
                            ops::i64_store(vm, 0, l152, 0u32, l150)?;
                            ops::i64_store(vm, 0, l152, 8u32, l151)?;
                            l153 = l152;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l149, l153, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l154 = l28;
                                    l155 = 1116342i64;
                                    l156 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l157 = s_i32_0;
                                    ops::i64_store(vm, 0, l157, 0u32, l155)?;
                                    ops::i64_store(vm, 0, l157, 8u32, l156)?;
                                    l158 = l157;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l154, l158, host)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l160 = l2;
            l161 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l160, l161, host)?;
            l159 = s_i64_0;
            l162 = l159;
            l163 = l5;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l162, l163, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l164 = l0;
                    l165 = l159;
                    l166 = 1114112i64;
                    l167 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l168 = s_i32_0;
                    ops::i64_store(vm, 0, l168, 0u32, l166)?;
                    ops::i64_store(vm, 0, l168, 8u32, l167)?;
                    l169 = l168;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l164, l165, l169, host)?;
                    l170 = s_i32_0;
                    l171 = 1114629i64;
                    l172 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l173 = s_i32_0;
                    ops::i64_store(vm, 0, l173, 0u32, l171)?;
                    ops::i64_store(vm, 0, l173, 8u32, l172)?;
                    l174 = l173;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l170, l174, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l29 = 1i32;
                        } else {
                        }
                    }
                    l175 = l159;
                    l176 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l175, l176, host)?;
                    l159 = s_i64_0;
                } else {
                }
            }
            l177 = l28;
            l178 = 1116335i64;
            l179 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l180 = s_i32_0;
            ops::i64_store(vm, 0, l180, 0u32, l178)?;
            ops::i64_store(vm, 0, l180, 8u32, l179)?;
            l181 = l180;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l177, l181, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l182 = l159;
                    l183 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l182, l183, host)?;
                    l159 = s_i64_0;
                } else {
                }
            }
            l184 = l28;
            l185 = 1116329i64;
            l186 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l187 = s_i32_0;
            ops::i64_store(vm, 0, l187, 0u32, l185)?;
            ops::i64_store(vm, 0, l187, 8u32, l186)?;
            l188 = l187;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l184, l188, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l189 = l28;
                    l190 = 1116335i64;
                    l191 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l192 = s_i32_0;
                    ops::i64_store(vm, 0, l192, 0u32, l190)?;
                    ops::i64_store(vm, 0, l192, 8u32, l191)?;
                    l193 = l192;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l189, l193, host)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l194 = l28;
                            l195 = 1116336i64;
                            l196 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l197 = s_i32_0;
                            ops::i64_store(vm, 0, l197, 0u32, l195)?;
                            ops::i64_store(vm, 0, l197, 8u32, l196)?;
                            l198 = l197;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l194, l198, host)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l199 = l28;
                                    l200 = 1116342i64;
                                    l201 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l202 = s_i32_0;
                                    ops::i64_store(vm, 0, l202, 0u32, l200)?;
                                    ops::i64_store(vm, 0, l202, 8u32, l201)?;
                                    l203 = l202;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l199, l203, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l31 = 0i32;
                } else {
                }
            }
            l204 = l159;
            l205 = l5;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l204, l205, host)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    l206 = l0;
                    l207 = l159;
                    l208 = 1114112i64;
                    l209 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l210 = s_i32_0;
                    ops::i64_store(vm, 0, l210, 0u32, l208)?;
                    ops::i64_store(vm, 0, l210, 8u32, l209)?;
                    l211 = l210;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l206, l207, l211, host)?;
                    l212 = s_i32_0;
                    l213 = 1114428i64;
                    l214 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l215 = s_i32_0;
                    ops::i64_store(vm, 0, l215, 0u32, l213)?;
                    ops::i64_store(vm, 0, l215, 8u32, l214)?;
                    l216 = l215;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l212, l216, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l217 = s_i32_0;
            l218 = l0;
            l219 = l159;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l218, l219, host)?;
            l220 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l220, 0u32)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l220, 4u32)?;
                    l221 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l217, host)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l36 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l221, 0u32)?;
                            l32 = s_i32_0;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l221, 8u32)?;
                    l159 = s_i64_0;
                } else {
                }
            }
            l222 = 1i32;
            l223 = l29;
            l224 = l31;
            'blk_25: {
                if l36 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = l32;
                } else {
                    vm.deduct_1(host)?;
                    l225 = 0i64;
                    l226 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l227 = s_i32_0;
                    ops::i64_store(vm, 0, l227, 0u32, l225)?;
                    ops::i64_store(vm, 0, l227, 8u32, l226)?;
                    s_i32_0 = l227;
                }
            }
            l228 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l229 = s_i32_0;
            ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
            ops::i32_store(vm, 0, l229, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l229, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
            l230 = l229;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l231 = s_i32_0;
            ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
            ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
            l232 = l231;
            l233 = l159;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l234 = s_i32_0;
            ops::i32_store8(vm, 0, l234, 0u32, l222)?;
            ops::i32_store8(vm, 0, l234, 1u32, l223)?;
            ops::i32_store8(vm, 0, l234, 2u32, l224)?;
            ops::i32_store(vm, 0, l234, 4u32, l228)?;
            ops::i32_store(vm, 0, l234, 8u32, l230)?;
            ops::i32_store(vm, 0, l234, 12u32, l232)?;
            ops::i64_store(vm, 0, l234, 16u32, l233)?;
            l235 = l234;
            return Ok(l235);
        } else {
        }
    }
    l236 = 0i32;
    l237 = 0i32;
    l238 = 2i32;
    l239 = 0i64;
    l240 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l241 = s_i32_0;
    ops::i64_store(vm, 0, l241, 0u32, l239)?;
    ops::i64_store(vm, 0, l241, 8u32, l240)?;
    l242 = l241;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l243 = s_i32_0;
    ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
    ops::i32_store(vm, 0, l243, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l243, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
    l244 = l243;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l245 = s_i32_0;
    ops::i32_store(vm, 0, l245, 0u32, ops::i32_add(l245, 16i32))?;
    ops::i32_store(vm, 0, l245, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l245, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l245, 12u32, 1i32)?;
    l246 = l245;
    l247 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l248 = s_i32_0;
    ops::i32_store8(vm, 0, l248, 0u32, l236)?;
    ops::i32_store8(vm, 0, l248, 1u32, l237)?;
    ops::i32_store8(vm, 0, l248, 2u32, l238)?;
    ops::i32_store(vm, 0, l248, 4u32, l242)?;
    ops::i32_store(vm, 0, l248, 8u32, l244)?;
    ops::i32_store(vm, 0, l248, 12u32, l246)?;
    ops::i64_store(vm, 0, l248, 16u32, l247)?;
    l249 = l248;
    return Ok(l249);
    }

    #[inline(never)]
    pub fn f_c2721dcee946(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l3;
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l7, l11, host)?;
            l12 = s_i32_0;
            l13 = l12;
            l14 = 1114367i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l17, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l18 = l3;
                    l19 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l18, l19, host)?;
                    l3 = s_i64_0;
                    l20 = l3;
                    l21 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l20, l21, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l3 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l22 = l12;
            l23 = 1116689i64;
            l24 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l26, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    return Ok(l27);
                } else {
                }
            }
            l28 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l28, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l29 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l29, host)?;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l30 = l0;
                    l31 = l3;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l30, l31, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l32 = l12;
            l33 = 1114382i64;
            l34 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l32, l36, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l37 = l0;
                    l38 = l3;
                    l39 = 1114382i64;
                    l40 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    l43 = 1114383i64;
                    l44 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i64_store(vm, 0, l45, 0u32, l43)?;
                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 10usize, l37, l38, l42, l46, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l47 = l12;
            l48 = 1114372i64;
            l49 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l47, l51, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l52 = l0;
                    l53 = l3;
                    l54 = 1114372i64;
                    l55 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    l58 = 1114373i64;
                    l59 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    l61 = l60;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 10usize, l52, l53, l57, l61, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l62 = l12;
            l63 = 1114315i64;
            l64 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i64_store(vm, 0, l65, 0u32, l63)?;
            ops::i64_store(vm, 0, l65, 8u32, l64)?;
            vm.deduct_1(host)?;
            l66 = l65;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l62, l66, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l67 = l3;
                    l68 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l67, l68, host)?;
                    l3 = s_i64_0;
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            l69 = l3;
                            l70 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l69, l70, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_11;
                            }
                            l71 = l0;
                            l72 = l3;
                            l73 = 1114112i64;
                            l74 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l75 = s_i32_0;
                            ops::i64_store(vm, 0, l75, 0u32, l73)?;
                            ops::i64_store(vm, 0, l75, 8u32, l74)?;
                            l76 = l75;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l71, l72, l76, host)?;
                            l77 = s_i32_0;
                            l78 = l3;
                            l79 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l78, l79, host)?;
                            l3 = s_i64_0;
                            l80 = l77;
                            l81 = 1114316i64;
                            l82 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l83 = s_i32_0;
                            ops::i64_store(vm, 0, l83, 0u32, l81)?;
                            ops::i64_store(vm, 0, l83, 8u32, l82)?;
                            l84 = l83;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l80, l84, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    break 'blk_11;
                                } else {
                                }
                            }
                            continue 'blk_12;
                            break 'blk_12;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l85 = l3;
            l86 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l85, l86, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l87 = 0i32;
    return Ok(l87);
    }

    #[inline(never)]
    pub fn f_28357c208545(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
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
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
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
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
    let mut l170: i64 = 0i64;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i64 = 0i64;
    let mut l192: i64 = 0i64;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i64 = 0i64;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i64 = 0i64;
    let mut l208: i64 = 0i64;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i64 = 0i64;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l6 = l5;
            l7 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l8 = l0;
            l9 = l5;
            l10 = 1114112i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l8, l9, l13, host)?;
            l14 = s_i32_0;
            l15 = l14;
            l16 = 1114367i64;
            l17 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l19, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l20 = l5;
                    l21 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l20, l21, host)?;
                    l5 = s_i64_0;
                    l22 = l5;
                    l23 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l22, l23, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l24 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l24, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l25 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l25, host)?;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l26 = l0;
                    l27 = l5;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l26, l27, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l28 = l14;
            l29 = 1114315i64;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l28, l32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l33 = l5;
                    l34 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l33, l34, host)?;
                    l5 = s_i64_0;
                    'blk_8: {
                        'blk_9: loop {
                            vm.deduct_1(host)?;
                            l35 = l5;
                            l36 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l35, l36, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_8;
                            }
                            l37 = l0;
                            l38 = l5;
                            l39 = 1114112i64;
                            l40 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i64_store(vm, 0, l41, 0u32, l39)?;
                            ops::i64_store(vm, 0, l41, 8u32, l40)?;
                            l42 = l41;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l37, l38, l42, host)?;
                            l43 = s_i32_0;
                            l44 = l5;
                            l45 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l44, l45, host)?;
                            l5 = s_i64_0;
                            l46 = l43;
                            l47 = 1114316i64;
                            l48 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l49 = s_i32_0;
                            ops::i64_store(vm, 0, l49, 0u32, l47)?;
                            ops::i64_store(vm, 0, l49, 8u32, l48)?;
                            l50 = l49;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l46, l50, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            continue 'blk_9;
                            break 'blk_9;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l51 = l14;
            l52 = 1114382i64;
            l53 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i64_store(vm, 0, l54, 0u32, l52)?;
            ops::i64_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l51, l55, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l56 = l0;
                    l57 = l5;
                    l58 = 1114382i64;
                    l59 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    l61 = l60;
                    l62 = 1114383i64;
                    l63 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                    l65 = l64;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 11usize, l56, l57, l61, l65, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l66 = l14;
            l67 = 1114372i64;
            l68 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i64_store(vm, 0, l69, 0u32, l67)?;
            ops::i64_store(vm, 0, l69, 8u32, l68)?;
            l70 = l69;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l66, l70, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l71 = l0;
                    l72 = l5;
                    l73 = 1114372i64;
                    l74 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    l76 = l75;
                    l77 = 1114373i64;
                    l78 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l79 = s_i32_0;
                    ops::i64_store(vm, 0, l79, 0u32, l77)?;
                    ops::i64_store(vm, 0, l79, 8u32, l78)?;
                    l80 = l79;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 11usize, l71, l72, l76, l80, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l81 = l14;
            l82 = 1116333i64;
            l83 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l84 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l84, 0u32, l82)?;
            ops::i64_store(vm, 0, l84, 8u32, l83)?;
            l85 = l84;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l81, l85, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l86 = l14;
                    l87 = 1116335i64;
                    l88 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l89 = s_i32_0;
                    ops::i64_store(vm, 0, l89, 0u32, l87)?;
                    ops::i64_store(vm, 0, l89, 8u32, l88)?;
                    l90 = l89;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l86, l90, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l91 = l14;
                            l92 = 1116336i64;
                            l93 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l94 = s_i32_0;
                            ops::i64_store(vm, 0, l94, 0u32, l92)?;
                            ops::i64_store(vm, 0, l94, 8u32, l93)?;
                            l95 = l94;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l91, l95, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l96 = l14;
                                    l97 = 1116342i64;
                                    l98 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i64_store(vm, 0, l99, 0u32, l97)?;
                                    ops::i64_store(vm, 0, l99, 8u32, l98)?;
                                    l100 = l99;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l96, l100, host)?;
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l101 = l14;
                                            l102 = 1116786i64;
                                            l103 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l104 = s_i32_0;
                                            ops::i64_store(vm, 0, l104, 0u32, l102)?;
                                            ops::i64_store(vm, 0, l104, 8u32, l103)?;
                                            l105 = l104;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l101, l105, host)?;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l106 = l14;
                                                    l107 = 1116787i64;
                                                    l108 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l109 = s_i32_0;
                                                    ops::i64_store(vm, 0, l109, 0u32, l107)?;
                                                    ops::i64_store(vm, 0, l109, 8u32, l108)?;
                                                    l110 = l109;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l106, l110, host)?;
                                                    'blk_18: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l111 = l14;
                                                            l112 = 1116788i64;
                                                            l113 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l114 = s_i32_0;
                                                            ops::i64_store(vm, 0, l114, 0u32, l112)?;
                                                            ops::i64_store(vm, 0, l114, 8u32, l113)?;
                                                            l115 = l114;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l111, l115, host)?;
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
            'blk_19: {
                if s_i32_0 != 0 {
                    l4 = 1i32;
                } else {
                }
            }
            l116 = l14;
            l117 = 1116311i64;
            l118 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i64_store(vm, 0, l119, 0u32, l117)?;
            ops::i64_store(vm, 0, l119, 8u32, l118)?;
            l120 = l119;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l116, l120, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l121 = l14;
                    l122 = 1116312i64;
                    l123 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l124 = s_i32_0;
                    ops::i64_store(vm, 0, l124, 0u32, l122)?;
                    ops::i64_store(vm, 0, l124, 8u32, l123)?;
                    l125 = l124;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l121, l125, host)?;
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l126 = l5;
                    l127 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l126, l127, host)?;
                    l128 = s_i64_0;
                    l129 = l128;
                    l130 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l129, l130, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            l131 = l0;
                            l132 = l128;
                            l133 = 1114112i64;
                            l134 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l135 = s_i32_0;
                            ops::i64_store(vm, 0, l135, 0u32, l133)?;
                            ops::i64_store(vm, 0, l135, 8u32, l134)?;
                            l136 = l135;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l131, l132, l136, host)?;
                            l137 = s_i32_0;
                            l138 = 1114428i64;
                            l139 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l140 = s_i32_0;
                            ops::i64_store(vm, 0, l140, 0u32, l138)?;
                            ops::i64_store(vm, 0, l140, 8u32, l139)?;
                            l141 = l140;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l137, l141, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_23: {
                        if s_i32_0 != 0 {
                            l142 = l0;
                            l143 = l128;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l142, l143, host)?;
                            l144 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l144, 0u32)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l144, 4u32)?;
                                    l145 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    l146 = l3;
                                    s_i32_0 = ops::i32_load(vm, 0, l145, 0u32)?;
                                    l147 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l146, l147, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                    l148 = l14;
                    l149 = 1116315i64;
                    l150 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l151 = s_i32_0;
                    ops::i64_store(vm, 0, l151, 0u32, l149)?;
                    ops::i64_store(vm, 0, l151, 8u32, l150)?;
                    l152 = l151;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l148, l152, host)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l153 = l14;
                            l154 = 1116329i64;
                            l155 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l156 = s_i32_0;
                            ops::i64_store(vm, 0, l156, 0u32, l154)?;
                            ops::i64_store(vm, 0, l156, 8u32, l155)?;
                            l157 = l156;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l153, l157, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l158 = l14;
                                    l159 = 1116336i64;
                                    l160 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l161 = s_i32_0;
                                    ops::i64_store(vm, 0, l161, 0u32, l159)?;
                                    ops::i64_store(vm, 0, l161, 8u32, l160)?;
                                    l162 = l161;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l158, l162, host)?;
                                    'blk_27: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l163 = l14;
                                            l164 = 1116342i64;
                                            l165 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l166 = s_i32_0;
                                            vm.deduct_1(host)?;
                                            ops::i64_store(vm, 0, l166, 0u32, l164)?;
                                            ops::i64_store(vm, 0, l166, 8u32, l165)?;
                                            l167 = l166;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l163, l167, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    'blk_28: {
                        if s_i32_0 != 0 {
                            l168 = l5;
                            l169 = 2i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l168, l169, host)?;
                            l170 = s_i64_0;
                            vm.deduct_1(host)?;
                            l171 = l170;
                            l172 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l171, l172, host)?;
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    l173 = l0;
                                    l174 = l170;
                                    l175 = 1114112i64;
                                    l176 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l177 = s_i32_0;
                                    ops::i64_store(vm, 0, l177, 0u32, l175)?;
                                    ops::i64_store(vm, 0, l177, 8u32, l176)?;
                                    l178 = l177;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l173, l174, l178, host)?;
                                    l179 = s_i32_0;
                                    l180 = 1114428i64;
                                    l181 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l182 = s_i32_0;
                                    ops::i64_store(vm, 0, l182, 0u32, l180)?;
                                    ops::i64_store(vm, 0, l182, 8u32, l181)?;
                                    l183 = l182;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l179, l183, host)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    l184 = l0;
                                    l185 = l170;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l184, l185, host)?;
                                    l186 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l186, 0u32)?;
                                    'blk_31: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l186, 4u32)?;
                                            l187 = s_i32_0;
                                            l188 = l3;
                                            s_i32_0 = ops::i32_load(vm, 0, l187, 0u32)?;
                                            l189 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l188, l189, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                            l190 = l14;
                            l191 = 1116335i64;
                            l192 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l193 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l193, 0u32, l191)?;
                            ops::i64_store(vm, 0, l193, 8u32, l192)?;
                            l194 = l193;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l190, l194, host)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    l195 = l5;
                                    l196 = 3i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l195, l196, host)?;
                                    l197 = s_i64_0;
                                    l198 = l197;
                                    l199 = l2;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l198, l199, host)?;
                                    'blk_33: {
                                        if s_i32_0 != 0 {
                                            l200 = l0;
                                            l201 = l197;
                                            l202 = 1114112i64;
                                            l203 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l204 = s_i32_0;
                                            ops::i64_store(vm, 0, l204, 0u32, l202)?;
                                            ops::i64_store(vm, 0, l204, 8u32, l203)?;
                                            l205 = l204;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l200, l201, l205, host)?;
                                            l206 = s_i32_0;
                                            l207 = 1114428i64;
                                            l208 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l209 = s_i32_0;
                                            ops::i64_store(vm, 0, l209, 0u32, l207)?;
                                            ops::i64_store(vm, 0, l209, 8u32, l208)?;
                                            l210 = l209;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l206, l210, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            l211 = l0;
                                            l212 = l197;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l211, l212, host)?;
                                            l213 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l213, 0u32)?;
                                            'blk_35: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l213, 4u32)?;
                                                    l214 = s_i32_0;
                                                    l215 = l3;
                                                    s_i32_0 = ops::i32_load(vm, 0, l214, 0u32)?;
                                                    l216 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l215, l216, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                    }
                }
            }
            l217 = l5;
            vm.deduct_1(host)?;
            l218 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l217, l218, host)?;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l3, host)?;
    l219 = s_i32_0;
    l220 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l221 = s_i32_0;
    ops::i32_store(vm, 0, l221, 0u32, l219)?;
    ops::i32_store8(vm, 0, l221, 4u32, l220)?;
    l222 = l221;
    return Ok(l222);
    }

    #[inline(never)]
    pub fn f_5d3a95a1b538(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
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
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l4 = l0;
            l5 = 0i64;
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, l5, l9, host)?;
            l10 = s_i32_0;
            l11 = 1116315i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l14, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l15 = l0;
            return Ok(l15);
        } else {
        }
    }
    l16 = 2i64;
    l17 = l0;
    l18 = l16;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l17, l18, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
            l20 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
            l16 = s_i64_0;
        } else {
            l21 = l0;
            return Ok(l21);
        }
    }
    l22 = l0;
    l23 = l16;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l22, l23, host)?;
    l16 = s_i64_0;
    l24 = l16;
    l25 = l1;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l24, l25, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l26 = l0;
            l27 = l16;
            l28 = 1114112i64;
            l29 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l26, l27, l31, host)?;
            l32 = s_i32_0;
            l33 = 1114382i64;
            l34 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l32, l36, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l37 = l0;
            return Ok(l37);
        } else {
        }
    }
    l38 = l0;
    l39 = l16;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l38, l39, host)?;
    l40 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l40, 8u32)?;
    l16 = s_i64_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            l41 = l16;
            l42 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l41, l42, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_6;
            }
            l43 = l0;
            l44 = l16;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l43, l44, host)?;
            l16 = s_i64_0;
            l45 = l16;
            l46 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l45, l46, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l47 = l0;
                    l48 = l16;
                    l49 = 1114112i64;
                    l50 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l47, l48, l52, host)?;
                    l53 = s_i32_0;
                    l54 = 1116317i64;
                    l55 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l53, l57, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    break 'blk_6;
                } else {
                }
            }
            l58 = l0;
            l59 = l16;
            l60 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l59, l60, host)?;
            l61 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l58, l61, host)?;
            l16 = s_i64_0;
            l62 = l16;
            l63 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l62, l63, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l64 = l0;
                    l65 = l16;
                    l66 = 1114112i64;
                    l67 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l64, l65, l69, host)?;
                    l70 = s_i32_0;
                    l71 = 1114382i64;
                    l72 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i64_store(vm, 0, l73, 0u32, l71)?;
                    ops::i64_store(vm, 0, l73, 8u32, l72)?;
                    l74 = l73;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l70, l74, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l75 = l0;
                    return Ok(l75);
                } else {
                }
            }
            l76 = l0;
            l77 = l16;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l76, l77, host)?;
            l78 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l78, 8u32)?;
            l16 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l79 = l0;
    l80 = l16;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l79, l80, host)?;
    l16 = s_i64_0;
    l81 = l16;
    l82 = l1;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l81, l82, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l83 = l0;
            l84 = l16;
            l85 = 1114112i64;
            l86 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i64_store(vm, 0, l87, 0u32, l85)?;
            ops::i64_store(vm, 0, l87, 8u32, l86)?;
            l88 = l87;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l83, l84, l88, host)?;
            l89 = s_i32_0;
            l90 = 1116318i64;
            l91 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i64_store(vm, 0, l92, 0u32, l90)?;
            ops::i64_store(vm, 0, l92, 8u32, l91)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l89, l93, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l94 = l0;
            return Ok(l94);
        } else {
        }
    }
    l95 = l16;
    l96 = l95;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            l97 = l96;
            l98 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l97, l98, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l99 = l0;
                    l100 = l96;
                    l101 = 1114112i64;
                    l102 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i64_store(vm, 0, l103, 0u32, l101)?;
                    ops::i64_store(vm, 0, l103, 8u32, l102)?;
                    l104 = l103;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l99, l100, l104, host)?;
                    l105 = s_i32_0;
                    l106 = 1116318i64;
                    l107 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i64_store(vm, 0, l108, 0u32, l106)?;
                    ops::i64_store(vm, 0, l108, 8u32, l107)?;
                    l109 = l108;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l105, l109, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_14;
            }
            l110 = l0;
            l111 = l96;
            l112 = 1116318i64;
            l113 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i64_store(vm, 0, l114, 0u32, l112)?;
            ops::i64_store(vm, 0, l114, 8u32, l113)?;
            l115 = l114;
            l116 = 1116319i64;
            l117 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l118 = s_i32_0;
            ops::i64_store(vm, 0, l118, 0u32, l116)?;
            ops::i64_store(vm, 0, l118, 8u32, l117)?;
            l119 = l118;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 13usize, l110, l111, l115, l119, host)?;
            l96 = s_i64_0;
            l120 = l0;
            l121 = l96;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l120, l121, host)?;
            l96 = s_i64_0;
            continue 'blk_15;
            break 'blk_15;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 14usize, l1, host)?;
    l122 = s_i32_0;
    l123 = l0;
    l124 = 0i64;
    l125 = l95;
    l126 = l124;
    l127 = l125;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l126, l127, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l128 = l125;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l123, host)?;
            l129 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l128, l129, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_18: {
        if s_i32_0 != 0 {
            l130 = 1i32;
            l131 = l123;
            l132 = l124;
            vm.deduct_1(host)?;
            l133 = l125;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l131, l132, l133, host)?;
            l134 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l135 = s_i32_0;
            ops::i32_store8(vm, 0, l135, 0u32, l130)?;
            ops::i32_store(vm, 0, l135, 4u32, l134)?;
            s_i32_0 = l135;
        } else {
            l136 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l137 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            l138 = l137;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l139 = s_i32_0;
            ops::i32_store8(vm, 0, l139, 0u32, l136)?;
            ops::i32_store(vm, 0, l139, 4u32, l138)?;
            s_i32_0 = l139;
        }
    }
    l140 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l140, 0u32)?;
    'blk_19: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l140, 4u32)?;
            l141 = s_i32_0;
            l142 = l122;
            l143 = l141;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l142, l143, host)?;
        } else {
        }
    }
    l144 = l0;
    l145 = l96;
    l146 = l1;
    l147 = l145;
    l148 = l146;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l147, l148, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            l149 = l146;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l144, host)?;
            l150 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l149, l150, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_21: {
        if s_i32_0 != 0 {
            l151 = 1i32;
            l152 = l144;
            l153 = l145;
            l154 = l146;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l152, l153, l154, host)?;
            l155 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l156 = s_i32_0;
            ops::i32_store8(vm, 0, l156, 0u32, l151)?;
            ops::i32_store(vm, 0, l156, 4u32, l155)?;
            s_i32_0 = l156;
        } else {
            l157 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l158 = s_i32_0;
            ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
            ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
            l159 = l158;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l160 = s_i32_0;
            ops::i32_store8(vm, 0, l160, 0u32, l157)?;
            ops::i32_store(vm, 0, l160, 4u32, l159)?;
            s_i32_0 = l160;
        }
    }
    l161 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l161, 0u32)?;
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l161, 4u32)?;
            l162 = s_i32_0;
            l163 = l122;
            l164 = l162;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l163, l164, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l122, host)?;
    l165 = s_i32_0;
    return Ok(l165);
    }

    #[inline(never)]
    pub fn f_993432b15c46(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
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
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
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
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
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
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i64 = 0i64;
    let mut l170: i64 = 0i64;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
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
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i64 = 0i64;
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
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i64 = 0i64;
    let mut l233: i64 = 0i64;
    let mut l234: i32 = 0i32;
    let mut l235: i64 = 0i64;
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i64 = 0i64;
    let mut l246: i64 = 0i64;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i64 = 0i64;
    let mut l251: i64 = 0i64;
    let mut l252: i64 = 0i64;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i64 = 0i64;
    let mut l260: i64 = 0i64;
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
    let mut l277: i64 = 0i64;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i64 = 0i64;
    let mut l285: i64 = 0i64;
    let mut l286: i64 = 0i64;
    let mut l287: i32 = 0i32;
    let mut l288: i64 = 0i64;
    let mut l289: i64 = 0i64;
    let mut l290: i64 = 0i64;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i64 = 0i64;
    let mut l296: i64 = 0i64;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i64 = 0i64;
    let mut l300: i64 = 0i64;
    let mut l301: i32 = 0i32;
    let mut l302: i64 = 0i64;
    let mut l303: i64 = 0i64;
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
    let mut l329: i64 = 0i64;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i64 = 0i64;
    let mut l333: i64 = 0i64;
    let mut l334: i64 = 0i64;
    let mut l335: i64 = 0i64;
    let mut l336: i32 = 0i32;
    let mut l337: i64 = 0i64;
    let mut l338: i64 = 0i64;
    let mut l339: i64 = 0i64;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i64 = 0i64;
    let mut l344: i64 = 0i64;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i64 = 0i64;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i64 = 0i64;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i64 = 0i64;
    let mut l355: i64 = 0i64;
    let mut l356: i32 = 0i32;
    let mut l357: i64 = 0i64;
    let mut l358: i64 = 0i64;
    let mut l359: i64 = 0i64;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i64 = 0i64;
    let mut l364: i64 = 0i64;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i64 = 0i64;
    let mut l368: i64 = 0i64;
    let mut l369: i32 = 0i32;
    let mut l370: i64 = 0i64;
    let mut l371: i32 = 0i32;
    let mut l372: i64 = 0i64;
    let mut l373: i64 = 0i64;
    let mut l374: i64 = 0i64;
    let mut l375: i32 = 0i32;
    let mut l376: i64 = 0i64;
    let mut l377: i64 = 0i64;
    let mut l378: i32 = 0i32;
    let mut l379: i32 = 0i32;
    let mut l380: i32 = 0i32;
    let mut l381: i64 = 0i64;
    let mut l382: i64 = 0i64;
    let mut l383: i64 = 0i64;
    let mut l384: i64 = 0i64;
    let mut l385: i32 = 0i32;
    let mut l386: i32 = 0i32;
    let mut l387: i64 = 0i64;
    let mut l388: i64 = 0i64;
    let mut l389: i32 = 0i32;
    let mut l390: i32 = 0i32;
    let mut l391: i32 = 0i32;
    let mut l392: i32 = 0i32;
    let mut l393: i32 = 0i32;
    let mut l394: i32 = 0i32;
    let mut l395: i64 = 0i64;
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
    let mut l407: i64 = 0i64;
    let mut l408: i32 = 0i32;
    let mut l409: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l4 = s_i64_0;
    l5 = l0;
    l6 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l5, l6, host)?;
    l7 = s_i64_0;
    l8 = l7;
    l9 = l4;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l10 = 0i32;
            l11 = 0i32;
            l12 = 0i32;
            l13 = 1i32;
            l14 = 0i32;
            l15 = 0i64;
            l16 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l11)?;
            ops::i32_store8(vm, 0, l31, 1u32, l12)?;
            ops::i32_store8(vm, 0, l31, 2u32, l13)?;
            ops::i32_store8(vm, 0, l31, 3u32, l14)?;
            ops::i32_store(vm, 0, l31, 4u32, l18)?;
            ops::i32_store(vm, 0, l31, 8u32, l20)?;
            ops::i32_store(vm, 0, l31, 12u32, l22)?;
            ops::i32_store(vm, 0, l31, 16u32, l24)?;
            ops::i32_store(vm, 0, l31, 20u32, l26)?;
            ops::i32_store(vm, 0, l31, 24u32, l28)?;
            ops::i32_store(vm, 0, l31, 28u32, l30)?;
            l32 = l31;
            l33 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l10)?;
            ops::i32_store(vm, 0, l34, 4u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            return Ok(l35);
        } else {
        }
    }
    l36 = l0;
    l37 = l7;
    l38 = 1114112i64;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l36, l37, l41, host)?;
    l42 = s_i32_0;
    l43 = 0i32;
    l45 = 1116305i64;
    l46 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    l44 = l47;
    vm.deduct_1(host)?;
    l48 = l42;
    l49 = 1116333i64;
    l50 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l51 = s_i32_0;
    ops::i64_store(vm, 0, l51, 0u32, l49)?;
    ops::i64_store(vm, 0, l51, 8u32, l50)?;
    l52 = l51;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l48, l52, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l43 = 1i32;
            l53 = 1116334i64;
            l54 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i64_store(vm, 0, l55, 0u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            l44 = l55;
        } else {
            l56 = l42;
            l57 = 1116304i64;
            l58 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i64_store(vm, 0, l59, 0u32, l57)?;
            ops::i64_store(vm, 0, l59, 8u32, l58)?;
            l60 = l59;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l56, l60, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l61 = 0i32;
                    l62 = 0i32;
                    l63 = 0i32;
                    l64 = 1i32;
                    l65 = 0i32;
                    l66 = 0i64;
                    l67 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    l71 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    l73 = l72;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    l75 = l74;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    l77 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    l79 = l78;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    l81 = l80;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store8(vm, 0, l82, 0u32, l62)?;
                    ops::i32_store8(vm, 0, l82, 1u32, l63)?;
                    ops::i32_store8(vm, 0, l82, 2u32, l64)?;
                    ops::i32_store8(vm, 0, l82, 3u32, l65)?;
                    ops::i32_store(vm, 0, l82, 4u32, l69)?;
                    ops::i32_store(vm, 0, l82, 8u32, l71)?;
                    ops::i32_store(vm, 0, l82, 12u32, l73)?;
                    ops::i32_store(vm, 0, l82, 16u32, l75)?;
                    ops::i32_store(vm, 0, l82, 20u32, l77)?;
                    ops::i32_store(vm, 0, l82, 24u32, l79)?;
                    ops::i32_store(vm, 0, l82, 28u32, l81)?;
                    l83 = l82;
                    l84 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store8(vm, 0, l85, 0u32, l61)?;
                    ops::i32_store(vm, 0, l85, 4u32, l83)?;
                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                    l86 = l85;
                    return Ok(l86);
                } else {
                }
            }
        }
    }
    l87 = l0;
    l88 = l7;
    l89 = l42;
    l90 = l44;
    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l87, l88, l89, l90, host)?;
    l91 = s_i64_0;
    l92 = l0;
    l93 = l7;
    vm.deduct_1(host)?;
    l94 = l91;
    l95 = l93;
    l96 = l94;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l95, l96, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l97 = l94;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l92, host)?;
            l98 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l97, l98, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l99 = 1i32;
            l100 = l92;
            l101 = l93;
            l102 = l94;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l100, l101, l102, host)?;
            l103 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l104 = s_i32_0;
            ops::i32_store8(vm, 0, l104, 0u32, l99)?;
            ops::i32_store(vm, 0, l104, 4u32, l103)?;
            s_i32_0 = l104;
        } else {
            l105 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            l107 = l106;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l108 = s_i32_0;
            ops::i32_store8(vm, 0, l108, 0u32, l105)?;
            ops::i32_store(vm, 0, l108, 4u32, l107)?;
            s_i32_0 = l108;
        }
    }
    l109 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l109, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l109, 4u32)?;
            l110 = s_i32_0;
            s_i32_0 = l110;
        } else {
            l111 = 0i32;
            l112 = 0i32;
            l113 = 0i32;
            l114 = 1i32;
            l115 = 0i32;
            l116 = 0i64;
            l117 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l118 = s_i32_0;
            ops::i64_store(vm, 0, l118, 0u32, l116)?;
            ops::i64_store(vm, 0, l118, 8u32, l117)?;
            l119 = l118;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            l121 = l120;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l122 = s_i32_0;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            l123 = l122;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            l125 = l124;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l126 = s_i32_0;
            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
            ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
            l127 = l126;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l128 = s_i32_0;
            ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
            ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
            l129 = l128;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            l131 = l130;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l132 = s_i32_0;
            ops::i32_store8(vm, 0, l132, 0u32, l112)?;
            ops::i32_store8(vm, 0, l132, 1u32, l113)?;
            ops::i32_store8(vm, 0, l132, 2u32, l114)?;
            ops::i32_store8(vm, 0, l132, 3u32, l115)?;
            ops::i32_store(vm, 0, l132, 4u32, l119)?;
            ops::i32_store(vm, 0, l132, 8u32, l121)?;
            ops::i32_store(vm, 0, l132, 12u32, l123)?;
            ops::i32_store(vm, 0, l132, 16u32, l125)?;
            ops::i32_store(vm, 0, l132, 20u32, l127)?;
            ops::i32_store(vm, 0, l132, 24u32, l129)?;
            ops::i32_store(vm, 0, l132, 28u32, l131)?;
            l133 = l132;
            l134 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l135 = s_i32_0;
            ops::i32_store8(vm, 0, l135, 0u32, l111)?;
            ops::i32_store(vm, 0, l135, 4u32, l133)?;
            ops::i64_store(vm, 0, l135, 8u32, l134)?;
            l136 = l135;
            return Ok(l136);
        }
    }
    l137 = s_i32_0;
    l139 = l0;
    l140 = l7;
    l141 = 1i64;
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l140, l141, host)?;
    l142 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l139, l142, host)?;
    l138 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l144 = s_i32_0;
    ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
    ops::i32_store(vm, 0, l144, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l144, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
    l143 = l144;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l146 = s_i32_0;
    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
    ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
    l145 = l146;
    l147 = l138;
    l148 = l91;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l147, l148, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l149 = l0;
            l150 = l138;
            l151 = 1114112i64;
            l152 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l153 = s_i32_0;
            ops::i64_store(vm, 0, l153, 0u32, l151)?;
            ops::i64_store(vm, 0, l153, 8u32, l152)?;
            l154 = l153;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l149, l150, l154, host)?;
            l155 = s_i32_0;
            l156 = 1114428i64;
            l157 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l158 = s_i32_0;
            ops::i64_store(vm, 0, l158, 0u32, l156)?;
            ops::i64_store(vm, 0, l158, 8u32, l157)?;
            l159 = l158;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l155, l159, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l160 = l138;
                    l161 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l160, l161, host)?;
                    l138 = s_i64_0;
                } else {
                    l162 = l0;
                    l163 = l138;
                    l164 = 1114112i64;
                    l165 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l166 = s_i32_0;
                    ops::i64_store(vm, 0, l166, 0u32, l164)?;
                    ops::i64_store(vm, 0, l166, 8u32, l165)?;
                    l167 = l166;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l162, l163, l167, host)?;
                    l168 = s_i32_0;
                    l169 = 1116306i64;
                    l170 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l171 = s_i32_0;
                    ops::i64_store(vm, 0, l171, 0u32, l169)?;
                    ops::i64_store(vm, 0, l171, 8u32, l170)?;
                    l172 = l171;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l168, l172, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l173 = l0;
                            l174 = l138;
                            l175 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l174, l175, host)?;
                            l176 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l173, l176, host)?;
                            l177 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l177, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l178 = 0i32;
                                    l179 = 0i32;
                                    l180 = 0i32;
                                    l181 = 1i32;
                                    l182 = 0i32;
                                    l183 = 0i64;
                                    l184 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l185 = s_i32_0;
                                    ops::i64_store(vm, 0, l185, 0u32, l183)?;
                                    ops::i64_store(vm, 0, l185, 8u32, l184)?;
                                    l186 = l185;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l187 = s_i32_0;
                                    ops::i32_store(vm, 0, l187, 0u32, ops::i32_add(l187, 16i32))?;
                                    ops::i32_store(vm, 0, l187, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l187, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l187, 12u32, 1i32)?;
                                    l188 = l187;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l189 = s_i32_0;
                                    ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
                                    ops::i32_store(vm, 0, l189, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l189, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
                                    l190 = l189;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l191 = s_i32_0;
                                    ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                                    ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                                    l192 = l191;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l193 = s_i32_0;
                                    ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
                                    ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
                                    l194 = l193;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l195 = s_i32_0;
                                    ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
                                    ops::i32_store(vm, 0, l195, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l195, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
                                    l196 = l195;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l197 = s_i32_0;
                                    ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
                                    ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
                                    l198 = l197;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                                    l199 = s_i32_0;
                                    ops::i32_store8(vm, 0, l199, 0u32, l179)?;
                                    ops::i32_store8(vm, 0, l199, 1u32, l180)?;
                                    ops::i32_store8(vm, 0, l199, 2u32, l181)?;
                                    ops::i32_store8(vm, 0, l199, 3u32, l182)?;
                                    ops::i32_store(vm, 0, l199, 4u32, l186)?;
                                    ops::i32_store(vm, 0, l199, 8u32, l188)?;
                                    ops::i32_store(vm, 0, l199, 12u32, l190)?;
                                    ops::i32_store(vm, 0, l199, 16u32, l192)?;
                                    ops::i32_store(vm, 0, l199, 20u32, l194)?;
                                    ops::i32_store(vm, 0, l199, 24u32, l196)?;
                                    ops::i32_store(vm, 0, l199, 28u32, l198)?;
                                    l200 = l199;
                                    l201 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l202 = s_i32_0;
                                    ops::i32_store8(vm, 0, l202, 0u32, l178)?;
                                    ops::i32_store(vm, 0, l202, 4u32, l200)?;
                                    ops::i64_store(vm, 0, l202, 8u32, l201)?;
                                    l203 = l202;
                                    return Ok(l203);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l177, 4u32)?;
                            l145 = s_i32_0;
                            l204 = l145;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l204, host)?;
                            l143 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l177, 8u32)?;
                            l138 = s_i64_0;
                        } else {
                            l205 = 0i32;
                            l206 = 0i32;
                            l207 = 0i32;
                            l208 = 1i32;
                            l209 = 0i32;
                            l210 = 0i64;
                            l211 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l212 = s_i32_0;
                            ops::i64_store(vm, 0, l212, 0u32, l210)?;
                            ops::i64_store(vm, 0, l212, 8u32, l211)?;
                            l213 = l212;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l214 = s_i32_0;
                            ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
                            ops::i32_store(vm, 0, l214, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l214, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
                            l215 = l214;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l216 = s_i32_0;
                            ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
                            ops::i32_store(vm, 0, l216, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l216, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
                            l217 = l216;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l218 = s_i32_0;
                            ops::i32_store(vm, 0, l218, 0u32, ops::i32_add(l218, 16i32))?;
                            ops::i32_store(vm, 0, l218, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l218, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l218, 12u32, 1i32)?;
                            l219 = l218;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l220 = s_i32_0;
                            ops::i32_store(vm, 0, l220, 0u32, ops::i32_add(l220, 16i32))?;
                            ops::i32_store(vm, 0, l220, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l220, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l220, 12u32, 1i32)?;
                            l221 = l220;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l222 = s_i32_0;
                            ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
                            ops::i32_store(vm, 0, l222, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l222, 8u32, 0i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
                            l223 = l222;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l224 = s_i32_0;
                            ops::i32_store(vm, 0, l224, 0u32, ops::i32_add(l224, 16i32))?;
                            ops::i32_store(vm, 0, l224, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l224, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l224, 12u32, 1i32)?;
                            l225 = l224;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                            l226 = s_i32_0;
                            ops::i32_store8(vm, 0, l226, 0u32, l206)?;
                            ops::i32_store8(vm, 0, l226, 1u32, l207)?;
                            ops::i32_store8(vm, 0, l226, 2u32, l208)?;
                            ops::i32_store8(vm, 0, l226, 3u32, l209)?;
                            ops::i32_store(vm, 0, l226, 4u32, l213)?;
                            ops::i32_store(vm, 0, l226, 8u32, l215)?;
                            ops::i32_store(vm, 0, l226, 12u32, l217)?;
                            ops::i32_store(vm, 0, l226, 16u32, l219)?;
                            ops::i32_store(vm, 0, l226, 20u32, l221)?;
                            ops::i32_store(vm, 0, l226, 24u32, l223)?;
                            ops::i32_store(vm, 0, l226, 28u32, l225)?;
                            l227 = l226;
                            l228 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l229 = s_i32_0;
                            ops::i32_store8(vm, 0, l229, 0u32, l205)?;
                            ops::i32_store(vm, 0, l229, 4u32, l227)?;
                            ops::i64_store(vm, 0, l229, 8u32, l228)?;
                            l230 = l229;
                            return Ok(l230);
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, 4i64, host)?;
    l231 = s_i32_0;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            l232 = l138;
            l233 = l91;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l232, l233, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_11;
            }
            l234 = l0;
            l235 = l138;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l234, l235, host)?;
            l138 = s_i64_0;
            l236 = l138;
            l237 = l91;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l236, l237, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l238 = l0;
                    l239 = l138;
                    l240 = 1114112i64;
                    l241 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l242 = s_i32_0;
                    ops::i64_store(vm, 0, l242, 0u32, l240)?;
                    ops::i64_store(vm, 0, l242, 8u32, l241)?;
                    l243 = l242;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l238, l239, l243, host)?;
                    l244 = s_i32_0;
                    l245 = 1116307i64;
                    l246 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l247 = s_i32_0;
                    ops::i64_store(vm, 0, l247, 0u32, l245)?;
                    ops::i64_store(vm, 0, l247, 8u32, l246)?;
                    l248 = l247;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l244, l248, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    break 'blk_11;
                } else {
                }
            }
            l249 = l0;
            l250 = l138;
            l251 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l250, l251, host)?;
            l252 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l249, l252, host)?;
            l253 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l253, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l254 = 0i32;
                    l255 = 0i32;
                    l256 = 0i32;
                    l257 = 1i32;
                    l258 = 0i32;
                    l259 = 0i64;
                    l260 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l261 = s_i32_0;
                    ops::i64_store(vm, 0, l261, 0u32, l259)?;
                    ops::i64_store(vm, 0, l261, 8u32, l260)?;
                    l262 = l261;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l263 = s_i32_0;
                    ops::i32_store(vm, 0, l263, 0u32, ops::i32_add(l263, 16i32))?;
                    ops::i32_store(vm, 0, l263, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 12u32, 1i32)?;
                    l264 = l263;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l265 = s_i32_0;
                    ops::i32_store(vm, 0, l265, 0u32, ops::i32_add(l265, 16i32))?;
                    ops::i32_store(vm, 0, l265, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l265, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l265, 12u32, 1i32)?;
                    l266 = l265;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l267 = s_i32_0;
                    ops::i32_store(vm, 0, l267, 0u32, ops::i32_add(l267, 16i32))?;
                    ops::i32_store(vm, 0, l267, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l267, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l267, 12u32, 1i32)?;
                    l268 = l267;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l269 = s_i32_0;
                    ops::i32_store(vm, 0, l269, 0u32, ops::i32_add(l269, 16i32))?;
                    ops::i32_store(vm, 0, l269, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l269, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l269, 12u32, 1i32)?;
                    l270 = l269;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l271 = s_i32_0;
                    ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
                    ops::i32_store(vm, 0, l271, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l271, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
                    l272 = l271;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l273 = s_i32_0;
                    ops::i32_store(vm, 0, l273, 0u32, ops::i32_add(l273, 16i32))?;
                    ops::i32_store(vm, 0, l273, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l273, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l273, 12u32, 1i32)?;
                    l274 = l273;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                    l275 = s_i32_0;
                    ops::i32_store8(vm, 0, l275, 0u32, l255)?;
                    ops::i32_store8(vm, 0, l275, 1u32, l256)?;
                    ops::i32_store8(vm, 0, l275, 2u32, l257)?;
                    ops::i32_store8(vm, 0, l275, 3u32, l258)?;
                    ops::i32_store(vm, 0, l275, 4u32, l262)?;
                    ops::i32_store(vm, 0, l275, 8u32, l264)?;
                    ops::i32_store(vm, 0, l275, 12u32, l266)?;
                    ops::i32_store(vm, 0, l275, 16u32, l268)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l275, 20u32, l270)?;
                    ops::i32_store(vm, 0, l275, 24u32, l272)?;
                    ops::i32_store(vm, 0, l275, 28u32, l274)?;
                    l276 = l275;
                    l277 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l278 = s_i32_0;
                    ops::i32_store8(vm, 0, l278, 0u32, l254)?;
                    ops::i32_store(vm, 0, l278, 4u32, l276)?;
                    ops::i64_store(vm, 0, l278, 8u32, l277)?;
                    l279 = l278;
                    return Ok(l279);
                } else {
                }
            }
            l280 = l231;
            s_i32_0 = ops::i32_load(vm, 0, l253, 4u32)?;
            l281 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l281, host)?;
            l282 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l280, l282, host)?;
            l283 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l253, 8u32)?;
            l284 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l283, l284, host)?;
            l138 = s_i64_0;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    l285 = l138;
                    l286 = l91;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l285, l286, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_16;
                    }
                    l287 = l0;
                    l288 = l138;
                    l289 = 1114112i64;
                    l290 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l291 = s_i32_0;
                    ops::i64_store(vm, 0, l291, 0u32, l289)?;
                    ops::i64_store(vm, 0, l291, 8u32, l290)?;
                    l292 = l291;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l287, l288, l292, host)?;
                    l293 = s_i32_0;
                    l294 = l293;
                    l295 = 1116308i64;
                    l296 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l297 = s_i32_0;
                    ops::i64_store(vm, 0, l297, 0u32, l295)?;
                    ops::i64_store(vm, 0, l297, 8u32, l296)?;
                    l298 = l297;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l294, l298, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l299 = l138;
                            l300 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l299, l300, host)?;
                            l138 = s_i64_0;
                            break 'blk_16;
                        } else {
                        }
                    }
                    l301 = l293;
                    l302 = 1116309i64;
                    l303 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l304 = s_i32_0;
                    ops::i64_store(vm, 0, l304, 0u32, l302)?;
                    ops::i64_store(vm, 0, l304, 8u32, l303)?;
                    l305 = l304;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l301, l305, host)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l306 = 0i32;
                            l307 = 0i32;
                            l308 = 0i32;
                            l309 = 1i32;
                            l310 = 0i32;
                            l311 = 0i64;
                            l312 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l313 = s_i32_0;
                            ops::i64_store(vm, 0, l313, 0u32, l311)?;
                            ops::i64_store(vm, 0, l313, 8u32, l312)?;
                            l314 = l313;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l315 = s_i32_0;
                            ops::i32_store(vm, 0, l315, 0u32, ops::i32_add(l315, 16i32))?;
                            ops::i32_store(vm, 0, l315, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l315, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l315, 12u32, 1i32)?;
                            l316 = l315;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l317 = s_i32_0;
                            ops::i32_store(vm, 0, l317, 0u32, ops::i32_add(l317, 16i32))?;
                            ops::i32_store(vm, 0, l317, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l317, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l317, 12u32, 1i32)?;
                            l318 = l317;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l319 = s_i32_0;
                            ops::i32_store(vm, 0, l319, 0u32, ops::i32_add(l319, 16i32))?;
                            ops::i32_store(vm, 0, l319, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l319, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l319, 12u32, 1i32)?;
                            l320 = l319;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l321 = s_i32_0;
                            ops::i32_store(vm, 0, l321, 0u32, ops::i32_add(l321, 16i32))?;
                            ops::i32_store(vm, 0, l321, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l321, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l321, 12u32, 1i32)?;
                            l322 = l321;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l323 = s_i32_0;
                            ops::i32_store(vm, 0, l323, 0u32, ops::i32_add(l323, 16i32))?;
                            ops::i32_store(vm, 0, l323, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l323, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l323, 12u32, 1i32)?;
                            l324 = l323;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l325 = s_i32_0;
                            ops::i32_store(vm, 0, l325, 0u32, ops::i32_add(l325, 16i32))?;
                            ops::i32_store(vm, 0, l325, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l325, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l325, 12u32, 1i32)?;
                            l326 = l325;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                            l327 = s_i32_0;
                            ops::i32_store8(vm, 0, l327, 0u32, l307)?;
                            ops::i32_store8(vm, 0, l327, 1u32, l308)?;
                            ops::i32_store8(vm, 0, l327, 2u32, l309)?;
                            ops::i32_store8(vm, 0, l327, 3u32, l310)?;
                            ops::i32_store(vm, 0, l327, 4u32, l314)?;
                            ops::i32_store(vm, 0, l327, 8u32, l316)?;
                            ops::i32_store(vm, 0, l327, 12u32, l318)?;
                            ops::i32_store(vm, 0, l327, 16u32, l320)?;
                            ops::i32_store(vm, 0, l327, 20u32, l322)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l327, 24u32, l324)?;
                            ops::i32_store(vm, 0, l327, 28u32, l326)?;
                            l328 = l327;
                            l329 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l330 = s_i32_0;
                            ops::i32_store8(vm, 0, l330, 0u32, l306)?;
                            ops::i32_store(vm, 0, l330, 4u32, l328)?;
                            ops::i64_store(vm, 0, l330, 8u32, l329)?;
                            l331 = l330;
                            return Ok(l331);
                        } else {
                        }
                    }
                    l332 = l138;
                    l333 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l332, l333, host)?;
                    l138 = s_i64_0;
                    l334 = l138;
                    l335 = l91;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l334, l335, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            break 'blk_16;
                        } else {
                        }
                    }
                    l336 = l0;
                    l337 = l138;
                    l338 = 1114112i64;
                    l339 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l340 = s_i32_0;
                    ops::i64_store(vm, 0, l340, 0u32, l338)?;
                    ops::i64_store(vm, 0, l340, 8u32, l339)?;
                    l341 = l340;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l336, l337, l341, host)?;
                    l342 = s_i32_0;
                    l343 = 1114382i64;
                    l344 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l345 = s_i32_0;
                    ops::i64_store(vm, 0, l345, 0u32, l343)?;
                    ops::i64_store(vm, 0, l345, 8u32, l344)?;
                    l346 = l345;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l342, l346, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            l347 = l0;
                            l348 = l138;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l347, l348, host)?;
                            l349 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l349, 8u32)?;
                            l138 = s_i64_0;
                        } else {
                            l350 = l0;
                            l351 = l138;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l350, l351, host)?;
                            l352 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l352, 0u32)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l352, 4u32)?;
                                    l353 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l353, 8u32)?;
                                    l138 = s_i64_0;
                                } else {
                                    break 'blk_16;
                                }
                            }
                        }
                    }
                    l354 = l138;
                    l355 = l91;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l354, l355, host)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            l356 = l0;
                            l357 = l138;
                            l358 = 1114112i64;
                            l359 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l360 = s_i32_0;
                            ops::i64_store(vm, 0, l360, 0u32, l358)?;
                            ops::i64_store(vm, 0, l360, 8u32, l359)?;
                            l361 = l360;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l356, l357, l361, host)?;
                            l362 = s_i32_0;
                            l363 = 1114428i64;
                            l364 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l365 = s_i32_0;
                            ops::i64_store(vm, 0, l365, 0u32, l363)?;
                            ops::i64_store(vm, 0, l365, 8u32, l364)?;
                            l366 = l365;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l362, l366, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    l367 = l138;
                                    l368 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l367, l368, host)?;
                                    l138 = s_i64_0;
                                } else {
                                    l369 = l0;
                                    l370 = l138;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l369, l370, host)?;
                                    l371 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l371, 8u32)?;
                                    l138 = s_i64_0;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            continue 'blk_12;
            break 'blk_12;
        }
    }
    l372 = l91;
    l373 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 19usize, l372, l373, host)?;
    l374 = s_i64_0;
    l375 = l0;
    l376 = l138;
    l377 = l374;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 20usize, l375, l376, l377, host)?;
    l378 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l378, 0u32)?;
    l379 = s_i32_0;
    l380 = l0;
    l381 = l7;
    l382 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l381, l382, host)?;
    l383 = s_i64_0;
    l384 = l374;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 21usize, l380, l383, l384, host)?;
    l385 = s_i32_0;
    l386 = l0;
    l387 = l138;
    l388 = l374;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 22usize, l386, l387, l388, host)?;
    l389 = s_i32_0;
    l390 = 1i32;
    l391 = l43;
    l392 = l2;
    l393 = 1i32;
    l394 = l389;
    l395 = 0i64;
    l396 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l397 = s_i32_0;
    ops::i64_store(vm, 0, l397, 0u32, l395)?;
    ops::i64_store(vm, 0, l397, 8u32, l396)?;
    l398 = l397;
    l399 = l143;
    l400 = l145;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l231, host)?;
    l401 = s_i32_0;
    vm.deduct_1(host)?;
    l402 = l379;
    l403 = l385;
    l404 = l137;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
    l405 = s_i32_0;
    ops::i32_store8(vm, 0, l405, 0u32, l391)?;
    ops::i32_store8(vm, 0, l405, 1u32, l392)?;
    ops::i32_store8(vm, 0, l405, 2u32, l393)?;
    ops::i32_store8(vm, 0, l405, 3u32, l394)?;
    ops::i32_store(vm, 0, l405, 4u32, l398)?;
    ops::i32_store(vm, 0, l405, 8u32, l399)?;
    ops::i32_store(vm, 0, l405, 12u32, l400)?;
    ops::i32_store(vm, 0, l405, 16u32, l401)?;
    ops::i32_store(vm, 0, l405, 20u32, l402)?;
    ops::i32_store(vm, 0, l405, 24u32, l403)?;
    ops::i32_store(vm, 0, l405, 28u32, l404)?;
    l406 = l405;
    l407 = l91;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l408 = s_i32_0;
    ops::i32_store8(vm, 0, l408, 0u32, l390)?;
    ops::i32_store(vm, 0, l408, 4u32, l406)?;
    ops::i64_store(vm, 0, l408, 8u32, l407)?;
    l409 = l408;
    return Ok(l409);
    }

    #[inline(never)]
    pub fn f_c66d8dd0ca43(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l1 = s_i32_0;
    l2 = 0i64;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l3 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l2;
            l5 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l2;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l6, l7, host)?;
            l2 = s_i64_0;
            l8 = l2;
            l9 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l8, l9, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l10 = l0;
            l11 = l2;
            l12 = 1i32;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 6usize, l10, l11, l12, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l15 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l15)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    l19 = l18;
                    return Ok(l19);
                } else {
                }
            }
            l20 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l21 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l20, l21, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1, host)?;
    l22 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l22, host)?;
    l23 = s_i64_0;
    l24 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l23, l24, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l25)?;
            ops::i32_store(vm, 0, l28, 4u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    l30 = 1i32;
    l31 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l30)?;
    ops::i32_store(vm, 0, l32, 4u32, l31)?;
    l33 = l32;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_b21e3d2c438a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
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
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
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
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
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
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l5, host)?;
    l6 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l6, host)?;
    l7 = s_i64_0;
    l8 = l7;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    l15 = l6;
    l16 = 0i64;
    l17 = 1114112i64;
    l18 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l15, l16, l20, host)?;
    l21 = s_i32_0;
    l22 = l21;
    l23 = 1116304i64;
    l24 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l26, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l27 = l21;
            l28 = 1116333i64;
            l29 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l27, l31, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l32 = l6;
            l33 = 0i64;
            l34 = 0i32;
            l35 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 7usize, l32, l33, l34, l35, host)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l37 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l37)?;
                    ops::i32_store(vm, 0, l40, 4u32, l39)?;
                    l41 = l40;
                    return Ok(l41);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
            l42 = s_i32_0;
            'blk_5: {
                if l4 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                    l43 = s_i32_0;
                    l44 = l3;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l43, l44, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l45 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    l47 = l46;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store8(vm, 0, l48, 0u32, l45)?;
                    ops::i32_store(vm, 0, l48, 4u32, l47)?;
                    l49 = l48;
                    return Ok(l49);
                } else {
                }
            }
            l51 = l6;
            l52 = 1i64;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l51, l52, host)?;
            l50 = s_i64_0;
            l53 = l50;
            l54 = l7;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l53, l54, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l55 = l6;
                    l56 = l50;
                    l57 = 1114112i64;
                    l58 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l59 = s_i32_0;
                    ops::i64_store(vm, 0, l59, 0u32, l57)?;
                    ops::i64_store(vm, 0, l59, 8u32, l58)?;
                    l60 = l59;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l55, l56, l60, host)?;
                    vm.deduct_1(host)?;
                    l61 = s_i32_0;
                    l62 = 1114428i64;
                    l63 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                    l65 = l64;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l61, l65, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l66 = l50;
                            l67 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l66, l67, host)?;
                            l50 = s_i64_0;
                        } else {
                            l68 = l6;
                            l69 = l50;
                            l70 = 1114112i64;
                            l71 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l72 = s_i32_0;
                            ops::i64_store(vm, 0, l72, 0u32, l70)?;
                            ops::i64_store(vm, 0, l72, 8u32, l71)?;
                            l73 = l72;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l68, l69, l73, host)?;
                            l74 = s_i32_0;
                            l75 = 1116306i64;
                            l76 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l77 = s_i32_0;
                            ops::i64_store(vm, 0, l77, 0u32, l75)?;
                            ops::i64_store(vm, 0, l77, 8u32, l76)?;
                            l78 = l77;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l74, l78, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l79 = l6;
                                    l80 = l50;
                                    l81 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l80, l81, host)?;
                                    l82 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l79, l82, host)?;
                                    l83 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l83, 8u32)?;
                                    l50 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            l84 = l50;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    l85 = l50;
                    l86 = l7;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l85, l86, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_10;
                    }
                    l87 = l6;
                    l88 = l50;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l87, l88, host)?;
                    l50 = s_i64_0;
                    l89 = l50;
                    l90 = l7;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l89, l90, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l91 = l6;
                            l92 = l50;
                            l93 = 1114112i64;
                            l94 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l95 = s_i32_0;
                            ops::i64_store(vm, 0, l95, 0u32, l93)?;
                            ops::i64_store(vm, 0, l95, 8u32, l94)?;
                            l96 = l95;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l91, l92, l96, host)?;
                            l97 = s_i32_0;
                            l98 = 1116307i64;
                            l99 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l100 = s_i32_0;
                            ops::i64_store(vm, 0, l100, 0u32, l98)?;
                            ops::i64_store(vm, 0, l100, 8u32, l99)?;
                            l101 = l100;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l97, l101, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            break 'blk_10;
                        } else {
                        }
                    }
                    l102 = l6;
                    l103 = l50;
                    l104 = 1116307i64;
                    l105 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l106 = s_i32_0;
                    ops::i64_store(vm, 0, l106, 0u32, l104)?;
                    ops::i64_store(vm, 0, l106, 8u32, l105)?;
                    l107 = l106;
                    l108 = 1116308i64;
                    l109 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i64_store(vm, 0, l110, 0u32, l108)?;
                    ops::i64_store(vm, 0, l110, 8u32, l109)?;
                    l111 = l110;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 15usize, l102, l103, l107, l111, host)?;
                    l50 = s_i64_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            l112 = l6;
            l113 = l84;
            l114 = l50;
            l115 = l113;
            l116 = l114;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l115, l116, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l117 = l114;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l112, host)?;
                    l118 = s_i64_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l117, l118, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l119 = 1i32;
                    l120 = l112;
                    vm.deduct_1(host)?;
                    l121 = l113;
                    l122 = l114;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l120, l121, l122, host)?;
                    l123 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l124 = s_i32_0;
                    ops::i32_store8(vm, 0, l124, 0u32, l119)?;
                    ops::i32_store(vm, 0, l124, 4u32, l123)?;
                    s_i32_0 = l124;
                } else {
                    l125 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    vm.deduct_1(host)?;
                    l126 = s_i32_0;
                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                    ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                    l127 = l126;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store8(vm, 0, l128, 0u32, l125)?;
                    ops::i32_store(vm, 0, l128, 4u32, l127)?;
                    s_i32_0 = l128;
                }
            }
            l129 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l129, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l129, 4u32)?;
                    l130 = s_i32_0;
                    s_i32_0 = l130;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                    ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                    s_i32_0 = l131;
                }
            }
            l132 = s_i32_0;
            l133 = l6;
            l134 = l50;
            l135 = l7;
            l136 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 18usize, l135, l136, host)?;
            l137 = s_i64_0;
            l138 = l134;
            l139 = l137;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l138, l139, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l140 = l137;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l133, host)?;
                    l141 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l140, l141, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l142 = 1i32;
                    l143 = l133;
                    l144 = l134;
                    l145 = l137;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l143, l144, l145, host)?;
                    l146 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l147 = s_i32_0;
                    ops::i32_store8(vm, 0, l147, 0u32, l142)?;
                    ops::i32_store(vm, 0, l147, 4u32, l146)?;
                    s_i32_0 = l147;
                } else {
                    l148 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l149 = s_i32_0;
                    ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
                    ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
                    l150 = l149;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l151 = s_i32_0;
                    ops::i32_store8(vm, 0, l151, 0u32, l148)?;
                    ops::i32_store(vm, 0, l151, 4u32, l150)?;
                    s_i32_0 = l151;
                }
            }
            l152 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l152, 0u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l152, 4u32)?;
                    l153 = s_i32_0;
                    l154 = l153;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l154, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l155 = s_i32_0;
                    ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                    ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                    s_i32_0 = l155;
                }
            }
            l156 = s_i32_0;
            l157 = l0;
            l158 = l1;
            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
            l159 = s_i32_0;
            l160 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 3u32)?;
            l161 = s_i32_0;
            l162 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l42, 16u32)?;
            l163 = s_i32_0;
            l164 = l132;
            s_i32_0 = ops::i32_load(vm, 0, l42, 20u32)?;
            l165 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l42, 24u32)?;
            l166 = s_i32_0;
            l167 = l156;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l168 = s_i32_0;
            ops::i32_store(vm, 0, l168, 0u32, l157)?;
            ops::i32_store(vm, 0, l168, 4u32, l158)?;
            ops::i32_store8(vm, 0, l168, 8u32, l159)?;
            ops::i32_store8(vm, 0, l168, 9u32, l160)?;
            ops::i32_store8(vm, 0, l168, 10u32, l161)?;
            ops::i32_store8(vm, 0, l168, 11u32, l162)?;
            ops::i32_store(vm, 0, l168, 12u32, l163)?;
            ops::i32_store(vm, 0, l168, 16u32, l164)?;
            ops::i32_store(vm, 0, l168, 20u32, l165)?;
            ops::i32_store(vm, 0, l168, 24u32, l166)?;
            ops::i32_store(vm, 0, l168, 28u32, l167)?;
            l169 = l168;
            l170 = 1i32;
            l171 = l169;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l172 = s_i32_0;
            ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
            ops::i32_store(vm, 0, l172, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l172, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l172, 16u32, l171)?;
            l173 = l172;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l174 = s_i32_0;
            ops::i32_store8(vm, 0, l174, 0u32, l170)?;
            ops::i32_store(vm, 0, l174, 4u32, l173)?;
            l175 = l174;
            return Ok(l175);
        } else {
        }
    }
    l176 = l6;
    l177 = 0i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l176, l177, host)?;
    l178 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l178, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            l179 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l180 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
            ops::i32_store(vm, 0, l180, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l180, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
            l181 = l180;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l182 = s_i32_0;
            ops::i32_store8(vm, 0, l182, 0u32, l179)?;
            ops::i32_store(vm, 0, l182, 4u32, l181)?;
            l183 = l182;
            return Ok(l183);
        } else {
        }
    }
    l184 = l6;
    l185 = 0i64;
    l186 = l7;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 21usize, l184, l185, l186, host)?;
    l187 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l187, 4u32)?;
    l188 = s_i32_0;
    'blk_21: {
        if l4 != 0 {
            l189 = l188;
            l190 = l3;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l189, l190, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_22: {
        if s_i32_0 != 0 {
            l191 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l192 = s_i32_0;
            ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
            ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
            l193 = l192;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l194 = s_i32_0;
            ops::i32_store8(vm, 0, l194, 0u32, l191)?;
            ops::i32_store(vm, 0, l194, 4u32, l193)?;
            l195 = l194;
            return Ok(l195);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l187, 0u32)?;
    l196 = s_i32_0;
    l197 = l196;
    l198 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l197, l198, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            l199 = l196;
            l200 = l1;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l199, l200, host)?;
            l196 = s_i32_0;
        } else {
        }
    }
    l201 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l201, host)?;
    l202 = s_i32_0;
    l203 = l0;
    l204 = l1;
    l205 = l188;
    s_i32_0 = ops::i32_load8_u(vm, 0, l178, 1u32)?;
    l206 = s_i32_0;
    l207 = l202;
    l208 = 0i64;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l202, host)?;
    l209 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 24usize, l207, l208, l209, host)?;
    l210 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l178, 2u32)?;
    l211 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l212 = s_i32_0;
    ops::i32_store(vm, 0, l212, 0u32, ops::i32_add(l212, 16i32))?;
    ops::i32_store(vm, 0, l212, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l212, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l212, 12u32, 1i32)?;
    l213 = l212;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l214 = s_i32_0;
    ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
    ops::i32_store(vm, 0, l214, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l214, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
    l215 = l214;
    l216 = l196;
    l217 = l202;
    l218 = 0i64;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l202, host)?;
    l219 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 25usize, l217, l218, l219, host)?;
    l220 = s_i32_0;
    l221 = l202;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
    l222 = s_i32_0;
    ops::i32_store(vm, 0, l222, 0u32, l203)?;
    ops::i32_store(vm, 0, l222, 4u32, l204)?;
    ops::i32_store8(vm, 0, l222, 8u32, l205)?;
    ops::i32_store8(vm, 0, l222, 9u32, l206)?;
    ops::i32_store8(vm, 0, l222, 10u32, l210)?;
    ops::i32_store8(vm, 0, l222, 11u32, l211)?;
    ops::i32_store(vm, 0, l222, 12u32, l213)?;
    ops::i32_store(vm, 0, l222, 16u32, l215)?;
    ops::i32_store(vm, 0, l222, 20u32, l216)?;
    ops::i32_store(vm, 0, l222, 24u32, l220)?;
    ops::i32_store(vm, 0, l222, 28u32, l221)?;
    l223 = l222;
    l224 = 1i32;
    l225 = l223;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l226 = s_i32_0;
    ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
    ops::i32_store(vm, 0, l226, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l226, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l226, 16u32, l225)?;
    l227 = l226;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l228 = s_i32_0;
    ops::i32_store8(vm, 0, l228, 0u32, l224)?;
    ops::i32_store(vm, 0, l228, 4u32, l227)?;
    l229 = l228;
    return Ok(l229);
    }

    #[inline(never)]
    pub fn f_6a5fed7bb7fc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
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
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            return Ok(l3);
        } else {
        }
    }
    l4 = l0;
    l5 = 0i64;
    l6 = 1114112i64;
    l7 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, l5, l9, host)?;
    l10 = s_i32_0;
    l11 = l10;
    l12 = 1116311i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l15, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
            l16 = s_i32_0;
            l17 = l16;
            l18 = 1116312i64;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, l21, host)?;
            l22 = l0;
            l23 = 1i64;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
            l24 = s_i64_0;
            l25 = l23;
            l26 = l24;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l25, l26, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l27 = l24;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l22, host)?;
                    l28 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l27, l28, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l29 = 1i32;
                    l30 = l22;
                    l31 = l23;
                    l32 = l24;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l30, l31, l32, host)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store8(vm, 0, l34, 0u32, l29)?;
                    ops::i32_store(vm, 0, l34, 4u32, l33)?;
                    s_i32_0 = l34;
                } else {
                    l35 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store8(vm, 0, l38, 0u32, l35)?;
                    ops::i32_store(vm, 0, l38, 4u32, l37)?;
                    s_i32_0 = l38;
                }
            }
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                    l40 = s_i32_0;
                    l41 = l16;
                    l42 = l40;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l41, l42, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l16, host)?;
            l43 = s_i32_0;
            return Ok(l43);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l44 = s_i64_0;
    l45 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l44, l45, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l46 = l0;
            l47 = 1i64;
            l48 = 1114112i64;
            l49 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l46, l47, l51, host)?;
            l52 = s_i32_0;
            l53 = 1114630i64;
            l54 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i64_store(vm, 0, l55, 0u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l52, l56, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l57 = l10;
                    l58 = 1116315i64;
                    l59 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    l61 = l60;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l57, l61, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l62 = l10;
                            l63 = 1116329i64;
                            l64 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i64_store(vm, 0, l65, 0u32, l63)?;
                            ops::i64_store(vm, 0, l65, 8u32, l64)?;
                            l66 = l65;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l62, l66, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l67 = l10;
                                    l68 = 1116335i64;
                                    vm.deduct_1(host)?;
                                    l69 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                    l71 = l70;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l67, l71, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l72 = l10;
                                            l73 = 1116336i64;
                                            l74 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l75 = s_i32_0;
                                            ops::i64_store(vm, 0, l75, 0u32, l73)?;
                                            ops::i64_store(vm, 0, l75, 8u32, l74)?;
                                            l76 = l75;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l72, l76, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l77 = l10;
                                                    l78 = 1116342i64;
                                                    l79 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l80 = s_i32_0;
                                                    ops::i64_store(vm, 0, l80, 0u32, l78)?;
                                                    ops::i64_store(vm, 0, l80, 8u32, l79)?;
                                                    l81 = l80;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l77, l81, host)?;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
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
    'blk_12: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
            vm.deduct_1(host)?;
            l82 = s_i32_0;
            l83 = l82;
            l84 = l10;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l83, l84, host)?;
            l85 = l82;
            l86 = 1114629i64;
            l87 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l88 = s_i32_0;
            ops::i64_store(vm, 0, l88, 0u32, l86)?;
            ops::i64_store(vm, 0, l88, 8u32, l87)?;
            l89 = l88;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l85, l89, host)?;
            l90 = l0;
            l91 = 2i64;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
            l92 = s_i64_0;
            l93 = l91;
            l94 = l92;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l93, l94, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l95 = l92;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l90, host)?;
                    l96 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l95, l96, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l97 = 1i32;
                    l98 = l90;
                    l99 = l91;
                    l100 = l92;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l98, l99, l100, host)?;
                    l101 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store8(vm, 0, l102, 0u32, l97)?;
                    ops::i32_store(vm, 0, l102, 4u32, l101)?;
                    s_i32_0 = l102;
                } else {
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
                    s_i32_0 = l106;
                }
            }
            l107 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l107, 4u32)?;
                    l108 = s_i32_0;
                    l109 = l82;
                    l110 = l108;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l109, l110, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l82, host)?;
            l111 = s_i32_0;
            return Ok(l111);
        } else {
        }
    }
    l112 = l0;
    return Ok(l112);
    }

    #[inline(never)]
    pub fn f_bab0d1b080b7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l3, host)?;
    l6 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l4, host)?;
    l7 = s_i64_0;
    l8 = 32i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l7, l8, host)?;
    l9 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l6, l9, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l5 = s_i32_0;
    l10 = l5;
    'blk_1: {
        if l0 != 0 {
            l11 = 1116333i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = l13;
        } else {
            l14 = 1116304i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l10, l17, host)?;
    'blk_2: {
        if l1 != 0 {
            l18 = l5;
            l19 = 1116306i64;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l18, l22, host)?;
            l23 = l5;
            l24 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            l27 = 0i32;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l24, l26, l27, l28, host)?;
            l29 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l23, l29, host)?;
        } else {
            l30 = l5;
            l31 = 1114428i64;
            l32 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l30, l34, host)?;
        }
    }
    l35 = l5;
    l36 = l3;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l35, l36, host)?;
    l37 = l5;
    l38 = l4;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l37, l38, host)?;
    l39 = l5;
    'blk_3: {
        if l0 != 0 {
            l40 = 1116334i64;
            l41 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i64_store(vm, 0, l42, 0u32, l40)?;
            ops::i64_store(vm, 0, l42, 8u32, l41)?;
            s_i32_0 = l42;
        } else {
            l43 = 1116305i64;
            l44 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i64_store(vm, 0, l45, 0u32, l43)?;
            ops::i64_store(vm, 0, l45, 8u32, l44)?;
            s_i32_0 = l45;
        }
    }
    l46 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l39, l46, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l47 = s_i32_0;
    return Ok(l47);
    }

    #[inline(never)]
    pub fn f_6bc36b76842b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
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
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l2;
    l4 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l0;
            return Ok(l5);
        } else {
        }
    }
    l6 = l0;
    l7 = l2;
    l8 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, l8, host)?;
    l9 = s_i64_0;
    l10 = 1114112i64;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l6, l9, l13, host)?;
    l14 = s_i32_0;
    l16 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l17 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l16, l17, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
    l15 = s_i32_0;
    l18 = l0;
    l19 = 0i64;
    l20 = l2;
    l21 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l20, l21, host)?;
    l22 = s_i64_0;
    l23 = l19;
    l24 = l22;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l23, l24, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l25 = l22;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l18, host)?;
            l26 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l25, l26, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l27 = 1i32;
            l28 = l18;
            l29 = l19;
            l30 = l22;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l28, l29, l30, host)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l32 = s_i32_0;
            ops::i32_store8(vm, 0, l32, 0u32, l27)?;
            ops::i32_store(vm, 0, l32, 4u32, l31)?;
            s_i32_0 = l32;
        } else {
            l33 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l33)?;
            ops::i32_store(vm, 0, l36, 4u32, l35)?;
            s_i32_0 = l36;
        }
    }
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
            l38 = s_i32_0;
            l39 = l15;
            l40 = l38;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l39, l40, host)?;
        } else {
        }
    }
    l41 = l15;
    l42 = l1;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l41, l42, host)?;
    l43 = l15;
    l44 = l14;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l43, l44, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l15, host)?;
    l45 = s_i32_0;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_00c36a2e7769(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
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
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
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
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l1, host)?;
    l5 = s_i32_0;
    l6 = l5;
    l7 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l7, host)?;
    l8 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l9 = l8;
            l10 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l11 = l8;
            l12 = l11;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l14 = 1i32;
                    l15 = l5;
                    l16 = l11;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, l16, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l14)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i32;
                    l20 = 0i64;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = 0i64;
                    l25 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    l28 = 0i32;
                    l29 = 0i32;
                    l30 = 0i32;
                    l31 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 32i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l23)?;
                    ops::i32_store(vm, 0, l42, 4u32, l27)?;
                    ops::i32_store8(vm, 0, l42, 8u32, l28)?;
                    ops::i32_store8(vm, 0, l42, 9u32, l29)?;
                    ops::i32_store8(vm, 0, l42, 10u32, l30)?;
                    ops::i32_store8(vm, 0, l42, 11u32, l31)?;
                    ops::i32_store(vm, 0, l42, 12u32, l33)?;
                    ops::i32_store(vm, 0, l42, 16u32, l35)?;
                    ops::i32_store(vm, 0, l42, 20u32, l37)?;
                    ops::i32_store(vm, 0, l42, 24u32, l39)?;
                    ops::i32_store(vm, 0, l42, 28u32, l41)?;
                    l43 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store8(vm, 0, l44, 0u32, l19)?;
                    ops::i32_store(vm, 0, l44, 4u32, l43)?;
                    s_i32_0 = l44;
                }
            }
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                    l46 = s_i32_0;
                    s_i32_0 = l46;
                } else {
                    break 'blk_2;
                }
            }
            l47 = s_i32_0;
            l48 = l8;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    l49 = l48;
                    l50 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l49, l50, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_6;
                    }
                    l51 = l48;
                    l52 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l51, l52, host)?;
                    l53 = s_i64_0;
                    l54 = l53;
                    l55 = l54;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
                    l56 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l55, l56, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l57 = 1i32;
                            l58 = l5;
                            l59 = l54;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l58, l59, host)?;
                            l60 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store8(vm, 0, l61, 0u32, l57)?;
                            ops::i32_store(vm, 0, l61, 4u32, l60)?;
                            s_i32_0 = l61;
                        } else {
                            l62 = 0i32;
                            l63 = 0i64;
                            l64 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i64_store(vm, 0, l65, 0u32, l63)?;
                            ops::i64_store(vm, 0, l65, 8u32, l64)?;
                            l66 = l65;
                            l67 = 0i64;
                            l68 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l69 = s_i32_0;
                            ops::i64_store(vm, 0, l69, 0u32, l67)?;
                            ops::i64_store(vm, 0, l69, 8u32, l68)?;
                            l70 = l69;
                            l71 = 0i32;
                            l72 = 0i32;
                            l73 = 0i32;
                            l74 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                            l76 = l75;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                            l78 = l77;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l79 = s_i32_0;
                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                            l80 = l79;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                            l82 = l81;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                            ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                            l84 = l83;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 32i32, host)?;
                            l85 = s_i32_0;
                            ops::i32_store(vm, 0, l85, 0u32, l66)?;
                            ops::i32_store(vm, 0, l85, 4u32, l70)?;
                            ops::i32_store8(vm, 0, l85, 8u32, l71)?;
                            ops::i32_store8(vm, 0, l85, 9u32, l72)?;
                            ops::i32_store8(vm, 0, l85, 10u32, l73)?;
                            ops::i32_store8(vm, 0, l85, 11u32, l74)?;
                            ops::i32_store(vm, 0, l85, 12u32, l76)?;
                            ops::i32_store(vm, 0, l85, 16u32, l78)?;
                            ops::i32_store(vm, 0, l85, 20u32, l80)?;
                            ops::i32_store(vm, 0, l85, 24u32, l82)?;
                            ops::i32_store(vm, 0, l85, 28u32, l84)?;
                            l86 = l85;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store8(vm, 0, l87, 0u32, l62)?;
                            ops::i32_store(vm, 0, l87, 4u32, l86)?;
                            s_i32_0 = l87;
                        }
                    }
                    l88 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
                            l89 = s_i32_0;
                            s_i32_0 = l89;
                        } else {
                            break 'blk_6;
                        }
                    }
                    l90 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 11u32)?;
                    l91 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 11u32)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l91, l92, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 11u32)?;
                            l93 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l90, 11u32)?;
                            l94 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l93, l94, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                                    l95 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l90, 4u32)?;
                                    l96 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l95, l96, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l97 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l97, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                    l98 = l48;
                    vm.deduct_1(host)?;
                    l99 = l90;
                    l100 = l98;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
                    l101 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l100, l101, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l102 = l5;
                            l103 = l98;
                            l104 = l99;
                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 15usize, l102, l103, l104, host)?;
                            l105 = 1i32;
                            l106 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                            l107 = s_i32_0;
                            ops::i32_store8(vm, 0, l107, 0u32, l105)?;
                            ops::i32_store8(vm, 0, l107, 1u32, l106)?;
                            s_i32_0 = l107;
                        } else {
                            l108 = 0i32;
                            l109 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store8(vm, 0, l110, 0u32, l108)?;
                            ops::i32_store8(vm, 0, l110, 1u32, l109)?;
                            s_i32_0 = l110;
                        }
                    }
                    l111 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l111, 1u32)?;
                            l112 = s_i32_0;
                            break 'blk_6;
                        }
                    }
                    l48 = l53;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l113 = l48;
            l114 = l47;
            l115 = l113;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
            l116 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l115, l116, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l117 = l5;
                    l118 = l113;
                    l119 = l114;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 15usize, l117, l118, l119, host)?;
                    l120 = 1i32;
                    l121 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store8(vm, 0, l122, 0u32, l120)?;
                    ops::i32_store8(vm, 0, l122, 1u32, l121)?;
                    s_i32_0 = l122;
                } else {
                    l123 = 0i32;
                    l124 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                    l125 = s_i32_0;
                    ops::i32_store8(vm, 0, l125, 0u32, l123)?;
                    ops::i32_store8(vm, 0, l125, 1u32, l124)?;
                    s_i32_0 = l125;
                }
            }
            l126 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                } else {
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l126, 1u32)?;
                    l127 = s_i32_0;
                    break 'blk_2;
                }
            }
            vm.deduct_1(host)?;
            l128 = l8;
            l129 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l128, l129, host)?;
            l8 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l5, host)?;
    l130 = s_i32_0;
    return Ok(l130);
    }

    #[inline(never)]
    pub fn f_883932183204(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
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
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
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
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l1 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l3 = s_i64_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l5 = l4;
            l6 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l7 = l0;
            l8 = l4;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l7, l8, host)?;
            l4 = s_i64_0;
            l9 = l4;
            l10 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l11 = l0;
                    l12 = l4;
                    l13 = 1114112i64;
                    l14 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = l15;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l11, l12, l16, host)?;
                    l17 = s_i32_0;
                    l18 = 1116307i64;
                    l19 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l17, l21, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l22 = l0;
            l23 = l4;
            l24 = 1116307i64;
            l25 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            l28 = 1116308i64;
            l29 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l22, l23, l27, l31, host)?;
            l32 = s_i64_0;
            l33 = l0;
            l34 = l4;
            l35 = l32;
            l36 = l34;
            l37 = l35;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l36, l37, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l38 = l35;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l33, host)?;
                    l39 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l38, l39, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l40 = 1i32;
                    l41 = l33;
                    l42 = l34;
                    l43 = l35;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l41, l42, l43, host)?;
                    l44 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store8(vm, 0, l45, 0u32, l40)?;
                    ops::i32_store(vm, 0, l45, 4u32, l44)?;
                    s_i32_0 = l45;
                } else {
                    l46 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    l48 = l47;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store8(vm, 0, l49, 0u32, l46)?;
                    ops::i32_store(vm, 0, l49, 4u32, l48)?;
                    s_i32_0 = l49;
                }
            }
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
                    l51 = s_i32_0;
                    l52 = 0i32;
                    l53 = 0i64;
                    'blk_8: {
                        'blk_9: loop {
                            vm.deduct_1(host)?;
                            l54 = l53;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 12usize, l1, host)?;
                            l55 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l54, l55, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_8;
                            }
                            l56 = l53;
                            l57 = l56;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 12usize, l1, host)?;
                            l58 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l57, l58, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l59 = 1i32;
                                    l60 = l1;
                                    l61 = l56;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l60, l61, host)?;
                                    l62 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                                    l63 = s_i32_0;
                                    ops::i32_store8(vm, 0, l63, 0u32, l59)?;
                                    ops::i32_store(vm, 0, l63, 4u32, l62)?;
                                    s_i32_0 = l63;
                                } else {
                                    l64 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                    l65 = s_i32_0;
                                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                                    l66 = l65;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                                    l67 = s_i32_0;
                                    ops::i32_store8(vm, 0, l67, 0u32, l64)?;
                                    ops::i32_store(vm, 0, l67, 4u32, l66)?;
                                    s_i32_0 = l67;
                                }
                            }
                            l68 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                                    l69 = s_i32_0;
                                    l70 = l69;
                                    l71 = l51;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l70, l71, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l72 = s_i32_0;
                            'blk_12: {
                                if l72 != 0 {
                                    l52 = 1i32;
                                    break 'blk_8;
                                } else {
                                }
                            }
                            l73 = l53;
                            l74 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l73, l74, host)?;
                            l53 = s_i64_0;
                            continue 'blk_9;
                            break 'blk_9;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l52, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l75 = l1;
                            l76 = l51;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l75, l76, host)?;
                            l77 = l2;
                            l78 = l51;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l77, l78, host)?;
                        } else {
                        }
                    }
                } else {
                }
            }
            l4 = l32;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l1, host)?;
    l79 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l2, host)?;
    l80 = s_i32_0;
    return Ok(l80);
    }

}
