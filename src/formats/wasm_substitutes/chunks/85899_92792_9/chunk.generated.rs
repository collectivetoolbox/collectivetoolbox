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

//! Generated native Rust WebAssembly substitute chunk `85899_92792_9`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_4f56dd360f45(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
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
    let mut l84: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_le_u(l1, 1i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l0, host)?;
    l4 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_2;
            }
            l5 = l4;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l6 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l5, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l6)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    s_i32_0 = l8;
                } else {
                    l9 = 0i32;
                    l10 = 0i64;
                    l11 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = l12;
                    l14 = 0i64;
                    l15 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    l18 = 0i32;
                    l19 = 0i32;
                    l20 = 0i32;
                    l21 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    l25 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l13)?;
                    ops::i32_store(vm, 0, l32, 4u32, l17)?;
                    ops::i32_store8(vm, 0, l32, 8u32, l18)?;
                    ops::i32_store8(vm, 0, l32, 9u32, l19)?;
                    ops::i32_store8(vm, 0, l32, 10u32, l20)?;
                    ops::i32_store8(vm, 0, l32, 11u32, l21)?;
                    ops::i32_store(vm, 0, l32, 12u32, l23)?;
                    ops::i32_store(vm, 0, l32, 16u32, l25)?;
                    ops::i32_store(vm, 0, l32, 20u32, l27)?;
                    ops::i32_store(vm, 0, l32, 24u32, l29)?;
                    ops::i32_store(vm, 0, l32, 28u32, l31)?;
                    l33 = l32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store8(vm, 0, l34, 0u32, l9)?;
                    ops::i32_store(vm, 0, l34, 4u32, l33)?;
                    s_i32_0 = l34;
                }
            }
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                    l36 = s_i32_0;
                    s_i32_0 = l36;
                } else {
                    break 'blk_2;
                }
            }
            l37 = s_i32_0;
            l38 = l4;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l38, 0i64)) != 0 {
                        break 'blk_6;
                    }
                    l39 = ops::i64_sub(l38, 1i64);
                    l40 = l39;
                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                    'blk_8: {
                        if ops::i64_lt_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l41 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l40, host)?;
                            l42 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store8(vm, 0, l43, 0u32, l41)?;
                            ops::i32_store(vm, 0, l43, 4u32, l42)?;
                            s_i32_0 = l43;
                        } else {
                            l44 = 0i32;
                            l45 = 0i64;
                            l46 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l47 = s_i32_0;
                            ops::i64_store(vm, 0, l47, 0u32, l45)?;
                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                            l48 = l47;
                            l49 = 0i64;
                            l50 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l51 = s_i32_0;
                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                            l52 = l51;
                            l53 = 0i32;
                            l54 = 0i32;
                            l55 = 0i32;
                            l56 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            l58 = l57;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                            l60 = l59;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                            l62 = l61;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            l64 = l63;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                            l66 = l65;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                            l67 = s_i32_0;
                            ops::i32_store(vm, 0, l67, 0u32, l48)?;
                            ops::i32_store(vm, 0, l67, 4u32, l52)?;
                            ops::i32_store8(vm, 0, l67, 8u32, l53)?;
                            ops::i32_store8(vm, 0, l67, 9u32, l54)?;
                            ops::i32_store8(vm, 0, l67, 10u32, l55)?;
                            ops::i32_store8(vm, 0, l67, 11u32, l56)?;
                            ops::i32_store(vm, 0, l67, 12u32, l58)?;
                            ops::i32_store(vm, 0, l67, 16u32, l60)?;
                            ops::i32_store(vm, 0, l67, 20u32, l62)?;
                            ops::i32_store(vm, 0, l67, 24u32, l64)?;
                            ops::i32_store(vm, 0, l67, 28u32, l66)?;
                            l68 = l67;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store8(vm, 0, l69, 0u32, l44)?;
                            ops::i32_store(vm, 0, l69, 4u32, l68)?;
                            s_i32_0 = l69;
                        }
                    }
                    l70 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
                            l71 = s_i32_0;
                            s_i32_0 = l71;
                        } else {
                            break 'blk_6;
                        }
                    }
                    l72 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 11u32)?;
                    s_i32_1 = ops::i32_load8_u(vm, 0, l72, 11u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 11u32)?;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l72, 11u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l72, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l73 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eqz(l73) != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                    l74 = l38;
                    l75 = l72;
                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                    'blk_13: {
                        if ops::i64_lt_u(l74, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l3, l74, l75, host)?;
                            l76 = 1i32;
                            l77 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store8(vm, 0, l78, 0u32, l76)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l78, 1u32, l77)?;
                            s_i32_0 = l78;
                        } else {
                            l79 = 0i32;
                            l80 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store8(vm, 0, l81, 0u32, l79)?;
                            ops::i32_store8(vm, 0, l81, 1u32, l80)?;
                            s_i32_0 = l81;
                        }
                    }
                    l82 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 0u32)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l82, 1u32)?;
                            l83 = s_i32_0;
                            break 'blk_6;
                        }
                    }
                    l38 = l39;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l84 = l38;
            l85 = l37;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_15: {
                if ops::i64_lt_u(l84, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l3, l84, l85, host)?;
                    l86 = 1i32;
                    l87 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store8(vm, 0, l88, 0u32, l86)?;
                    ops::i32_store8(vm, 0, l88, 1u32, l87)?;
                    s_i32_0 = l88;
                } else {
                    l89 = 0i32;
                    l90 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store8(vm, 0, l91, 0u32, l89)?;
                    ops::i32_store8(vm, 0, l91, 1u32, l90)?;
                    s_i32_0 = l91;
                }
            }
            l92 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l92, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l92, 1u32)?;
                    l93 = s_i32_0;
                    break 'blk_2;
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l3, host)?;
    l94 = s_i32_0;
    return Ok(l94);
    }

    #[inline(never)]
    pub fn f_c06952c00bac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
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
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l5 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l4)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l6, host)?;
            l6 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l6, l4) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l7 = 1114112i64;
                    l8 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l9 = s_i32_2;
                    ops::i64_store(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l6, l9, host)?;
                    l10 = 1116307i64;
                    l11 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l12 = s_i32_1;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l12, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l13 = 1116307i64;
            l14 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_2;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = 1116308i64;
            l17 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_3;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l6, l15, l18, host)?;
            l19 = s_i64_0;
            l20 = l0;
            l21 = l6;
            l22 = l19;
            'blk_5: {
                if ops::i64_le_u(l21, l22) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l22, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l23 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l20, l21, l22, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store8(vm, 0, l25, 0u32, l23)?;
                    ops::i32_store(vm, 0, l25, 4u32, l24)?;
                    s_i32_0 = l25;
                } else {
                    l26 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l26)?;
                    ops::i32_store(vm, 0, l29, 4u32, l28)?;
                    s_i32_0 = l29;
                }
            }
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                    l31 = s_i32_0;
                    l32 = 0i32;
                    'blk_8: {
                        if l5 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l31, 1i64, host)?;
                            l33 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l32 = 1i32;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_11: {
                        if ops::i32_eqz(l32) != 0 {
                            l34 = 0i32;
                            l35 = 0i64;
                            'blk_12: {
                                'blk_13: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                        break 'blk_12;
                                    }
                                    l36 = l35;
                                    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
                                    'blk_14: {
                                        if ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l37 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l2, l36, host)?;
                                            l38 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l39 = s_i32_0;
                                            ops::i32_store8(vm, 0, l39, 0u32, l37)?;
                                            ops::i32_store(vm, 0, l39, 4u32, l38)?;
                                            s_i32_0 = l39;
                                        } else {
                                            l40 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l41 = s_i32_0;
                                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                                            l42 = l41;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l43 = s_i32_0;
                                            ops::i32_store8(vm, 0, l43, 0u32, l40)?;
                                            ops::i32_store(vm, 0, l43, 4u32, l42)?;
                                            s_i32_0 = l43;
                                        }
                                    }
                                    l44 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                                            l45 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l45, l31, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l46 = s_i32_0;
                                    'blk_16: {
                                        if l46 != 0 {
                                            l34 = 1i32;
                                            break 'blk_12;
                                        } else {
                                        }
                                    }
                                    l35 = ops::i64_add(l35, 1i64);
                                    continue 'blk_13;
                                    break 'blk_13;
                                }
                            }
                            'blk_17: {
                                if ops::i32_eqz(l34) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l2, l31, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l3, l31, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l6 = l19;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l2, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l3, host)?;
    l48 = s_i32_0;
    return Ok(l48);
    }

    #[inline(never)]
    pub fn f_d54405ca7f25(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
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
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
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
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = l3;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l6)?;
            ops::i32_store8(vm, 0, l11, 4u32, l7)?;
            ops::i32_store(vm, 0, l11, 8u32, l9)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l13 = l3;
            l14 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l13)?;
            ops::i32_store8(vm, 0, l19, 4u32, l14)?;
            ops::i32_store(vm, 0, l19, 8u32, l16)?;
            ops::i32_store(vm, 0, l19, 12u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
    l27 = s_i32_0;
    l28 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l28, l27) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l26, ops::i32_mul(l28, 4i32)), 0u32)?;
            l29 = s_i32_0;
            'blk_5: {
                l30 = 1114758i64;
                l31 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l32 = s_i32_2;
                ops::i64_store(vm, 0, l32, 0u32, l30)?;
                ops::i64_store(vm, 0, l32, 8u32, l31)?;
                l33 = 1114112i64;
                l34 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l35 = s_i32_4;
                ops::i64_store(vm, 0, l35, 0u32, l33)?;
                ops::i64_store(vm, 0, l35, 8u32, l34)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l29, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l3, 1i32, l32, 0i32, l35, 1i32, s_i32_6, host)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l37 = l3;
                        l38 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l39 = s_i32_0;
                        ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                        ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                        l40 = l39;
                        s_i32_0 = ops::i32_load(vm, 0, l36, 12u32)?;
                        l41 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l42 = s_i32_0;
                        ops::i32_store(vm, 0, l42, 0u32, l37)?;
                        ops::i32_store8(vm, 0, l42, 4u32, l38)?;
                        ops::i32_store(vm, 0, l42, 8u32, l40)?;
                        ops::i32_store(vm, 0, l42, 12u32, l41)?;
                        l43 = l42;
                        return Ok(l43);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                l44 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                l46 = s_i32_0;
                l47 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l47, l46) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
                        l48 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            l49 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l49, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l3, l49, host)?;
                            l50 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l51 = l3;
                                    l52 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l53 = s_i32_0;
                                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                                    l54 = l53;
                                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                                    l55 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, l51)?;
                                    ops::i32_store8(vm, 0, l56, 4u32, l52)?;
                                    ops::i32_store(vm, 0, l56, 8u32, l54)?;
                                    ops::i32_store(vm, 0, l56, 12u32, l55)?;
                                    l57 = l56;
                                    return Ok(l57);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                            'blk_13: {
                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l59 = 1114112i64;
                                    l60 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l61 = s_i32_2;
                                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l58, 0i64, l61, host)?;
                                    l62 = 1114696i64;
                                    l63 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l64 = s_i32_1;
                                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l64, host)?;
                                    'blk_14: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l65 = 1114112i64;
                                            l66 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l67 = s_i32_2;
                                            ops::i64_store(vm, 0, l67, 0u32, l65)?;
                                            ops::i64_store(vm, 0, l67, 8u32, l66)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l58, 2i64, l67, host)?;
                                            l68 = 1114686i64;
                                            l69 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l70 = s_i32_1;
                                            ops::i64_store(vm, 0, l70, 0u32, l68)?;
                                            ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l70, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        }
                                    }
                                }
                            }
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            l71 = 1114112i64;
                            l72 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l73 = s_i32_2;
                            ops::i64_store(vm, 0, l73, 0u32, l71)?;
                            ops::i64_store(vm, 0, l73, 8u32, l72)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l58, 1i64, l73, host)?;
                            l74 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l74, host)?;
                            l75 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l3, l74, l2, host)?;
                            l76 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l76, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l76, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l77 = l3;
                                    l78 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                    l80 = l79;
                                    s_i32_0 = ops::i32_load(vm, 0, l76, 8u32)?;
                                    l81 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, l77)?;
                                    ops::i32_store8(vm, 0, l82, 4u32, l78)?;
                                    ops::i32_store(vm, 0, l82, 8u32, l80)?;
                                    ops::i32_store(vm, 0, l82, 12u32, l81)?;
                                    l83 = l82;
                                    return Ok(l83);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l76, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l76, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l74, l75, s_i32_2, 0i32, 1i32, host)?;
                            l84 = s_i32_0;
                            vm.deduct_1(host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
                                    l85 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
                                    l86 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l85, 4u32)?;
                                    l87 = s_i32_0;
                                    l88 = 0i32;
                                    'blk_19: {
                                        'blk_20: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l88, l87) != 0 {
                                                break 'blk_19;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l86, ops::i32_mul(l88, 4i32)), 0u32)?;
                                            l89 = s_i32_0;
                                            'blk_21: {
                                                s_i32_1 = ops::i32_load(vm, 0, l89, 4u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l23, s_i32_1, host)?;
                                                'blk_22: {
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        s_i32_1 = ops::i32_load(vm, 0, l89, 4u32)?;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l23, s_i32_1, host)?;
                                                        l23 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l21, l89, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l88 = ops::i32_add(l88, 1i32);
                                            continue 'blk_20;
                                            break 'blk_20;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_23: {
                                if l2 != 0 {
                                    s_i32_2 = ops::i32_load(vm, 0, l76, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l74, l75, s_i32_2, 1i32, 1i32, host)?;
                                    l90 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 0u32)?;
                                    'blk_24: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l90, 4u32)?;
                                            l91 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                                            l92 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                                            l93 = s_i32_0;
                                            l94 = 0i32;
                                            'blk_25: {
                                                'blk_26: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l94, l93) != 0 {
                                                        break 'blk_25;
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l92, ops::i32_mul(l94, 4i32)), 0u32)?;
                                                    l95 = s_i32_0;
                                                    'blk_27: {
                                                        s_i32_1 = ops::i32_load(vm, 0, l95, 4u32)?;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l24, s_i32_1, host)?;
                                                        'blk_28: {
                                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                                s_i32_1 = ops::i32_load(vm, 0, l95, 4u32)?;
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l24, s_i32_1, host)?;
                                                                l24 = s_i32_0;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l22, l95, host)?;
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l94 = ops::i32_add(l94, 1i32);
                                                    continue 'blk_26;
                                                    break 'blk_26;
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l47 = ops::i32_add(l47, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l28 = ops::i32_add(l28, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 2i64, host)?;
    l96 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l21, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, s_i32_0, host)?;
    l97 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
    'blk_29: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l98 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l99 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
            l100 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            l101 = l102;
            l103 = 0i32;
            l104 = l97;
            s_i32_0 = ops::i32_load(vm, 0, l104, 0u32)?;
            l105 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l104, 4u32)?;
            l106 = s_i32_0;
            l107 = 0i32;
            'blk_30: {
                'blk_31: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l107, l106) != 0 {
                        break 'blk_30;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l105, ops::i32_mul(l107, 4i32)), 0u32)?;
                    l108 = s_i32_0;
                    'blk_32: {
                        s_i32_0 = ops::i32_load(vm, 0, l108, 12u32)?;
                        l109 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l109, 0u32)?;
                        l110 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l109, 4u32)?;
                        l111 = s_i32_0;
                        l112 = 0i32;
                        'blk_33: {
                            'blk_34: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l112, l111) != 0 {
                                    break 'blk_33;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l110, ops::i32_mul(l112, 4i32)), 0u32)?;
                                l113 = s_i32_0;
                                'blk_35: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l101, l113, host)?;
                                    l101 = s_i32_0;
                                }
                                l112 = ops::i32_add(l112, 1i32);
                                continue 'blk_34;
                                break 'blk_34;
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l108, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l98, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l108, 20u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l99, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l108, 24u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l100, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l108, 10u32)?;
                        'blk_36: {
                            if s_i32_0 != 0 {
                                l103 = 1i32;
                            } else {
                            }
                        }
                    }
                    l107 = ops::i32_add(l107, 1i32);
                    continue 'blk_31;
                    break 'blk_31;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l98, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, s_i32_0, l4, host)?;
            l114 = s_i32_0;
            l115 = 0i32;
            l116 = 0i32;
            l117 = 1i32;
            l118 = l103;
            l119 = 1i32;
            l120 = 1i32;
            l121 = 0i64;
            l122 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l123 = s_i32_1;
            ops::i64_store(vm, 0, l123, 0u32, l121)?;
            ops::i64_store(vm, 0, l123, 8u32, l122)?;
            l124 = l123;
            l125 = l4;
            l126 = l1;
            l127 = l101;
            l128 = l114;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l99, host)?;
            l129 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l100, host)?;
            l130 = s_i32_1;
            l131 = l97;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l132 = s_i32_1;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            l133 = l132;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l134 = s_i32_1;
            ops::i32_store8(vm, 0, l134, 0u32, l115)?;
            ops::i32_store8(vm, 0, l134, 1u32, l116)?;
            ops::i32_store8(vm, 0, l134, 2u32, l117)?;
            ops::i32_store8(vm, 0, l134, 3u32, l118)?;
            ops::i32_store8(vm, 0, l134, 4u32, l119)?;
            ops::i32_store8(vm, 0, l134, 5u32, l120)?;
            ops::i32_store(vm, 0, l134, 8u32, l124)?;
            ops::i32_store(vm, 0, l134, 12u32, l125)?;
            ops::i32_store(vm, 0, l134, 16u32, l126)?;
            ops::i32_store(vm, 0, l134, 20u32, l127)?;
            ops::i32_store(vm, 0, l134, 24u32, l128)?;
            ops::i32_store(vm, 0, l134, 28u32, l129)?;
            ops::i32_store(vm, 0, l134, 32u32, l130)?;
            ops::i32_store(vm, 0, l134, 36u32, l131)?;
            ops::i32_store(vm, 0, l134, 40u32, l133)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l96, l134, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l22, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, s_i32_0, host)?;
    l135 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
    'blk_37: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l136 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l137 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
            l138 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
            ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
            l139 = l140;
            l141 = 0i32;
            l142 = l135;
            s_i32_0 = ops::i32_load(vm, 0, l142, 0u32)?;
            l143 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l142, 4u32)?;
            l144 = s_i32_0;
            l145 = 0i32;
            'blk_38: {
                'blk_39: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l145, l144) != 0 {
                        break 'blk_38;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l143, ops::i32_mul(l145, 4i32)), 0u32)?;
                    l146 = s_i32_0;
                    'blk_40: {
                        s_i32_0 = ops::i32_load(vm, 0, l146, 12u32)?;
                        l147 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l147, 0u32)?;
                        l148 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l147, 4u32)?;
                        l149 = s_i32_0;
                        l150 = 0i32;
                        'blk_41: {
                            'blk_42: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l150, l149) != 0 {
                                    break 'blk_41;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l148, ops::i32_mul(l150, 4i32)), 0u32)?;
                                l151 = s_i32_0;
                                'blk_43: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l139, l151, host)?;
                                    l139 = s_i32_0;
                                }
                                l150 = ops::i32_add(l150, 1i32);
                                continue 'blk_42;
                                break 'blk_42;
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l146, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l136, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l146, 20u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l137, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l146, 24u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l138, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l146, 10u32)?;
                        'blk_44: {
                            if s_i32_0 != 0 {
                                l141 = 1i32;
                            } else {
                            }
                        }
                    }
                    l145 = ops::i32_add(l145, 1i32);
                    continue 'blk_39;
                    break 'blk_39;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l136, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, s_i32_0, l4, host)?;
            l152 = s_i32_0;
            l153 = 1i32;
            l154 = 0i32;
            l155 = 1i32;
            l156 = l141;
            l157 = 1i32;
            l158 = 1i32;
            l159 = 0i64;
            l160 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l161 = s_i32_1;
            ops::i64_store(vm, 0, l161, 0u32, l159)?;
            ops::i64_store(vm, 0, l161, 8u32, l160)?;
            l162 = l161;
            l163 = l4;
            l164 = l1;
            l165 = l139;
            vm.deduct_1(host)?;
            l166 = l152;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l137, host)?;
            l167 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l138, host)?;
            l168 = s_i32_1;
            l169 = l135;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l170 = s_i32_1;
            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
            ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
            l171 = l170;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l172 = s_i32_1;
            ops::i32_store8(vm, 0, l172, 0u32, l153)?;
            ops::i32_store8(vm, 0, l172, 1u32, l154)?;
            ops::i32_store8(vm, 0, l172, 2u32, l155)?;
            ops::i32_store8(vm, 0, l172, 3u32, l156)?;
            ops::i32_store8(vm, 0, l172, 4u32, l157)?;
            ops::i32_store8(vm, 0, l172, 5u32, l158)?;
            ops::i32_store(vm, 0, l172, 8u32, l162)?;
            ops::i32_store(vm, 0, l172, 12u32, l163)?;
            ops::i32_store(vm, 0, l172, 16u32, l164)?;
            ops::i32_store(vm, 0, l172, 20u32, l165)?;
            ops::i32_store(vm, 0, l172, 24u32, l166)?;
            ops::i32_store(vm, 0, l172, 28u32, l167)?;
            ops::i32_store(vm, 0, l172, 32u32, l168)?;
            ops::i32_store(vm, 0, l172, 36u32, l169)?;
            ops::i32_store(vm, 0, l172, 40u32, l171)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l96, l172, host)?;
        } else {
        }
    }
    l173 = l3;
    l174 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l96, host)?;
    l175 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l176 = s_i32_0;
    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
    l177 = l176;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l178 = s_i32_0;
    ops::i32_store(vm, 0, l178, 0u32, l173)?;
    ops::i32_store8(vm, 0, l178, 4u32, l174)?;
    ops::i32_store(vm, 0, l178, 8u32, l175)?;
    ops::i32_store(vm, 0, l178, 12u32, l177)?;
    l179 = l178;
    return Ok(l179);
    }

    #[inline(never)]
    pub fn f_2eb67990b5d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 1114686i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l2, l1, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l2;
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l7)?;
            ops::i32_store8(vm, 0, l13, 4u32, l8)?;
            ops::i32_store8(vm, 0, l13, 5u32, l9)?;
            ops::i32_store(vm, 0, l13, 8u32, l11)?;
            ops::i32_store(vm, 0, l13, 12u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l17 = s_i32_0;
    l18 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l18, l17) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
            l19 = s_i32_0;
            'blk_4: {
                l20 = 1114758i64;
                l21 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l22 = s_i32_2;
                ops::i64_store(vm, 0, l22, 0u32, l20)?;
                ops::i64_store(vm, 0, l22, 8u32, l21)?;
                s_i32_4 = ops::i32_load(vm, 0, l19, 0u32)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_4, host)?;
                l23 = 1114112i64;
                l24 = 0i64;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l25 = s_i32_6;
                ops::i64_store(vm, 0, l25, 0u32, l23)?;
                ops::i64_store(vm, 0, l25, 8u32, l24)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l2, 1i32, l22, 1i32, s_i32_4, 0i32, l25, host)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l27 = l2;
                        l28 = 0i32;
                        l29 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l30 = s_i32_0;
                        ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                        ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                        l31 = l30;
                        s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
                        l32 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l33 = s_i32_0;
                        ops::i32_store(vm, 0, l33, 0u32, l27)?;
                        ops::i32_store8(vm, 0, l33, 4u32, l28)?;
                        ops::i32_store8(vm, 0, l33, 5u32, l29)?;
                        ops::i32_store(vm, 0, l33, 8u32, l31)?;
                        ops::i32_store(vm, 0, l33, 12u32, l32)?;
                        l34 = l33;
                        return Ok(l34);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                l35 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                l37 = s_i32_0;
                l38 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l38, l37) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l36, ops::i32_mul(l38, 4i32)), 0u32)?;
                        l39 = s_i32_0;
                        'blk_8: {
                            s_i32_0 = ops::i32_load(vm, 0, l39, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l40, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l2, l40, host)?;
                                    l41 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                                    l2 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l42 = l2;
                                            l43 = 0i32;
                                            l44 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l45 = s_i32_0;
                                            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                            l46 = l45;
                                            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                                            l47 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l48 = s_i32_0;
                                            ops::i32_store(vm, 0, l48, 0u32, l42)?;
                                            ops::i32_store8(vm, 0, l48, 4u32, l43)?;
                                            ops::i32_store8(vm, 0, l48, 5u32, l44)?;
                                            ops::i32_store(vm, 0, l48, 8u32, l46)?;
                                            ops::i32_store(vm, 0, l48, 12u32, l47)?;
                                            l49 = l48;
                                            return Ok(l49);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                                            l50 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = ops::i64_load(vm, 0, l50, 8u32)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l41, 8u32)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                                    s_i32_0 = ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    l51 = l2;
                                                    l52 = 1i32;
                                                    l53 = 1i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
                                                    l54 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l55 = s_i32_0;
                                                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                                    l56 = l55;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l57 = s_i32_0;
                                                    ops::i32_store(vm, 0, l57, 0u32, l51)?;
                                                    ops::i32_store8(vm, 0, l57, 4u32, l52)?;
                                                    ops::i32_store8(vm, 0, l57, 5u32, l53)?;
                                                    ops::i32_store(vm, 0, l57, 8u32, l54)?;
                                                    ops::i32_store(vm, 0, l57, 12u32, l56)?;
                                                    l58 = l57;
                                                    return Ok(l58);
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
                        l38 = ops::i32_add(l38, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l18 = ops::i32_add(l18, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l59 = l2;
    l60 = 1i32;
    l61 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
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
    ops::i32_store(vm, 0, l66, 0u32, l59)?;
    ops::i32_store8(vm, 0, l66, 4u32, l60)?;
    ops::i32_store8(vm, 0, l66, 5u32, l61)?;
    ops::i32_store(vm, 0, l66, 8u32, l63)?;
    ops::i32_store(vm, 0, l66, 12u32, l65)?;
    l67 = l66;
    return Ok(l67);
    }

    #[inline(never)]
    pub fn f_b929a22c04da(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 0i64;
    l2 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_1;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l4, 16u32, 48i32)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    l6 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 40i64, host)?;
    l7 = s_i32_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_1;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l10, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l11 = 10i64;
            l12 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_1;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l6, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                    l15 = s_i32_0;
                    s_i32_0 = l15;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 8u32)?;
                    l16 = s_i32_0;
                    l17 = 0i64;
                    l18 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i32_0 = l19;
                }
            }
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 1u32)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_and(ops::i32_add(48i32, l22), 255i32);
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 2u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = 48i32;
                }
            }
            l24 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l7, l24, host)?;
            l25 = 10i64;
            l26 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_1;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l6, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = l29;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 8u32)?;
                    l30 = s_i32_0;
                    l31 = 0i64;
                    l32 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i64_store(vm, 0, l33, 0u32, l31)?;
                    ops::i64_store(vm, 0, l33, 8u32, l32)?;
                    s_i32_0 = l33;
                }
            }
            l6 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l7, host)?;
    l34 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
    l36 = ops::i64_extend_i32_u(s_i32_0);
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l36, 0i64)) != 0 {
                break 'blk_7;
            }
            l36 = ops::i64_sub(l36, 1i64);
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l34, l36, 48i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l35, s_i32_1, host)?;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l35, host)?;
    l37 = s_i32_0;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_82f74da807e0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    l2 = 3342336i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 24i64, host)?;
            l5 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, 108i32, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
            l6 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    l7 = 2228224i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l9, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 10i64, host)?;
            l10 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l10, 102i32, host)?;
            l11 = 2228224i64;
            l12 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_2;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l1, l13, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l10, host)?;
            l14 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
        }
    }
    l15 = 1114112i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l17, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l18 = 1114112i64;
            l19 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l1, l20, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 12i64, host)?;
    l21 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l21, 117i32, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l21, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l21, host)?;
    l22 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
    }

    #[inline(never)]
    pub fn f_82f74da807e0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_82f74da807e0_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9fd8b7a44181_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    let __t0 = s_i32_0;
    let __t1 = l1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_9fd8b7a44181(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9fd8b7a44181_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e8510d5f1150(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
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
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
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
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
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
    let mut l179: i64 = 0i64;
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
    let mut l190: i64 = 0i64;
    let mut l191: i64 = 0i64;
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
    let mut l216: i64 = 0i64;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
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
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i64 = 0i64;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i64 = 0i64;
    let mut l246: i64 = 0i64;
    let mut l247: i32 = 0i32;
    let mut l248: i64 = 0i64;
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
    let mut l262: i64 = 0i64;
    let mut l263: i32 = 0i32;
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
    let mut l275: i64 = 0i64;
    let mut l276: i64 = 0i64;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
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
    let mut l312: i32 = 0i32;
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
    let mut l323: i64 = 0i64;
    let mut l324: i32 = 0i32;
    let mut l325: i64 = 0i64;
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
    let mut l336: i64 = 0i64;
    let mut l337: i64 = 0i64;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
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
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i64 = 0i64;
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
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut l379: i64 = 0i64;
    let mut l380: i32 = 0i32;
    let mut l381: i64 = 0i64;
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
    let mut l409: i32 = 0i32;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i64 = 0i64;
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
    let mut l438: i64 = 0i64;
    let mut l439: i64 = 0i64;
    let mut l440: i32 = 0i32;
    let mut l441: i64 = 0i64;
    let mut l442: i32 = 0i32;
    let mut l443: i32 = 0i32;
    let mut l444: i64 = 0i64;
    let mut l445: i32 = 0i32;
    let mut l446: i32 = 0i32;
    let mut l447: i64 = 0i64;
    let mut l448: i64 = 0i64;
    let mut l449: i64 = 0i64;
    let mut l450: i32 = 0i32;
    let mut l451: i64 = 0i64;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i64 = 0i64;
    let mut l455: i32 = 0i32;
    let mut l456: i32 = 0i32;
    let mut l457: i64 = 0i64;
    let mut l458: i64 = 0i64;
    let mut l459: i64 = 0i64;
    let mut l460: i64 = 0i64;
    let mut l461: i32 = 0i32;
    let mut l462: i32 = 0i32;
    let mut l463: i32 = 0i32;
    let mut l464: i32 = 0i32;
    let mut l465: i32 = 0i32;
    let mut l466: i32 = 0i32;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i64 = 0i64;
    let mut l470: i64 = 0i64;
    let mut l471: i32 = 0i32;
    let mut l472: i32 = 0i32;
    let mut l473: i32 = 0i32;
    let mut l474: i32 = 0i32;
    let mut l475: i32 = 0i32;
    let mut l476: i32 = 0i32;
    let mut l477: i32 = 0i32;
    let mut l478: i32 = 0i32;
    let mut l479: i32 = 0i32;
    let mut l480: i64 = 0i64;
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
    let mut l493: i32 = 0i32;
    let mut l494: i64 = 0i64;
    let mut l495: i32 = 0i32;
    let mut l496: i64 = 0i64;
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
    let mut l507: i64 = 0i64;
    let mut l508: i64 = 0i64;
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
    let mut l520: i32 = 0i32;
    let mut l521: i32 = 0i32;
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
    let mut l533: i64 = 0i64;
    let mut l534: i32 = 0i32;
    let mut l535: i32 = 0i32;
    let mut l536: i32 = 0i32;
    let mut l537: i32 = 0i32;
    let mut l538: i32 = 0i32;
    let mut l539: i32 = 0i32;
    let mut l540: i32 = 0i32;
    let mut l541: i32 = 0i32;
    let mut l542: i32 = 0i32;
    let mut l543: i64 = 0i64;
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
    let mut l555: i64 = 0i64;
    let mut l556: i32 = 0i32;
    let mut l557: i64 = 0i64;
    let mut l558: i32 = 0i32;
    let mut l559: i32 = 0i32;
    let mut l560: i32 = 0i32;
    let mut l561: i32 = 0i32;
    let mut l562: i32 = 0i32;
    let mut l563: i32 = 0i32;
    let mut l564: i32 = 0i32;
    let mut l565: i32 = 0i32;
    let mut l566: i32 = 0i32;
    let mut l567: i32 = 0i32;
    let mut l568: i64 = 0i64;
    let mut l569: i64 = 0i64;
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
    let mut l585: i32 = 0i32;
    let mut l586: i32 = 0i32;
    let mut l587: i32 = 0i32;
    let mut l588: i32 = 0i32;
    let mut l589: i32 = 0i32;
    let mut l590: i32 = 0i32;
    let mut l591: i32 = 0i32;
    let mut l592: i32 = 0i32;
    let mut l593: i32 = 0i32;
    let mut l594: i64 = 0i64;
    let mut l595: i32 = 0i32;
    let mut l596: i32 = 0i32;
    let mut l597: i32 = 0i32;
    let mut l598: i32 = 0i32;
    let mut l599: i32 = 0i32;
    let mut l600: i32 = 0i32;
    let mut l601: i32 = 0i32;
    let mut l602: i32 = 0i32;
    let mut l603: i32 = 0i32;
    let mut l604: i64 = 0i64;
    let mut l605: i32 = 0i32;
    let mut l606: i64 = 0i64;
    let mut l607: i32 = 0i32;
    let mut l608: i32 = 0i32;
    let mut l609: i64 = 0i64;
    let mut l610: i32 = 0i32;
    let mut l611: i32 = 0i32;
    let mut l612: i64 = 0i64;
    let mut l613: i64 = 0i64;
    let mut l614: i64 = 0i64;
    let mut l615: i32 = 0i32;
    let mut l616: i64 = 0i64;
    let mut l617: i32 = 0i32;
    let mut l618: i32 = 0i32;
    let mut l619: i64 = 0i64;
    let mut l620: i32 = 0i32;
    let mut l621: i32 = 0i32;
    let mut l622: i64 = 0i64;
    let mut l623: i64 = 0i64;
    let mut l624: i32 = 0i32;
    let mut l625: i64 = 0i64;
    let mut l626: i32 = 0i32;
    let mut l627: i32 = 0i32;
    let mut l628: i32 = 0i32;
    let mut l629: i32 = 0i32;
    let mut l630: i32 = 0i32;
    let mut l631: i32 = 0i32;
    let mut l632: i32 = 0i32;
    let mut l633: i32 = 0i32;
    let mut l634: i32 = 0i32;
    let mut l635: i32 = 0i32;
    let mut l636: i64 = 0i64;
    let mut l637: i64 = 0i64;
    let mut l638: i32 = 0i32;
    let mut l639: i32 = 0i32;
    let mut l640: i32 = 0i32;
    let mut l641: i32 = 0i32;
    let mut l642: i32 = 0i32;
    let mut l643: i32 = 0i32;
    let mut l644: i32 = 0i32;
    let mut l645: i32 = 0i32;
    let mut l646: i32 = 0i32;
    let mut l647: i32 = 0i32;
    let mut l648: i32 = 0i32;
    let mut l649: i32 = 0i32;
    let mut l650: i32 = 0i32;
    let mut l651: i32 = 0i32;
    let mut l652: i32 = 0i32;
    let mut l653: i32 = 0i32;
    let mut l654: i32 = 0i32;
    let mut l655: i32 = 0i32;
    let mut l656: i32 = 0i32;
    let mut l657: i32 = 0i32;
    let mut l658: i32 = 0i32;
    let mut l659: i32 = 0i32;
    let mut l660: i32 = 0i32;
    let mut l661: i32 = 0i32;
    let mut l662: i64 = 0i64;
    let mut l663: i64 = 0i64;
    let mut l664: i32 = 0i32;
    let mut l665: i32 = 0i32;
    let mut l666: i32 = 0i32;
    let mut l667: i32 = 0i32;
    let mut l668: i32 = 0i32;
    let mut l669: i32 = 0i32;
    let mut l670: i32 = 0i32;
    let mut l671: i32 = 0i32;
    let mut l672: i64 = 0i64;
    let mut l673: i32 = 0i32;
    let mut l674: i32 = 0i32;
    let mut l675: i32 = 0i32;
    let mut l676: i32 = 0i32;
    let mut l677: i32 = 0i32;
    let mut l678: i32 = 0i32;
    let mut l679: i32 = 0i32;
    let mut l680: i32 = 0i32;
    let mut l681: i32 = 0i32;
    let mut l682: i32 = 0i32;
    let mut l683: i64 = 0i64;
    let mut l684: i64 = 0i64;
    let mut l685: i32 = 0i32;
    let mut l686: i32 = 0i32;
    let mut l687: i32 = 0i32;
    let mut l688: i32 = 0i32;
    let mut l689: i32 = 0i32;
    let mut l690: i32 = 0i32;
    let mut l691: i32 = 0i32;
    let mut l692: i32 = 0i32;
    let mut l693: i32 = 0i32;
    let mut l694: i32 = 0i32;
    let mut l695: i64 = 0i64;
    let mut l696: i32 = 0i32;
    let mut l697: i32 = 0i32;
    let mut l698: i32 = 0i32;
    let mut l699: i32 = 0i32;
    let mut l700: i32 = 0i32;
    let mut l701: i32 = 0i32;
    let mut l702: i32 = 0i32;
    let mut l703: i32 = 0i32;
    let mut l704: i32 = 0i32;
    let mut l705: i32 = 0i32;
    let mut l706: i64 = 0i64;
    let mut l707: i64 = 0i64;
    let mut l708: i32 = 0i32;
    let mut l709: i32 = 0i32;
    let mut l710: i32 = 0i32;
    let mut l711: i32 = 0i32;
    let mut l712: i32 = 0i32;
    let mut l713: i32 = 0i32;
    let mut l714: i32 = 0i32;
    let mut l715: i32 = 0i32;
    let mut l716: i32 = 0i32;
    let mut l717: i32 = 0i32;
    let mut l718: i32 = 0i32;
    let mut l719: i32 = 0i32;
    let mut l720: i32 = 0i32;
    let mut l721: i32 = 0i32;
    let mut l722: i32 = 0i32;
    let mut l723: i32 = 0i32;
    let mut l724: i32 = 0i32;
    let mut l725: i32 = 0i32;
    let mut l726: i32 = 0i32;
    let mut l727: i32 = 0i32;
    let mut l728: i32 = 0i32;
    let mut l729: i32 = 0i32;
    let mut l730: i32 = 0i32;
    let mut l731: i32 = 0i32;
    let mut l732: i32 = 0i32;
    let mut l733: i64 = 0i64;
    let mut l734: i64 = 0i64;
    let mut l735: i32 = 0i32;
    let mut l736: i64 = 0i64;
    let mut l737: i32 = 0i32;
    let mut l738: i32 = 0i32;
    let mut l739: i64 = 0i64;
    let mut l740: i32 = 0i32;
    let mut l741: i32 = 0i32;
    let mut l742: i64 = 0i64;
    let mut l743: i64 = 0i64;
    let mut l744: i32 = 0i32;
    let mut l745: i64 = 0i64;
    let mut l746: i32 = 0i32;
    let mut l747: i32 = 0i32;
    let mut l748: i32 = 0i32;
    let mut l749: i32 = 0i32;
    let mut l750: i32 = 0i32;
    let mut l751: i32 = 0i32;
    let mut l752: i32 = 0i32;
    let mut l753: i32 = 0i32;
    let mut l754: i32 = 0i32;
    let mut l755: i32 = 0i32;
    let mut l756: i64 = 0i64;
    let mut l757: i64 = 0i64;
    let mut l758: i32 = 0i32;
    let mut l759: i32 = 0i32;
    let mut l760: i32 = 0i32;
    let mut l761: i32 = 0i32;
    let mut l762: i32 = 0i32;
    let mut l763: i32 = 0i32;
    let mut l764: i32 = 0i32;
    let mut l765: i32 = 0i32;
    let mut l766: i32 = 0i32;
    let mut l767: i32 = 0i32;
    let mut l768: i32 = 0i32;
    let mut l769: i32 = 0i32;
    let mut l770: i32 = 0i32;
    let mut l771: i32 = 0i32;
    let mut l772: i32 = 0i32;
    let mut l773: i32 = 0i32;
    let mut l774: i32 = 0i32;
    let mut l775: i32 = 0i32;
    let mut l776: i32 = 0i32;
    let mut l777: i32 = 0i32;
    let mut l778: i32 = 0i32;
    let mut l779: i32 = 0i32;
    let mut l780: i32 = 0i32;
    let mut l781: i32 = 0i32;
    let mut l782: i64 = 0i64;
    let mut l783: i32 = 0i32;
    let mut l784: i32 = 0i32;
    let mut l785: i64 = 0i64;
    let mut l786: i32 = 0i32;
    let mut l787: i64 = 0i64;
    let mut l788: i32 = 0i32;
    let mut l789: i32 = 0i32;
    let mut l790: i32 = 0i32;
    let mut l791: i32 = 0i32;
    let mut l792: i32 = 0i32;
    let mut l793: i32 = 0i32;
    let mut l794: i32 = 0i32;
    let mut l795: i32 = 0i32;
    let mut l796: i32 = 0i32;
    let mut l797: i32 = 0i32;
    let mut l798: i64 = 0i64;
    let mut l799: i64 = 0i64;
    let mut l800: i32 = 0i32;
    let mut l801: i64 = 0i64;
    let mut l802: i32 = 0i32;
    let mut l803: i32 = 0i32;
    let mut l804: i64 = 0i64;
    let mut l805: i32 = 0i32;
    let mut l806: i32 = 0i32;
    let mut l807: i64 = 0i64;
    let mut l808: i64 = 0i64;
    let mut l809: i32 = 0i32;
    let mut l810: i64 = 0i64;
    let mut l811: i32 = 0i32;
    let mut l812: i32 = 0i32;
    let mut l813: i32 = 0i32;
    let mut l814: i32 = 0i32;
    let mut l815: i32 = 0i32;
    let mut l816: i32 = 0i32;
    let mut l817: i32 = 0i32;
    let mut l818: i32 = 0i32;
    let mut l819: i32 = 0i32;
    let mut l820: i32 = 0i32;
    let mut l821: i32 = 0i32;
    let mut l822: i32 = 0i32;
    let mut l823: i32 = 0i32;
    let mut l824: i64 = 0i64;
    let mut l825: i64 = 0i64;
    let mut l826: i32 = 0i32;
    let mut l827: i32 = 0i32;
    let mut l828: i32 = 0i32;
    let mut l829: i32 = 0i32;
    let mut l830: i32 = 0i32;
    let mut l831: i32 = 0i32;
    let mut l832: i32 = 0i32;
    let mut l833: i32 = 0i32;
    let mut l834: i32 = 0i32;
    let mut l835: i64 = 0i64;
    let mut l836: i32 = 0i32;
    let mut l837: i32 = 0i32;
    let mut l838: i32 = 0i32;
    let mut l839: i32 = 0i32;
    let mut l840: i32 = 0i32;
    let mut l841: i32 = 0i32;
    let mut l842: i32 = 0i32;
    let mut l843: i32 = 0i32;
    let mut l844: i32 = 0i32;
    let mut l845: i32 = 0i32;
    let mut l846: i32 = 0i32;
    let mut l847: i32 = 0i32;
    let mut l848: i64 = 0i64;
    let mut l849: i64 = 0i64;
    let mut l850: i32 = 0i32;
    let mut l851: i32 = 0i32;
    let mut l852: i32 = 0i32;
    let mut l853: i32 = 0i32;
    let mut l854: i32 = 0i32;
    let mut l855: i32 = 0i32;
    let mut l856: i32 = 0i32;
    let mut l857: i32 = 0i32;
    let mut l858: i32 = 0i32;
    let mut l859: i32 = 0i32;
    let mut l860: i64 = 0i64;
    let mut l861: i32 = 0i32;
    let mut l862: i32 = 0i32;
    let mut l863: i32 = 0i32;
    let mut l864: i32 = 0i32;
    let mut l865: i32 = 0i32;
    let mut l866: i32 = 0i32;
    let mut l867: i32 = 0i32;
    let mut l868: i32 = 0i32;
    let mut l869: i32 = 0i32;
    let mut l870: i32 = 0i32;
    let mut l871: i32 = 0i32;
    let mut l872: i32 = 0i32;
    let mut l873: i64 = 0i64;
    let mut l874: i64 = 0i64;
    let mut l875: i32 = 0i32;
    let mut l876: i32 = 0i32;
    let mut l877: i32 = 0i32;
    let mut l878: i32 = 0i32;
    let mut l879: i32 = 0i32;
    let mut l880: i32 = 0i32;
    let mut l881: i32 = 0i32;
    let mut l882: i32 = 0i32;
    let mut l883: i32 = 0i32;
    let mut l884: i32 = 0i32;
    let mut l885: i64 = 0i64;
    let mut l886: i32 = 0i32;
    let mut l887: i32 = 0i32;
    let mut l888: i32 = 0i32;
    let mut l889: i32 = 0i32;
    let mut l890: i32 = 0i32;
    let mut l891: i32 = 0i32;
    let mut l892: i32 = 0i32;
    let mut l893: i32 = 0i32;
    let mut l894: i32 = 0i32;
    let mut l895: i32 = 0i32;
    let mut l896: i64 = 0i64;
    let mut l897: i32 = 0i32;
    let mut l898: i32 = 0i32;
    let mut l899: i32 = 0i32;
    let mut l900: i32 = 0i32;
    let mut l901: i32 = 0i32;
    let mut l902: i32 = 0i32;
    let mut l903: i32 = 0i32;
    let mut l904: i32 = 0i32;
    let mut l905: i32 = 0i32;
    let mut l906: i32 = 0i32;
    let mut l907: i32 = 0i32;
    let mut l908: i32 = 0i32;
    let mut l909: i64 = 0i64;
    let mut l910: i32 = 0i32;
    let mut l911: i32 = 0i32;
    let mut l912: i32 = 0i32;
    let mut l913: i32 = 0i32;
    let mut l914: i32 = 0i32;
    let mut l915: i32 = 0i32;
    let mut l916: i32 = 0i32;
    let mut l917: i32 = 0i32;
    let mut l918: i32 = 0i32;
    let mut l919: i64 = 0i64;
    let mut l920: i32 = 0i32;
    let mut l921: i32 = 0i32;
    let mut l922: i32 = 0i32;
    let mut l923: i32 = 0i32;
    let mut l924: i32 = 0i32;
    let mut l925: i32 = 0i32;
    let mut l926: i32 = 0i32;
    let mut l927: i32 = 0i32;
    let mut l928: i32 = 0i32;
    let mut l929: i32 = 0i32;
    let mut l930: i32 = 0i32;
    let mut l931: i64 = 0i64;
    let mut l932: i32 = 0i32;
    let mut l933: i32 = 0i32;
    let mut l934: i32 = 0i32;
    let mut l935: i32 = 0i32;
    let mut l936: i32 = 0i32;
    let mut l937: i32 = 0i32;
    let mut l938: i32 = 0i32;
    let mut l939: i32 = 0i32;
    let mut l940: i32 = 0i32;
    let mut l941: i32 = 0i32;
    let mut l942: i64 = 0i64;
    let mut l943: i64 = 0i64;
    let mut l944: i32 = 0i32;
    let mut l945: i32 = 0i32;
    let mut l946: i32 = 0i32;
    let mut l947: i32 = 0i32;
    let mut l948: i32 = 0i32;
    let mut l949: i32 = 0i32;
    let mut l950: i32 = 0i32;
    let mut l951: i32 = 0i32;
    let mut l952: i32 = 0i32;
    let mut l953: i32 = 0i32;
    let mut l954: i32 = 0i32;
    let mut l955: i32 = 0i32;
    let mut l956: i32 = 0i32;
    let mut l957: i32 = 0i32;
    let mut l958: i32 = 0i32;
    let mut l959: i32 = 0i32;
    let mut l960: i32 = 0i32;
    let mut l961: i32 = 0i32;
    let mut l962: i32 = 0i32;
    let mut l963: i32 = 0i32;
    let mut l964: i32 = 0i32;
    let mut l965: i32 = 0i32;
    let mut l966: i32 = 0i32;
    let mut l967: i64 = 0i64;
    let mut l968: i64 = 0i64;
    let mut l969: i64 = 0i64;
    let mut l970: i32 = 0i32;
    let mut l971: i32 = 0i32;
    let mut l972: i32 = 0i32;
    let mut l973: i32 = 0i32;
    let mut l974: i64 = 0i64;
    let mut l975: i32 = 0i32;
    let mut l976: i64 = 0i64;
    let mut l977: i32 = 0i32;
    let mut l978: i32 = 0i32;
    let mut l979: i32 = 0i32;
    let mut l980: i32 = 0i32;
    let mut l981: i32 = 0i32;
    let mut l982: i32 = 0i32;
    let mut l983: i32 = 0i32;
    let mut l984: i32 = 0i32;
    let mut l985: i32 = 0i32;
    let mut l986: i32 = 0i32;
    let mut l987: i64 = 0i64;
    let mut l988: i64 = 0i64;
    let mut l989: i32 = 0i32;
    let mut l990: i32 = 0i32;
    let mut l991: i32 = 0i32;
    let mut l992: i32 = 0i32;
    let mut l993: i32 = 0i32;
    let mut l994: i32 = 0i32;
    let mut l995: i32 = 0i32;
    let mut l996: i32 = 0i32;
    let mut l997: i32 = 0i32;
    let mut l998: i32 = 0i32;
    let mut l999: i32 = 0i32;
    let mut l1000: i32 = 0i32;
    let mut l1001: i32 = 0i32;
    let mut l1002: i32 = 0i32;
    let mut l1003: i32 = 0i32;
    let mut l1004: i32 = 0i32;
    let mut l1005: i32 = 0i32;
    let mut l1006: i32 = 0i32;
    let mut l1007: i32 = 0i32;
    let mut l1008: i32 = 0i32;
    let mut l1009: i32 = 0i32;
    let mut l1010: i32 = 0i32;
    let mut l1011: i32 = 0i32;
    let mut l1012: i32 = 0i32;
    let mut l1013: i32 = 0i32;
    let mut l1014: i32 = 0i32;
    let mut l1015: i32 = 0i32;
    let mut l1016: i64 = 0i64;
    let mut l1017: i32 = 0i32;
    let mut l1018: i64 = 0i64;
    let mut l1019: i32 = 0i32;
    let mut l1020: i32 = 0i32;
    let mut l1021: i32 = 0i32;
    let mut l1022: i32 = 0i32;
    let mut l1023: i32 = 0i32;
    let mut l1024: i32 = 0i32;
    let mut l1025: i32 = 0i32;
    let mut l1026: i32 = 0i32;
    let mut l1027: i32 = 0i32;
    let mut l1028: i32 = 0i32;
    let mut l1029: i64 = 0i64;
    let mut l1030: i64 = 0i64;
    let mut l1031: i32 = 0i32;
    let mut l1032: i32 = 0i32;
    let mut l1033: i32 = 0i32;
    let mut l1034: i32 = 0i32;
    let mut l1035: i32 = 0i32;
    let mut l1036: i32 = 0i32;
    let mut l1037: i32 = 0i32;
    let mut l1038: i32 = 0i32;
    let mut l1039: i32 = 0i32;
    let mut l1040: i32 = 0i32;
    let mut l1041: i32 = 0i32;
    let mut l1042: i32 = 0i32;
    let mut l1043: i32 = 0i32;
    let mut l1044: i32 = 0i32;
    let mut l1045: i32 = 0i32;
    let mut l1046: i32 = 0i32;
    let mut l1047: i32 = 0i32;
    let mut l1048: i32 = 0i32;
    let mut l1049: i32 = 0i32;
    let mut l1050: i32 = 0i32;
    let mut l1051: i32 = 0i32;
    let mut l1052: i32 = 0i32;
    let mut l1053: i32 = 0i32;
    let mut l1054: i32 = 0i32;
    let mut l1055: i64 = 0i64;
    let mut l1056: i32 = 0i32;
    let mut l1057: i32 = 0i32;
    let mut l1058: i32 = 0i32;
    let mut l1059: i32 = 0i32;
    let mut l1060: i32 = 0i32;
    let mut l1061: i32 = 0i32;
    let mut l1062: i32 = 0i32;
    let mut l1063: i32 = 0i32;
    let mut l1064: i32 = 0i32;
    let mut l1065: i32 = 0i32;
    let mut l1066: i64 = 0i64;
    let mut l1067: i64 = 0i64;
    let mut l1068: i32 = 0i32;
    let mut l1069: i32 = 0i32;
    let mut l1070: i32 = 0i32;
    let mut l1071: i32 = 0i32;
    let mut l1072: i32 = 0i32;
    let mut l1073: i32 = 0i32;
    let mut l1074: i32 = 0i32;
    let mut l1075: i32 = 0i32;
    let mut l1076: i32 = 0i32;
    let mut l1077: i32 = 0i32;
    let mut l1078: i32 = 0i32;
    let mut l1079: i32 = 0i32;
    let mut l1080: i32 = 0i32;
    let mut l1081: i32 = 0i32;
    let mut l1082: i32 = 0i32;
    let mut l1083: i32 = 0i32;
    let mut l1084: i32 = 0i32;
    let mut l1085: i32 = 0i32;
    let mut l1086: i32 = 0i32;
    let mut l1087: i32 = 0i32;
    let mut l1088: i32 = 0i32;
    let mut l1089: i32 = 0i32;
    let mut l1090: i32 = 0i32;
    let mut l1091: i32 = 0i32;
    let mut l1092: i32 = 0i32;
    let mut l1093: i32 = 0i32;
    let mut l1094: i32 = 0i32;
    let mut l1095: i32 = 0i32;
    let mut l1096: i64 = 0i64;
    let mut l1097: i32 = 0i32;
    let mut l1098: i64 = 0i64;
    let mut l1099: i32 = 0i32;
    let mut l1100: i32 = 0i32;
    let mut l1101: i32 = 0i32;
    let mut l1102: i32 = 0i32;
    let mut l1103: i32 = 0i32;
    let mut l1104: i32 = 0i32;
    let mut l1105: i32 = 0i32;
    let mut l1106: i32 = 0i32;
    let mut l1107: i32 = 0i32;
    let mut l1108: i32 = 0i32;
    let mut l1109: i64 = 0i64;
    let mut l1110: i64 = 0i64;
    let mut l1111: i32 = 0i32;
    let mut l1112: i32 = 0i32;
    let mut l1113: i32 = 0i32;
    let mut l1114: i32 = 0i32;
    let mut l1115: i32 = 0i32;
    let mut l1116: i32 = 0i32;
    let mut l1117: i32 = 0i32;
    let mut l1118: i32 = 0i32;
    let mut l1119: i32 = 0i32;
    let mut l1120: i32 = 0i32;
    let mut l1121: i32 = 0i32;
    let mut l1122: i32 = 0i32;
    let mut l1123: i32 = 0i32;
    let mut l1124: i32 = 0i32;
    let mut l1125: i32 = 0i32;
    let mut l1126: i32 = 0i32;
    let mut l1127: i32 = 0i32;
    let mut l1128: i32 = 0i32;
    let mut l1129: i32 = 0i32;
    let mut l1130: i32 = 0i32;
    let mut l1131: i32 = 0i32;
    let mut l1132: i32 = 0i32;
    let mut l1133: i32 = 0i32;
    let mut l1134: i32 = 0i32;
    let mut l1135: i32 = 0i32;
    let mut l1136: i32 = 0i32;
    let mut l1137: i32 = 0i32;
    let mut l1138: i32 = 0i32;
    let mut l1139: i32 = 0i32;
    let mut l1140: i32 = 0i32;
    let mut l1141: i32 = 0i32;
    let mut l1142: i32 = 0i32;
    let mut l1143: i32 = 0i32;
    let mut l1144: i32 = 0i32;
    let mut l1145: i32 = 0i32;
    let mut l1146: i32 = 0i32;
    let mut l1147: i32 = 0i32;
    let mut l1148: i32 = 0i32;
    let mut l1149: i32 = 0i32;
    let mut l1150: i32 = 0i32;
    let mut l1151: i32 = 0i32;
    let mut l1152: i32 = 0i32;
    let mut l1153: i32 = 0i32;
    let mut l1154: i32 = 0i32;
    let mut l1155: i32 = 0i32;
    let mut l1156: i32 = 0i32;
    let mut l1157: i32 = 0i32;
    let mut l1158: i32 = 0i32;
    let mut l1159: i32 = 0i32;
    let mut l1160: i32 = 0i32;
    let mut l1161: i32 = 0i32;
    let mut l1162: i32 = 0i32;
    let mut l1163: i32 = 0i32;
    let mut l1164: i32 = 0i32;
    let mut l1165: i32 = 0i32;
    let mut l1166: i32 = 0i32;
    let mut l1167: i32 = 0i32;
    let mut l1168: i32 = 0i32;
    let mut l1169: i32 = 0i32;
    let mut l1170: i32 = 0i32;
    let mut l1171: i32 = 0i32;
    let mut l1172: i64 = 0i64;
    let mut l1173: i32 = 0i32;
    let mut l1174: i32 = 0i32;
    let mut l1175: i64 = 0i64;
    let mut l1176: i64 = 0i64;
    let mut l1177: i64 = 0i64;
    let mut l1178: i64 = 0i64;
    let mut l1179: i32 = 0i32;
    let mut l1180: i32 = 0i32;
    let mut l1181: i32 = 0i32;
    let mut l1182: i32 = 0i32;
    let mut l1183: i32 = 0i32;
    let mut l1184: i32 = 0i32;
    let mut l1185: i32 = 0i32;
    let mut l1186: i32 = 0i32;
    let mut l1187: i32 = 0i32;
    let mut l1188: i32 = 0i32;
    let mut l1189: i64 = 0i64;
    let mut l1190: i32 = 0i32;
    let mut l1191: i32 = 0i32;
    let mut l1192: i32 = 0i32;
    let mut l1193: i32 = 0i32;
    let mut l1194: i32 = 0i32;
    let mut l1195: i32 = 0i32;
    let mut l1196: i32 = 0i32;
    let mut l1197: i32 = 0i32;
    let mut l1198: i32 = 0i32;
    let mut l1199: i32 = 0i32;
    let mut l1200: i64 = 0i64;
    let mut l1201: i64 = 0i64;
    let mut l1202: i32 = 0i32;
    let mut l1203: i32 = 0i32;
    let mut l1204: i32 = 0i32;
    let mut l1205: i32 = 0i32;
    let mut l1206: i32 = 0i32;
    let mut l1207: i32 = 0i32;
    let mut l1208: i32 = 0i32;
    let mut l1209: i32 = 0i32;
    let mut l1210: i32 = 0i32;
    let mut l1211: i32 = 0i32;
    let mut l1212: i32 = 0i32;
    let mut l1213: i32 = 0i32;
    let mut l1214: i32 = 0i32;
    let mut l1215: i32 = 0i32;
    let mut l1216: i32 = 0i32;
    let mut l1217: i32 = 0i32;
    let mut l1218: i32 = 0i32;
    let mut l1219: i32 = 0i32;
    let mut l1220: i32 = 0i32;
    let mut l1221: i32 = 0i32;
    let mut l1222: i32 = 0i32;
    let mut l1223: i32 = 0i32;
    let mut l1224: i32 = 0i32;
    let mut l1225: i32 = 0i32;
    let mut l1226: i32 = 0i32;
    let mut l1227: i64 = 0i64;
    let mut l1228: i64 = 0i64;
    let mut l1229: i32 = 0i32;
    let mut l1230: i32 = 0i32;
    let mut l1231: i32 = 0i32;
    let mut l1232: i32 = 0i32;
    let mut l1233: i32 = 0i32;
    let mut l1234: i32 = 0i32;
    let mut l1235: i32 = 0i32;
    let mut l1236: i32 = 0i32;
    let mut l1237: i32 = 0i32;
    let mut l1238: i32 = 0i32;
    let mut l1239: i64 = 0i64;
    let mut l1240: i32 = 0i32;
    let mut l1241: i32 = 0i32;
    let mut l1242: i32 = 0i32;
    let mut l1243: i32 = 0i32;
    let mut l1244: i32 = 0i32;
    let mut l1245: i32 = 0i32;
    let mut l1246: i32 = 0i32;
    let mut l1247: i32 = 0i32;
    let mut l1248: i32 = 0i32;
    let mut l1249: i32 = 0i32;
    let mut l1250: i64 = 0i64;
    let mut l1251: i64 = 0i64;
    let mut l1252: i32 = 0i32;
    let mut l1253: i32 = 0i32;
    let mut l1254: i32 = 0i32;
    let mut l1255: i32 = 0i32;
    let mut l1256: i32 = 0i32;
    let mut l1257: i32 = 0i32;
    let mut l1258: i32 = 0i32;
    let mut l1259: i32 = 0i32;
    let mut l1260: i32 = 0i32;
    let mut l1261: i32 = 0i32;
    let mut l1262: i32 = 0i32;
    let mut l1263: i32 = 0i32;
    let mut l1264: i32 = 0i32;
    let mut l1265: i32 = 0i32;
    let mut l1266: i32 = 0i32;
    let mut l1267: i32 = 0i32;
    let mut l1268: i32 = 0i32;
    let mut l1269: i32 = 0i32;
    let mut l1270: i32 = 0i32;
    let mut l1271: i32 = 0i32;
    let mut l1272: i32 = 0i32;
    let mut l1273: i32 = 0i32;
    let mut l1274: i32 = 0i32;
    let mut l1275: i32 = 0i32;
    let mut l1276: i32 = 0i32;
    let mut l1277: i32 = 0i32;
    let mut l1278: i32 = 0i32;
    let mut l1279: i32 = 0i32;
    let mut l1280: i32 = 0i32;
    let mut l1281: i32 = 0i32;
    let mut l1282: i64 = 0i64;
    let mut l1283: i64 = 0i64;
    let mut l1284: i32 = 0i32;
    let mut l1285: i32 = 0i32;
    let mut l1286: i32 = 0i32;
    let mut l1287: i32 = 0i32;
    let mut l1288: i32 = 0i32;
    let mut l1289: i32 = 0i32;
    let mut l1290: i32 = 0i32;
    let mut l1291: i32 = 0i32;
    let mut l1292: i32 = 0i32;
    let mut l1293: i32 = 0i32;
    let mut l1294: i64 = 0i64;
    let mut l1295: i32 = 0i32;
    let mut l1296: i32 = 0i32;
    let mut l1297: i32 = 0i32;
    let mut l1298: i32 = 0i32;
    let mut l1299: i32 = 0i32;
    let mut l1300: i32 = 0i32;
    let mut l1301: i32 = 0i32;
    let mut l1302: i32 = 0i32;
    let mut l1303: i32 = 0i32;
    let mut l1304: i32 = 0i32;
    let mut l1305: i64 = 0i64;
    let mut l1306: i64 = 0i64;
    let mut l1307: i32 = 0i32;
    let mut l1308: i32 = 0i32;
    let mut l1309: i32 = 0i32;
    let mut l1310: i32 = 0i32;
    let mut l1311: i32 = 0i32;
    let mut l1312: i32 = 0i32;
    let mut l1313: i32 = 0i32;
    let mut l1314: i32 = 0i32;
    let mut l1315: i32 = 0i32;
    let mut l1316: i32 = 0i32;
    let mut l1317: i32 = 0i32;
    let mut l1318: i32 = 0i32;
    let mut l1319: i32 = 0i32;
    let mut l1320: i32 = 0i32;
    let mut l1321: i32 = 0i32;
    let mut l1322: i32 = 0i32;
    let mut l1323: i32 = 0i32;
    let mut l1324: i32 = 0i32;
    let mut l1325: i32 = 0i32;
    let mut l1326: i32 = 0i32;
    let mut l1327: i32 = 0i32;
    let mut l1328: i32 = 0i32;
    let mut l1329: i32 = 0i32;
    let mut l1330: i32 = 0i32;
    let mut l1331: i64 = 0i64;
    let mut l1332: i64 = 0i64;
    let mut l1333: i32 = 0i32;
    let mut l1334: i32 = 0i32;
    let mut l1335: i32 = 0i32;
    let mut l1336: i32 = 0i32;
    let mut l1337: i32 = 0i32;
    let mut l1338: i32 = 0i32;
    let mut l1339: i32 = 0i32;
    let mut l1340: i32 = 0i32;
    let mut l1341: i32 = 0i32;
    let mut l1342: i64 = 0i64;
    let mut l1343: i32 = 0i32;
    let mut l1344: i32 = 0i32;
    let mut l1345: i32 = 0i32;
    let mut l1346: i32 = 0i32;
    let mut l1347: i32 = 0i32;
    let mut l1348: i32 = 0i32;
    let mut l1349: i32 = 0i32;
    let mut l1350: i32 = 0i32;
    let mut l1351: i32 = 0i32;
    let mut l1352: i32 = 0i32;
    let mut l1353: i64 = 0i64;
    let mut l1354: i32 = 0i32;
    let mut l1355: i32 = 0i32;
    let mut l1356: i32 = 0i32;
    let mut l1357: i32 = 0i32;
    let mut l1358: i32 = 0i32;
    let mut l1359: i32 = 0i32;
    let mut l1360: i32 = 0i32;
    let mut l1361: i32 = 0i32;
    let mut l1362: i32 = 0i32;
    let mut l1363: i32 = 0i32;
    let mut l1364: i64 = 0i64;
    let mut l1365: i64 = 0i64;
    let mut l1366: i32 = 0i32;
    let mut l1367: i32 = 0i32;
    let mut l1368: i32 = 0i32;
    let mut l1369: i32 = 0i32;
    let mut l1370: i32 = 0i32;
    let mut l1371: i32 = 0i32;
    let mut l1372: i32 = 0i32;
    let mut l1373: i32 = 0i32;
    let mut l1374: i32 = 0i32;
    let mut l1375: i32 = 0i32;
    let mut l1376: i32 = 0i32;
    let mut l1377: i32 = 0i32;
    let mut l1378: i32 = 0i32;
    let mut l1379: i32 = 0i32;
    let mut l1380: i32 = 0i32;
    let mut l1381: i32 = 0i32;
    let mut l1382: i32 = 0i32;
    let mut l1383: i32 = 0i32;
    let mut l1384: i32 = 0i32;
    let mut l1385: i32 = 0i32;
    let mut l1386: i32 = 0i32;
    let mut l1387: i32 = 0i32;
    let mut l1388: i32 = 0i32;
    let mut l1389: i32 = 0i32;
    let mut l1390: i32 = 0i32;
    let mut l1391: i32 = 0i32;
    let mut l1392: i32 = 0i32;
    let mut l1393: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l0;
            l5 = 1i32;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l4)?;
            ops::i32_store8(vm, 0, l7, 4u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l9 = s_i32_0;
    l10 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    l12 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    l14 = l15;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l20 = s_i32_0;
    l21 = l9;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l25, 28u32)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                l27 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                l28 = s_i32_0;
                l29 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l29, l28) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
                        l30 = s_i32_0;
                        'blk_7: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l30, host)?;
                            l19 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, l30, host)?;
                            l20 = s_i32_0;
                        }
                        l29 = ops::i32_add(l29, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l25, 20u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                l33 = s_i32_0;
                l34 = 0i32;
                'blk_8: {
                    'blk_9: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l34, l33) != 0 {
                            break 'blk_8;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
                        l35 = s_i32_0;
                        'blk_10: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l35, host)?;
                            'blk_11: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l14, l35, host)?;
                                    l14 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l16, l35, host)?;
                                } else {
                                }
                            }
                        }
                        l34 = ops::i32_add(l34, 1i32);
                        continue 'blk_9;
                        break 'blk_9;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l25, 32u32)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                l38 = s_i32_0;
                l39 = 0i32;
                'blk_12: {
                    'blk_13: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l39, l38) != 0 {
                            break 'blk_12;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l37, ops::i32_mul(l39, 4i32)), 0u32)?;
                        l40 = s_i32_0;
                        'blk_14: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l18, l40, host)?;
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, l40, host)?;
                                    l18 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l17, l40, host)?;
                                } else {
                                }
                            }
                        }
                        l39 = ops::i32_add(l39, 1i32);
                        continue 'blk_13;
                        break 'blk_13;
                    }
                }
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l41 = 0i64;
    l42 = 0i64;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
            'blk_18: {
                if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                    s_i32_0 = ops::i64_lt_u(l42, ops::i64_extend_i32_u(s_i32_1));
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_16;
            }
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_19;
                    }
                    l43 = l41;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                    'blk_21: {
                        if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l44 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l16, l43, host)?;
                            l45 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store8(vm, 0, l46, 0u32, l44)?;
                            ops::i32_store(vm, 0, l46, 4u32, l45)?;
                            s_i32_0 = l46;
                        } else {
                            l47 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            l49 = l48;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store8(vm, 0, l50, 0u32, l47)?;
                            ops::i32_store(vm, 0, l50, 4u32, l49)?;
                            s_i32_0 = l50;
                        }
                    }
                    l51 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                            l52 = s_i32_0;
                            s_i32_0 = l52;
                        } else {
                            break 'blk_19;
                        }
                    }
                    l53 = s_i32_0;
                    l41 = ops::i64_add(l41, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, l53, host)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            continue 'blk_20;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l53, host)?;
                    l12 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l53, host)?;
                    l54 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l10, l54, l2, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
                    'blk_24: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l56 = l10;
                            l57 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l55, 12u32)?;
                            l58 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, l56)?;
                            ops::i32_store8(vm, 0, l59, 4u32, l57)?;
                            ops::i32_store(vm, 0, l59, 8u32, l58)?;
                            l60 = l59;
                            return Ok(l60);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                    l61 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
                    l62 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                    l63 = s_i32_0;
                    l64 = 0i32;
                    'blk_25: {
                        'blk_26: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l64, l63) != 0 {
                                break 'blk_25;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l62, ops::i32_mul(l64, 4i32)), 0u32)?;
                            l65 = s_i32_0;
                            'blk_27: {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l11, l65, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l65, 28u32)?;
                                l66 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l66, 0u32)?;
                                l67 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
                                l68 = s_i32_0;
                                l69 = 0i32;
                                'blk_28: {
                                    'blk_29: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l69, l68) != 0 {
                                            break 'blk_28;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l67, ops::i32_mul(l69, 4i32)), 0u32)?;
                                        l70 = s_i32_0;
                                        'blk_30: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l70, host)?;
                                            l19 = s_i32_0;
                                        }
                                        l69 = ops::i32_add(l69, 1i32);
                                        continue 'blk_29;
                                        break 'blk_29;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l65, 20u32)?;
                                l71 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l71, 0u32)?;
                                l72 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
                                l73 = s_i32_0;
                                l74 = 0i32;
                                'blk_31: {
                                    'blk_32: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l74, l73) != 0 {
                                            break 'blk_31;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l72, ops::i32_mul(l74, 4i32)), 0u32)?;
                                        l75 = s_i32_0;
                                        'blk_33: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l75, host)?;
                                            'blk_34: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l14, l75, host)?;
                                                    l14 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l16, l75, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l74 = ops::i32_add(l74, 1i32);
                                        continue 'blk_32;
                                        break 'blk_32;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l65, 32u32)?;
                                l76 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l76, 0u32)?;
                                l77 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
                                l78 = s_i32_0;
                                l79 = 0i32;
                                'blk_35: {
                                    'blk_36: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l79, l78) != 0 {
                                            break 'blk_35;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l77, ops::i32_mul(l79, 4i32)), 0u32)?;
                                        l80 = s_i32_0;
                                        'blk_37: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l18, l80, host)?;
                                            'blk_38: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, l80, host)?;
                                                    l18 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l17, l80, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l79 = ops::i32_add(l79, 1i32);
                                        continue 'blk_36;
                                        break 'blk_36;
                                    }
                                }
                            }
                            l64 = ops::i32_add(l64, 1i32);
                            continue 'blk_26;
                            break 'blk_26;
                        }
                    }
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
            'blk_39: {
                if ops::i64_lt_u(l42, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l81 = l42;
                    s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                    'blk_40: {
                        if ops::i64_lt_u(l81, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l82 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l17, l81, host)?;
                            l83 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l84 = s_i32_0;
                            ops::i32_store8(vm, 0, l84, 0u32, l82)?;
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
                    'blk_41: {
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
                    l42 = ops::i64_add(l42, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l19, l96, host)?;
                    'blk_42: {
                        if s_i32_0 != 0 {
                            continue 'blk_17;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l96, host)?;
                    l97 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l10, l97, host)?;
                    l98 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l98, 4u32)?;
                    'blk_43: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l99 = l10;
                            l100 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l98, 12u32)?;
                            l101 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l102 = s_i32_0;
                            ops::i32_store(vm, 0, l102, 0u32, l99)?;
                            ops::i32_store8(vm, 0, l102, 4u32, l100)?;
                            ops::i32_store(vm, 0, l102, 8u32, l101)?;
                            l103 = l102;
                            return Ok(l103);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l98, 5u32)?;
                    'blk_44: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l98, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                            l104 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l104, host)?;
                            'blk_45: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l14, l104, host)?;
                                    l14 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l16, l104, host)?;
                                } else {
                                }
                            }
                            continue 'blk_17;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l10, l97, l2, host)?;
                    l105 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l105, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, 2i32, host)?;
                    'blk_46: {
                        if s_i32_0 != 0 {
                            l106 = l10;
                            l107 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l105, 8u32)?;
                            l108 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l109 = s_i32_0;
                            ops::i32_store(vm, 0, l109, 0u32, l106)?;
                            ops::i32_store8(vm, 0, l109, 4u32, l107)?;
                            ops::i32_store(vm, 0, l109, 8u32, l108)?;
                            l110 = l109;
                            return Ok(l110);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l105, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, 1i32, host)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            continue 'blk_17;
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l105, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l97, l96, s_i32_2, l2, 0i32, host)?;
                    l111 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
                    'blk_48: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            continue 'blk_17;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                    l112 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l112, 0u32)?;
                    l113 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l112, 4u32)?;
                    l114 = s_i32_0;
                    l115 = 0i32;
                    'blk_49: {
                        'blk_50: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l115, l114) != 0 {
                                break 'blk_49;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l113, ops::i32_mul(l115, 4i32)), 0u32)?;
                            l116 = s_i32_0;
                            'blk_51: {
                                'blk_52: {
                                    if ops::i32_eqz(l2) != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l116, 8u32)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_53: {
                                    if s_i32_0 != 0 {
                                        break 'blk_51;
                                    } else {
                                    }
                                }
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 20usize, 24i64, host)?;
                                l117 = s_i32_0;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                                l118 = s_i32_1;
                                ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                                ops::i32_store(vm, 0, l118, 4u32, 10i32)?;
                                ops::i32_store(vm, 0, l118, 8u32, 10i32)?;
                                ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l118, 16u32, 7232614358460819236i64)?;
                                ops::i32_store8(vm, 0, l118, 24u32, 99i32)?;
                                ops::i32_store8(vm, 0, l118, 25u32, 95i32)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l117, l118, host)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l97, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l117, s_i32_1, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l117, host)?;
                                l119 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l116, 8u32)?;
                                l120 = s_i32_0;
                                l121 = 0i32;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l116, 9u32)?;
                                l122 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l116, 10u32)?;
                                l123 = s_i32_0;
                                l124 = 0i32;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l116, 9u32)?;
                                l125 = s_i32_0;
                                l126 = l96;
                                l127 = l119;
                                l128 = l119;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                l129 = s_i32_0;
                                ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                                ops::i32_store(vm, 0, l129, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l129, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l129, 16u32, l128)?;
                                l130 = l129;
                                s_i32_0 = ops::i32_load(vm, 0, l116, 12u32)?;
                                l131 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l116, 16u32)?;
                                l132 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l116, 20u32)?;
                                l133 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l116, 24u32)?;
                                l134 = s_i32_0;
                                l135 = l116;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                l136 = s_i32_0;
                                ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                                ops::i32_store(vm, 0, l136, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l136, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l136, 16u32, l135)?;
                                l137 = l136;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l138 = s_i32_0;
                                ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                                ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                                l139 = l138;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                l140 = s_i32_0;
                                ops::i32_store8(vm, 0, l140, 0u32, l120)?;
                                ops::i32_store8(vm, 0, l140, 1u32, l121)?;
                                ops::i32_store8(vm, 0, l140, 2u32, l122)?;
                                ops::i32_store8(vm, 0, l140, 3u32, l123)?;
                                ops::i32_store8(vm, 0, l140, 4u32, l124)?;
                                ops::i32_store8(vm, 0, l140, 5u32, l125)?;
                                ops::i32_store(vm, 0, l140, 8u32, l126)?;
                                ops::i32_store(vm, 0, l140, 12u32, l127)?;
                                ops::i32_store(vm, 0, l140, 16u32, l130)?;
                                ops::i32_store(vm, 0, l140, 20u32, l131)?;
                                ops::i32_store(vm, 0, l140, 24u32, l132)?;
                                ops::i32_store(vm, 0, l140, 28u32, l133)?;
                                ops::i32_store(vm, 0, l140, 32u32, l134)?;
                                ops::i32_store(vm, 0, l140, 36u32, l137)?;
                                ops::i32_store(vm, 0, l140, 40u32, l139)?;
                                l141 = l140;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l11, l141, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l116, 20u32)?;
                                l142 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l142, 0u32)?;
                                l143 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l142, 4u32)?;
                                l144 = s_i32_0;
                                l145 = 0i32;
                                'blk_54: {
                                    'blk_55: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l145, l144) != 0 {
                                            break 'blk_54;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l143, ops::i32_mul(l145, 4i32)), 0u32)?;
                                        l146 = s_i32_0;
                                        'blk_56: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l146, host)?;
                                            l19 = s_i32_0;
                                        }
                                        l145 = ops::i32_add(l145, 1i32);
                                        continue 'blk_55;
                                        break 'blk_55;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l116, 12u32)?;
                                l147 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l147, 0u32)?;
                                l148 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l147, 4u32)?;
                                l149 = s_i32_0;
                                l150 = 0i32;
                                'blk_57: {
                                    'blk_58: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l150, l149) != 0 {
                                            break 'blk_57;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l148, ops::i32_mul(l150, 4i32)), 0u32)?;
                                        l151 = s_i32_0;
                                        'blk_59: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l151, host)?;
                                            'blk_60: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l14, l151, host)?;
                                                    l14 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l16, l151, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l150 = ops::i32_add(l150, 1i32);
                                        continue 'blk_58;
                                        break 'blk_58;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l116, 24u32)?;
                                l152 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l152, 0u32)?;
                                l153 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l152, 4u32)?;
                                l154 = s_i32_0;
                                l155 = 0i32;
                                'blk_61: {
                                    'blk_62: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l155, l154) != 0 {
                                            break 'blk_61;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l153, ops::i32_mul(l155, 4i32)), 0u32)?;
                                        l156 = s_i32_0;
                                        'blk_63: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l18, l156, host)?;
                                            'blk_64: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, l156, host)?;
                                                    l18 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l17, l156, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l155 = ops::i32_add(l155, 1i32);
                                        continue 'blk_62;
                                        break 'blk_62;
                                    }
                                }
                            }
                            l115 = ops::i32_add(l115, 1i32);
                            continue 'blk_50;
                            break 'blk_50;
                        }
                    }
                } else {
                }
            }
            continue 'blk_17;
            break 'blk_17;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l11, host)?;
    l157 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l157, 4u32)?;
    l158 = ops::i64_extend_i32_u(s_i32_0);
    'blk_65: {
        if ops::i64_eq(l158, 0i64) != 0 {
            l159 = l10;
            l160 = 1i32;
            l161 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l162 = s_i32_0;
            ops::i32_store(vm, 0, l162, 0u32, l159)?;
            ops::i32_store8(vm, 0, l162, 4u32, l160)?;
            ops::i32_store(vm, 0, l162, 8u32, l161)?;
            l163 = l162;
            return Ok(l163);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l157, host)?;
    l164 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, 0i32, l158, host)?;
    l165 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 26usize, l158, host)?;
    l166 = s_i32_0;
    l167 = l9;
    s_i32_0 = ops::i32_load(vm, 0, l167, 0u32)?;
    l168 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l167, 4u32)?;
    l169 = s_i32_0;
    l170 = 0i32;
    'blk_66: {
        'blk_67: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l170, l169) != 0 {
                break 'blk_66;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l168, ops::i32_mul(l170, 4i32)), 0u32)?;
            l171 = s_i32_0;
            'blk_68: {
                s_i32_0 = ops::i32_load(vm, 0, l171, 32u32)?;
                l172 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l172, 0u32)?;
                l173 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l172, 4u32)?;
                l174 = s_i32_0;
                l175 = 0i32;
                'blk_69: {
                    'blk_70: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l175, l174) != 0 {
                            break 'blk_69;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l173, ops::i32_mul(l175, 4i32)), 0u32)?;
                        l176 = s_i32_0;
                        'blk_71: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l20, l176, host)?;
                            'blk_72: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l177 = 0i64;
                                    'blk_73: {
                                        'blk_74: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l177, l158)) != 0 {
                                                break 'blk_73;
                                            }
                                            l178 = l157;
                                            l179 = l177;
                                            s_i32_1 = ops::i32_load(vm, 0, l178, 4u32)?;
                                            'blk_75: {
                                                if ops::i64_lt_u(l179, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l180 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l178, l179, host)?;
                                                    l181 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l182 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l182, 0u32, l180)?;
                                                    ops::i32_store(vm, 0, l182, 4u32, l181)?;
                                                    s_i32_0 = l182;
                                                } else {
                                                    l183 = 0i32;
                                                    l184 = 0i32;
                                                    l185 = 0i32;
                                                    l186 = 0i32;
                                                    l187 = 0i32;
                                                    l188 = 0i32;
                                                    l189 = 0i32;
                                                    l190 = 0i64;
                                                    l191 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l192 = s_i32_0;
                                                    ops::i64_store(vm, 0, l192, 0u32, l190)?;
                                                    ops::i64_store(vm, 0, l192, 8u32, l191)?;
                                                    l193 = l192;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l194 = s_i32_0;
                                                    ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
                                                    ops::i32_store(vm, 0, l194, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l194, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
                                                    l195 = l194;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l196 = s_i32_0;
                                                    ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
                                                    ops::i32_store(vm, 0, l196, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l196, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
                                                    l197 = l196;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l198 = s_i32_0;
                                                    ops::i32_store(vm, 0, l198, 0u32, ops::i32_add(l198, 16i32))?;
                                                    ops::i32_store(vm, 0, l198, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l198, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l198, 12u32, 1i32)?;
                                                    l199 = l198;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l200 = s_i32_0;
                                                    ops::i32_store(vm, 0, l200, 0u32, ops::i32_add(l200, 16i32))?;
                                                    ops::i32_store(vm, 0, l200, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l200, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l200, 12u32, 1i32)?;
                                                    l201 = l200;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l202 = s_i32_0;
                                                    ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
                                                    ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
                                                    l203 = l202;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l204 = s_i32_0;
                                                    ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
                                                    ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
                                                    l205 = l204;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l206 = s_i32_0;
                                                    ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
                                                    ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
                                                    l207 = l206;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l208 = s_i32_0;
                                                    ops::i32_store(vm, 0, l208, 0u32, ops::i32_add(l208, 16i32))?;
                                                    ops::i32_store(vm, 0, l208, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l208, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l208, 12u32, 1i32)?;
                                                    l209 = l208;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                    l210 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l210, 0u32, l184)?;
                                                    ops::i32_store8(vm, 0, l210, 1u32, l185)?;
                                                    ops::i32_store8(vm, 0, l210, 2u32, l186)?;
                                                    ops::i32_store8(vm, 0, l210, 3u32, l187)?;
                                                    ops::i32_store8(vm, 0, l210, 4u32, l188)?;
                                                    ops::i32_store8(vm, 0, l210, 5u32, l189)?;
                                                    ops::i32_store(vm, 0, l210, 8u32, l193)?;
                                                    ops::i32_store(vm, 0, l210, 12u32, l195)?;
                                                    ops::i32_store(vm, 0, l210, 16u32, l197)?;
                                                    ops::i32_store(vm, 0, l210, 20u32, l199)?;
                                                    ops::i32_store(vm, 0, l210, 24u32, l201)?;
                                                    ops::i32_store(vm, 0, l210, 28u32, l203)?;
                                                    ops::i32_store(vm, 0, l210, 32u32, l205)?;
                                                    ops::i32_store(vm, 0, l210, 36u32, l207)?;
                                                    ops::i32_store(vm, 0, l210, 40u32, l209)?;
                                                    l211 = l210;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l212 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l212, 0u32, l183)?;
                                                    ops::i32_store(vm, 0, l212, 4u32, l211)?;
                                                    s_i32_0 = l212;
                                                }
                                            }
                                            vm.deduct_1(host)?;
                                            l213 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l213, 0u32)?;
                                            'blk_76: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l213, 4u32)?;
                                                    l214 = s_i32_0;
                                                    s_i32_0 = l214;
                                                } else {
                                                    break 'blk_73;
                                                }
                                            }
                                            l215 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l215, 5u32)?;
                                            'blk_77: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l215, l176, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_78: {
                                                if s_i32_0 != 0 {
                                                    l216 = l177;
                                                    s_i32_1 = ops::i32_load(vm, 0, l165, 4u32)?;
                                                    'blk_79: {
                                                        if ops::i64_lt_u(l216, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l217 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l165, l216, host)?;
                                                            l218 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l219 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l219, 0u32, l217)?;
                                                            ops::i32_store8(vm, 0, l219, 1u32, l218)?;
                                                            s_i32_0 = l219;
                                                        } else {
                                                            l220 = 0i32;
                                                            l221 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l222 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l222, 0u32, l220)?;
                                                            ops::i32_store8(vm, 0, l222, 1u32, l221)?;
                                                            s_i32_0 = l222;
                                                        }
                                                    }
                                                    l223 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l223, 0u32)?;
                                                    'blk_80: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l223, 1u32)?;
                                                            l224 = s_i32_0;
                                                            s_i32_0 = l224;
                                                        } else {
                                                            s_i32_0 = 1i32;
                                                        }
                                                    }
                                                    l225 = s_i32_0;
                                                    'blk_81: {
                                                        if ops::i32_eqz(l225) != 0 {
                                                            l226 = l177;
                                                            l227 = 1i32;
                                                            s_i32_1 = ops::i32_load(vm, 0, l165, 4u32)?;
                                                            'blk_82: {
                                                                if ops::i64_lt_u(l226, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 30usize, l165, l226, l227, host)?;
                                                                    l228 = 1i32;
                                                                    l229 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                    l230 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l230, 0u32, l228)?;
                                                                    ops::i32_store8(vm, 0, l230, 1u32, l229)?;
                                                                    s_i32_0 = l230;
                                                                } else {
                                                                    l231 = 0i32;
                                                                    l232 = 2i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                    l233 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l233, 0u32, l231)?;
                                                                    ops::i32_store8(vm, 0, l233, 1u32, l232)?;
                                                                    s_i32_0 = l233;
                                                                }
                                                            }
                                                            l234 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l234, 0u32)?;
                                                            'blk_83: {
                                                                if s_i32_0 != 0 {
                                                                } else {
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l234, 1u32)?;
                                                                    l235 = s_i32_0;
                                                                }
                                                            }
                                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 31usize, l166, l177, host)?;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                            l177 = ops::i64_add(l177, 1i64);
                                            continue 'blk_74;
                                            break 'blk_74;
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l175 = ops::i32_add(l175, 1i32);
                        continue 'blk_70;
                        break 'blk_70;
                    }
                }
            }
            l170 = ops::i32_add(l170, 1i32);
            continue 'blk_67;
            break 'blk_67;
        }
    }
    l236 = 0i64;
    'blk_84: {
        'blk_85: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l166, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l236, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_84;
            }
            l237 = l236;
            s_i32_1 = ops::i32_load(vm, 0, l166, 4u32)?;
            'blk_86: {
                if ops::i64_lt_u(l237, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l238 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 32usize, l166, l237, host)?;
                    l239 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l240 = s_i32_0;
                    ops::i32_store8(vm, 0, l240, 0u32, l238)?;
                    ops::i64_store(vm, 0, l240, 8u32, l239)?;
                    s_i32_0 = l240;
                } else {
                    l241 = 0i32;
                    l242 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l243 = s_i32_0;
                    ops::i32_store8(vm, 0, l243, 0u32, l241)?;
                    ops::i64_store(vm, 0, l243, 8u32, l242)?;
                    s_i32_0 = l243;
                }
            }
            l244 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l244, 0u32)?;
            'blk_87: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l244, 8u32)?;
                    l245 = s_i64_0;
                    s_i64_0 = l245;
                } else {
                    break 'blk_84;
                }
            }
            l246 = s_i64_0;
            l236 = ops::i64_add(l236, 1i64);
            l247 = l164;
            l248 = l246;
            s_i32_1 = ops::i32_load(vm, 0, l247, 4u32)?;
            'blk_88: {
                if ops::i64_lt_u(l248, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l249 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l247, l248, host)?;
                    l250 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l251 = s_i32_0;
                    ops::i32_store8(vm, 0, l251, 0u32, l249)?;
                    ops::i32_store(vm, 0, l251, 4u32, l250)?;
                    s_i32_0 = l251;
                } else {
                    l252 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l253 = s_i32_0;
                    ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                    ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                    l254 = l253;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l255 = s_i32_0;
                    ops::i32_store8(vm, 0, l255, 0u32, l252)?;
                    ops::i32_store(vm, 0, l255, 4u32, l254)?;
                    s_i32_0 = l255;
                }
            }
            l256 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l256, 0u32)?;
            'blk_89: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l256, 4u32)?;
                    l257 = s_i32_0;
                    l258 = l257;
                    s_i32_0 = ops::i32_load(vm, 0, l258, 0u32)?;
                    l259 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l258, 4u32)?;
                    l260 = s_i32_0;
                    l261 = 0i32;
                    'blk_90: {
                        'blk_91: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l261, l260) != 0 {
                                break 'blk_90;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l259, ops::i32_mul(l261, 8i32)), 0u32)?;
                            l262 = s_i64_0;
                            'blk_92: {
                                l263 = l157;
                                l264 = l262;
                                s_i32_1 = ops::i32_load(vm, 0, l263, 4u32)?;
                                'blk_93: {
                                    if ops::i64_lt_u(l264, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l265 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l263, l264, host)?;
                                        l266 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l267 = s_i32_0;
                                        ops::i32_store8(vm, 0, l267, 0u32, l265)?;
                                        ops::i32_store(vm, 0, l267, 4u32, l266)?;
                                        s_i32_0 = l267;
                                    } else {
                                        l268 = 0i32;
                                        l269 = 0i32;
                                        l270 = 0i32;
                                        l271 = 0i32;
                                        l272 = 0i32;
                                        l273 = 0i32;
                                        l274 = 0i32;
                                        l275 = 0i64;
                                        l276 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l277 = s_i32_0;
                                        ops::i64_store(vm, 0, l277, 0u32, l275)?;
                                        ops::i64_store(vm, 0, l277, 8u32, l276)?;
                                        l278 = l277;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l279 = s_i32_0;
                                        ops::i32_store(vm, 0, l279, 0u32, ops::i32_add(l279, 16i32))?;
                                        ops::i32_store(vm, 0, l279, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l279, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l279, 12u32, 1i32)?;
                                        l280 = l279;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l281 = s_i32_0;
                                        ops::i32_store(vm, 0, l281, 0u32, ops::i32_add(l281, 16i32))?;
                                        ops::i32_store(vm, 0, l281, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l281, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l281, 12u32, 1i32)?;
                                        l282 = l281;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l283 = s_i32_0;
                                        ops::i32_store(vm, 0, l283, 0u32, ops::i32_add(l283, 16i32))?;
                                        ops::i32_store(vm, 0, l283, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l283, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l283, 12u32, 1i32)?;
                                        l284 = l283;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l285 = s_i32_0;
                                        ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
                                        ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
                                        l286 = l285;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l287 = s_i32_0;
                                        ops::i32_store(vm, 0, l287, 0u32, ops::i32_add(l287, 16i32))?;
                                        ops::i32_store(vm, 0, l287, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l287, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l287, 12u32, 1i32)?;
                                        l288 = l287;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l289 = s_i32_0;
                                        ops::i32_store(vm, 0, l289, 0u32, ops::i32_add(l289, 16i32))?;
                                        ops::i32_store(vm, 0, l289, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l289, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l289, 12u32, 1i32)?;
                                        l290 = l289;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l291 = s_i32_0;
                                        ops::i32_store(vm, 0, l291, 0u32, ops::i32_add(l291, 16i32))?;
                                        ops::i32_store(vm, 0, l291, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l291, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l291, 12u32, 1i32)?;
                                        l292 = l291;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l293 = s_i32_0;
                                        ops::i32_store(vm, 0, l293, 0u32, ops::i32_add(l293, 16i32))?;
                                        ops::i32_store(vm, 0, l293, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l293, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l293, 12u32, 1i32)?;
                                        l294 = l293;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                        l295 = s_i32_0;
                                        ops::i32_store8(vm, 0, l295, 0u32, l269)?;
                                        ops::i32_store8(vm, 0, l295, 1u32, l270)?;
                                        ops::i32_store8(vm, 0, l295, 2u32, l271)?;
                                        ops::i32_store8(vm, 0, l295, 3u32, l272)?;
                                        ops::i32_store8(vm, 0, l295, 4u32, l273)?;
                                        ops::i32_store8(vm, 0, l295, 5u32, l274)?;
                                        ops::i32_store(vm, 0, l295, 8u32, l278)?;
                                        ops::i32_store(vm, 0, l295, 12u32, l280)?;
                                        ops::i32_store(vm, 0, l295, 16u32, l282)?;
                                        ops::i32_store(vm, 0, l295, 20u32, l284)?;
                                        ops::i32_store(vm, 0, l295, 24u32, l286)?;
                                        ops::i32_store(vm, 0, l295, 28u32, l288)?;
                                        ops::i32_store(vm, 0, l295, 32u32, l290)?;
                                        ops::i32_store(vm, 0, l295, 36u32, l292)?;
                                        ops::i32_store(vm, 0, l295, 40u32, l294)?;
                                        l296 = l295;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l297 = s_i32_0;
                                        vm.deduct_1(host)?;
                                        ops::i32_store8(vm, 0, l297, 0u32, l268)?;
                                        ops::i32_store(vm, 0, l297, 4u32, l296)?;
                                        s_i32_0 = l297;
                                    }
                                }
                                l298 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l298, 0u32)?;
                                'blk_94: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l298, 4u32)?;
                                        l299 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l299, 5u32)?;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l300 = s_i32_0;
                                l301 = l262;
                                s_i32_1 = ops::i32_load(vm, 0, l165, 4u32)?;
                                'blk_95: {
                                    if ops::i64_lt_u(l301, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l302 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l165, l301, host)?;
                                        l303 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l304 = s_i32_0;
                                        ops::i32_store8(vm, 0, l304, 0u32, l302)?;
                                        ops::i32_store8(vm, 0, l304, 1u32, l303)?;
                                        s_i32_0 = l304;
                                    } else {
                                        l305 = 0i32;
                                        l306 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l307 = s_i32_0;
                                        ops::i32_store8(vm, 0, l307, 0u32, l305)?;
                                        ops::i32_store8(vm, 0, l307, 1u32, l306)?;
                                        s_i32_0 = l307;
                                    }
                                }
                                l308 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l308, 0u32)?;
                                'blk_96: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l308, 1u32)?;
                                        l309 = s_i32_0;
                                        s_i32_0 = l309;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l310 = s_i32_0;
                                'blk_97: {
                                    if ops::i32_eqz(l300) != 0 {
                                        s_i32_0 = ops::i32_eqz(l310);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_98: {
                                    if s_i32_0 != 0 {
                                        l311 = l262;
                                        l312 = 1i32;
                                        s_i32_1 = ops::i32_load(vm, 0, l165, 4u32)?;
                                        'blk_99: {
                                            if ops::i64_lt_u(l311, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 30usize, l165, l311, l312, host)?;
                                                l313 = 1i32;
                                                l314 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l315 = s_i32_0;
                                                ops::i32_store8(vm, 0, l315, 0u32, l313)?;
                                                ops::i32_store8(vm, 0, l315, 1u32, l314)?;
                                                s_i32_0 = l315;
                                            } else {
                                                l316 = 0i32;
                                                l317 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l318 = s_i32_0;
                                                ops::i32_store8(vm, 0, l318, 0u32, l316)?;
                                                ops::i32_store8(vm, 0, l318, 1u32, l317)?;
                                                s_i32_0 = l318;
                                            }
                                        }
                                        l319 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l319, 0u32)?;
                                        'blk_100: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l319, 1u32)?;
                                                l320 = s_i32_0;
                                            }
                                        }
                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 31usize, l166, l262, host)?;
                                    } else {
                                    }
                                }
                            }
                            l261 = ops::i32_add(l261, 1i32);
                            continue 'blk_91;
                            break 'blk_91;
                        }
                    }
                } else {
                }
            }
            continue 'blk_85;
            break 'blk_85;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 33usize, 0i64, l158, host)?;
    l321 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 33usize, -1i64, l158, host)?;
    l322 = s_i32_0;
    l323 = 0i64;
    'blk_101: {
        'blk_102: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l323, l158)) != 0 {
                break 'blk_101;
            }
            l324 = l157;
            l325 = l323;
            s_i32_1 = ops::i32_load(vm, 0, l324, 4u32)?;
            'blk_103: {
                if ops::i64_lt_u(l325, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l326 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l324, l325, host)?;
                    l327 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l328 = s_i32_0;
                    ops::i32_store8(vm, 0, l328, 0u32, l326)?;
                    ops::i32_store(vm, 0, l328, 4u32, l327)?;
                    s_i32_0 = l328;
                } else {
                    l329 = 0i32;
                    l330 = 0i32;
                    l331 = 0i32;
                    l332 = 0i32;
                    l333 = 0i32;
                    l334 = 0i32;
                    l335 = 0i32;
                    l336 = 0i64;
                    l337 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l338 = s_i32_0;
                    ops::i64_store(vm, 0, l338, 0u32, l336)?;
                    ops::i64_store(vm, 0, l338, 8u32, l337)?;
                    l339 = l338;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l340 = s_i32_0;
                    ops::i32_store(vm, 0, l340, 0u32, ops::i32_add(l340, 16i32))?;
                    ops::i32_store(vm, 0, l340, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l340, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l340, 12u32, 1i32)?;
                    l341 = l340;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l342 = s_i32_0;
                    ops::i32_store(vm, 0, l342, 0u32, ops::i32_add(l342, 16i32))?;
                    ops::i32_store(vm, 0, l342, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l342, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l342, 12u32, 1i32)?;
                    l343 = l342;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l344 = s_i32_0;
                    ops::i32_store(vm, 0, l344, 0u32, ops::i32_add(l344, 16i32))?;
                    ops::i32_store(vm, 0, l344, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l344, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l344, 12u32, 1i32)?;
                    l345 = l344;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l346 = s_i32_0;
                    ops::i32_store(vm, 0, l346, 0u32, ops::i32_add(l346, 16i32))?;
                    ops::i32_store(vm, 0, l346, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l346, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l346, 12u32, 1i32)?;
                    l347 = l346;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l348 = s_i32_0;
                    ops::i32_store(vm, 0, l348, 0u32, ops::i32_add(l348, 16i32))?;
                    ops::i32_store(vm, 0, l348, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l348, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l348, 12u32, 1i32)?;
                    l349 = l348;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l350 = s_i32_0;
                    ops::i32_store(vm, 0, l350, 0u32, ops::i32_add(l350, 16i32))?;
                    ops::i32_store(vm, 0, l350, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l350, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l350, 12u32, 1i32)?;
                    l351 = l350;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l352 = s_i32_0;
                    ops::i32_store(vm, 0, l352, 0u32, ops::i32_add(l352, 16i32))?;
                    ops::i32_store(vm, 0, l352, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l352, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l352, 12u32, 1i32)?;
                    l353 = l352;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l354 = s_i32_0;
                    ops::i32_store(vm, 0, l354, 0u32, ops::i32_add(l354, 16i32))?;
                    ops::i32_store(vm, 0, l354, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l354, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l354, 12u32, 1i32)?;
                    l355 = l354;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l356 = s_i32_0;
                    ops::i32_store8(vm, 0, l356, 0u32, l330)?;
                    ops::i32_store8(vm, 0, l356, 1u32, l331)?;
                    ops::i32_store8(vm, 0, l356, 2u32, l332)?;
                    ops::i32_store8(vm, 0, l356, 3u32, l333)?;
                    ops::i32_store8(vm, 0, l356, 4u32, l334)?;
                    ops::i32_store8(vm, 0, l356, 5u32, l335)?;
                    ops::i32_store(vm, 0, l356, 8u32, l339)?;
                    ops::i32_store(vm, 0, l356, 12u32, l341)?;
                    ops::i32_store(vm, 0, l356, 16u32, l343)?;
                    ops::i32_store(vm, 0, l356, 20u32, l345)?;
                    ops::i32_store(vm, 0, l356, 24u32, l347)?;
                    ops::i32_store(vm, 0, l356, 28u32, l349)?;
                    ops::i32_store(vm, 0, l356, 32u32, l351)?;
                    ops::i32_store(vm, 0, l356, 36u32, l353)?;
                    ops::i32_store(vm, 0, l356, 40u32, l355)?;
                    l357 = l356;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l358 = s_i32_0;
                    ops::i32_store8(vm, 0, l358, 0u32, l329)?;
                    ops::i32_store(vm, 0, l358, 4u32, l357)?;
                    s_i32_0 = l358;
                }
            }
            vm.deduct_1(host)?;
            l359 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l359, 0u32)?;
            'blk_104: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l359, 4u32)?;
                    l360 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l360, 5u32)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l361 = s_i32_0;
            'blk_105: {
                if l361 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, 0i32, l158, host)?;
                    l362 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 26usize, 8i64, host)?;
                    l363 = s_i32_0;
                    l364 = l164;
                    l365 = l323;
                    s_i32_1 = ops::i32_load(vm, 0, l364, 4u32)?;
                    'blk_106: {
                        if ops::i64_lt_u(l365, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l366 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l364, l365, host)?;
                            l367 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l368 = s_i32_0;
                            ops::i32_store8(vm, 0, l368, 0u32, l366)?;
                            ops::i32_store(vm, 0, l368, 4u32, l367)?;
                            s_i32_0 = l368;
                        } else {
                            l369 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l370 = s_i32_0;
                            ops::i32_store(vm, 0, l370, 0u32, ops::i32_add(l370, 16i32))?;
                            ops::i32_store(vm, 0, l370, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l370, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l370, 12u32, 1i32)?;
                            l371 = l370;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l372 = s_i32_0;
                            ops::i32_store8(vm, 0, l372, 0u32, l369)?;
                            ops::i32_store(vm, 0, l372, 4u32, l371)?;
                            s_i32_0 = l372;
                        }
                    }
                    l373 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l373, 0u32)?;
                    'blk_107: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l373, 4u32)?;
                            l374 = s_i32_0;
                            l375 = l374;
                            s_i32_0 = ops::i32_load(vm, 0, l375, 0u32)?;
                            l376 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l375, 4u32)?;
                            l377 = s_i32_0;
                            l378 = 0i32;
                            'blk_108: {
                                'blk_109: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l378, l377) != 0 {
                                        break 'blk_108;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l376, ops::i32_mul(l378, 8i32)), 0u32)?;
                                    l379 = s_i64_0;
                                    'blk_110: {
                                        l380 = l157;
                                        l381 = l379;
                                        s_i32_1 = ops::i32_load(vm, 0, l380, 4u32)?;
                                        'blk_111: {
                                            if ops::i64_lt_u(l381, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l382 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l380, l381, host)?;
                                                l383 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l384 = s_i32_0;
                                                ops::i32_store8(vm, 0, l384, 0u32, l382)?;
                                                ops::i32_store(vm, 0, l384, 4u32, l383)?;
                                                s_i32_0 = l384;
                                            } else {
                                                l385 = 0i32;
                                                l386 = 0i32;
                                                l387 = 0i32;
                                                l388 = 0i32;
                                                l389 = 0i32;
                                                l390 = 0i32;
                                                l391 = 0i32;
                                                l392 = 0i64;
                                                l393 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l394 = s_i32_0;
                                                ops::i64_store(vm, 0, l394, 0u32, l392)?;
                                                ops::i64_store(vm, 0, l394, 8u32, l393)?;
                                                l395 = l394;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l396 = s_i32_0;
                                                ops::i32_store(vm, 0, l396, 0u32, ops::i32_add(l396, 16i32))?;
                                                ops::i32_store(vm, 0, l396, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l396, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l396, 12u32, 1i32)?;
                                                l397 = l396;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l398 = s_i32_0;
                                                ops::i32_store(vm, 0, l398, 0u32, ops::i32_add(l398, 16i32))?;
                                                ops::i32_store(vm, 0, l398, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l398, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l398, 12u32, 1i32)?;
                                                l399 = l398;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l400 = s_i32_0;
                                                ops::i32_store(vm, 0, l400, 0u32, ops::i32_add(l400, 16i32))?;
                                                ops::i32_store(vm, 0, l400, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l400, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l400, 12u32, 1i32)?;
                                                l401 = l400;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l402 = s_i32_0;
                                                ops::i32_store(vm, 0, l402, 0u32, ops::i32_add(l402, 16i32))?;
                                                ops::i32_store(vm, 0, l402, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l402, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l402, 12u32, 1i32)?;
                                                l403 = l402;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l404 = s_i32_0;
                                                ops::i32_store(vm, 0, l404, 0u32, ops::i32_add(l404, 16i32))?;
                                                ops::i32_store(vm, 0, l404, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l404, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l404, 12u32, 1i32)?;
                                                l405 = l404;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l406 = s_i32_0;
                                                ops::i32_store(vm, 0, l406, 0u32, ops::i32_add(l406, 16i32))?;
                                                ops::i32_store(vm, 0, l406, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l406, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l406, 12u32, 1i32)?;
                                                l407 = l406;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l408 = s_i32_0;
                                                ops::i32_store(vm, 0, l408, 0u32, ops::i32_add(l408, 16i32))?;
                                                ops::i32_store(vm, 0, l408, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l408, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l408, 12u32, 1i32)?;
                                                l409 = l408;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l410 = s_i32_0;
                                                ops::i32_store(vm, 0, l410, 0u32, ops::i32_add(l410, 16i32))?;
                                                ops::i32_store(vm, 0, l410, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l410, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l410, 12u32, 1i32)?;
                                                l411 = l410;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                l412 = s_i32_0;
                                                ops::i32_store8(vm, 0, l412, 0u32, l386)?;
                                                ops::i32_store8(vm, 0, l412, 1u32, l387)?;
                                                ops::i32_store8(vm, 0, l412, 2u32, l388)?;
                                                ops::i32_store8(vm, 0, l412, 3u32, l389)?;
                                                ops::i32_store8(vm, 0, l412, 4u32, l390)?;
                                                ops::i32_store8(vm, 0, l412, 5u32, l391)?;
                                                ops::i32_store(vm, 0, l412, 8u32, l395)?;
                                                ops::i32_store(vm, 0, l412, 12u32, l397)?;
                                                ops::i32_store(vm, 0, l412, 16u32, l399)?;
                                                ops::i32_store(vm, 0, l412, 20u32, l401)?;
                                                ops::i32_store(vm, 0, l412, 24u32, l403)?;
                                                ops::i32_store(vm, 0, l412, 28u32, l405)?;
                                                ops::i32_store(vm, 0, l412, 32u32, l407)?;
                                                ops::i32_store(vm, 0, l412, 36u32, l409)?;
                                                ops::i32_store(vm, 0, l412, 40u32, l411)?;
                                                l413 = l412;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l414 = s_i32_0;
                                                vm.deduct_1(host)?;
                                                ops::i32_store8(vm, 0, l414, 0u32, l385)?;
                                                ops::i32_store(vm, 0, l414, 4u32, l413)?;
                                                s_i32_0 = l414;
                                            }
                                        }
                                        l415 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l415, 0u32)?;
                                        'blk_112: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l415, 4u32)?;
                                                l416 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l416, 5u32)?;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l417 = s_i32_0;
                                        l418 = l379;
                                        s_i32_1 = ops::i32_load(vm, 0, l362, 4u32)?;
                                        'blk_113: {
                                            if ops::i64_lt_u(l418, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l419 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l362, l418, host)?;
                                                l420 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l421 = s_i32_0;
                                                ops::i32_store8(vm, 0, l421, 0u32, l419)?;
                                                ops::i32_store8(vm, 0, l421, 1u32, l420)?;
                                                s_i32_0 = l421;
                                            } else {
                                                l422 = 0i32;
                                                l423 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l424 = s_i32_0;
                                                ops::i32_store8(vm, 0, l424, 0u32, l422)?;
                                                ops::i32_store8(vm, 0, l424, 1u32, l423)?;
                                                s_i32_0 = l424;
                                            }
                                        }
                                        l425 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l425, 0u32)?;
                                        'blk_114: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l425, 1u32)?;
                                                l426 = s_i32_0;
                                                s_i32_0 = l426;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l427 = s_i32_0;
                                        'blk_115: {
                                            if ops::i32_eqz(l417) != 0 {
                                                s_i32_0 = ops::i32_eqz(l427);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_116: {
                                            if s_i32_0 != 0 {
                                                l428 = l379;
                                                l429 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l362, 4u32)?;
                                                'blk_117: {
                                                    if ops::i64_lt_u(l428, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 30usize, l362, l428, l429, host)?;
                                                        l430 = 1i32;
                                                        l431 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l432 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l432, 0u32, l430)?;
                                                        ops::i32_store8(vm, 0, l432, 1u32, l431)?;
                                                        s_i32_0 = l432;
                                                    } else {
                                                        l433 = 0i32;
                                                        l434 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l435 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l435, 0u32, l433)?;
                                                        ops::i32_store8(vm, 0, l435, 1u32, l434)?;
                                                        s_i32_0 = l435;
                                                    }
                                                }
                                                l436 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l436, 0u32)?;
                                                'blk_118: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l436, 1u32)?;
                                                        l437 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 31usize, l363, l379, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l378 = ops::i32_add(l378, 1i32);
                                    continue 'blk_109;
                                    break 'blk_109;
                                }
                            }
                        } else {
                        }
                    }
                    l438 = 0i64;
                    'blk_119: {
                        'blk_120: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l363, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l438, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_119;
                            }
                            l439 = l438;
                            s_i32_1 = ops::i32_load(vm, 0, l363, 4u32)?;
                            'blk_121: {
                                if ops::i64_lt_u(l439, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l440 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 32usize, l363, l439, host)?;
                                    l441 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l442 = s_i32_0;
                                    ops::i32_store8(vm, 0, l442, 0u32, l440)?;
                                    ops::i64_store(vm, 0, l442, 8u32, l441)?;
                                    s_i32_0 = l442;
                                } else {
                                    l443 = 0i32;
                                    l444 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l445 = s_i32_0;
                                    ops::i32_store8(vm, 0, l445, 0u32, l443)?;
                                    ops::i64_store(vm, 0, l445, 8u32, l444)?;
                                    s_i32_0 = l445;
                                }
                            }
                            l446 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l446, 0u32)?;
                            'blk_122: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l446, 8u32)?;
                                    l447 = s_i64_0;
                                    s_i64_0 = l447;
                                } else {
                                    break 'blk_119;
                                }
                            }
                            l448 = s_i64_0;
                            l438 = ops::i64_add(l438, 1i64);
                            l449 = l448;
                            s_i32_1 = ops::i32_load(vm, 0, l321, 4u32)?;
                            'blk_123: {
                                if ops::i64_lt_u(l449, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l450 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 32usize, l321, l449, host)?;
                                    l451 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l452 = s_i32_0;
                                    ops::i32_store8(vm, 0, l452, 0u32, l450)?;
                                    ops::i64_store(vm, 0, l452, 8u32, l451)?;
                                    s_i32_0 = l452;
                                } else {
                                    l453 = 0i32;
                                    l454 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l455 = s_i32_0;
                                    ops::i32_store8(vm, 0, l455, 0u32, l453)?;
                                    ops::i64_store(vm, 0, l455, 8u32, l454)?;
                                    s_i32_0 = l455;
                                }
                            }
                            l456 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l456, 0u32)?;
                            'blk_124: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l456, 8u32)?;
                                    l457 = s_i64_0;
                                    s_i64_0 = l457;
                                } else {
                                    s_i64_0 = 0i64;
                                }
                            }
                            l458 = s_i64_0;
                            l459 = l448;
                            l460 = ops::i64_add(l458, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l321, 4u32)?;
                            'blk_125: {
                                if ops::i64_lt_u(l459, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 34usize, l321, l459, l460, host)?;
                                    l461 = 1i32;
                                    l462 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l463 = s_i32_0;
                                    ops::i32_store8(vm, 0, l463, 0u32, l461)?;
                                    ops::i32_store8(vm, 0, l463, 1u32, l462)?;
                                    s_i32_0 = l463;
                                } else {
                                    l464 = 0i32;
                                    l465 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l466 = s_i32_0;
                                    ops::i32_store8(vm, 0, l466, 0u32, l464)?;
                                    ops::i32_store8(vm, 0, l466, 1u32, l465)?;
                                    s_i32_0 = l466;
                                }
                            }
                            l467 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l467, 0u32)?;
                            'blk_126: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l467, 1u32)?;
                                    l468 = s_i32_0;
                                }
                            }
                            'blk_127: {
                                if ops::i64_eq(l458, 0i64) != 0 {
                                    l469 = l448;
                                    l470 = l323;
                                    s_i32_1 = ops::i32_load(vm, 0, l322, 4u32)?;
                                    'blk_128: {
                                        if ops::i64_lt_u(l469, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 34usize, l322, l469, l470, host)?;
                                            l471 = 1i32;
                                            l472 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l473 = s_i32_0;
                                            ops::i32_store8(vm, 0, l473, 0u32, l471)?;
                                            ops::i32_store8(vm, 0, l473, 1u32, l472)?;
                                            s_i32_0 = l473;
                                        } else {
                                            l474 = 0i32;
                                            l475 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l476 = s_i32_0;
                                            ops::i32_store8(vm, 0, l476, 0u32, l474)?;
                                            ops::i32_store8(vm, 0, l476, 1u32, l475)?;
                                            s_i32_0 = l476;
                                        }
                                    }
                                    l477 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l477, 0u32)?;
                                    'blk_129: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l477, 1u32)?;
                                            l478 = s_i32_0;
                                        }
                                    }
                                } else {
                                }
                            }
                            l479 = l164;
                            l480 = l448;
                            s_i32_1 = ops::i32_load(vm, 0, l479, 4u32)?;
                            'blk_130: {
                                if ops::i64_lt_u(l480, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l481 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l479, l480, host)?;
                                    l482 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l483 = s_i32_0;
                                    ops::i32_store8(vm, 0, l483, 0u32, l481)?;
                                    ops::i32_store(vm, 0, l483, 4u32, l482)?;
                                    s_i32_0 = l483;
                                } else {
                                    l484 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l485 = s_i32_0;
                                    ops::i32_store(vm, 0, l485, 0u32, ops::i32_add(l485, 16i32))?;
                                    ops::i32_store(vm, 0, l485, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l485, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l485, 12u32, 1i32)?;
                                    l486 = l485;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l487 = s_i32_0;
                                    ops::i32_store8(vm, 0, l487, 0u32, l484)?;
                                    ops::i32_store(vm, 0, l487, 4u32, l486)?;
                                    s_i32_0 = l487;
                                }
                            }
                            l488 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l488, 0u32)?;
                            'blk_131: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l488, 4u32)?;
                                    l489 = s_i32_0;
                                    l490 = l489;
                                    s_i32_0 = ops::i32_load(vm, 0, l490, 0u32)?;
                                    l491 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l490, 4u32)?;
                                    l492 = s_i32_0;
                                    l493 = 0i32;
                                    'blk_132: {
                                        'blk_133: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l493, l492) != 0 {
                                                break 'blk_132;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l491, ops::i32_mul(l493, 8i32)), 0u32)?;
                                            l494 = s_i64_0;
                                            'blk_134: {
                                                l495 = l157;
                                                l496 = l494;
                                                s_i32_1 = ops::i32_load(vm, 0, l495, 4u32)?;
                                                'blk_135: {
                                                    if ops::i64_lt_u(l496, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l497 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l495, l496, host)?;
                                                        l498 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l499 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l499, 0u32, l497)?;
                                                        ops::i32_store(vm, 0, l499, 4u32, l498)?;
                                                        s_i32_0 = l499;
                                                    } else {
                                                        l500 = 0i32;
                                                        l501 = 0i32;
                                                        l502 = 0i32;
                                                        l503 = 0i32;
                                                        l504 = 0i32;
                                                        l505 = 0i32;
                                                        l506 = 0i32;
                                                        l507 = 0i64;
                                                        l508 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l509 = s_i32_0;
                                                        ops::i64_store(vm, 0, l509, 0u32, l507)?;
                                                        ops::i64_store(vm, 0, l509, 8u32, l508)?;
                                                        l510 = l509;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l511 = s_i32_0;
                                                        ops::i32_store(vm, 0, l511, 0u32, ops::i32_add(l511, 16i32))?;
                                                        ops::i32_store(vm, 0, l511, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l511, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l511, 12u32, 1i32)?;
                                                        l512 = l511;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l513 = s_i32_0;
                                                        ops::i32_store(vm, 0, l513, 0u32, ops::i32_add(l513, 16i32))?;
                                                        ops::i32_store(vm, 0, l513, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l513, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l513, 12u32, 1i32)?;
                                                        l514 = l513;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l515 = s_i32_0;
                                                        ops::i32_store(vm, 0, l515, 0u32, ops::i32_add(l515, 16i32))?;
                                                        ops::i32_store(vm, 0, l515, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l515, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l515, 12u32, 1i32)?;
                                                        l516 = l515;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l517 = s_i32_0;
                                                        ops::i32_store(vm, 0, l517, 0u32, ops::i32_add(l517, 16i32))?;
                                                        ops::i32_store(vm, 0, l517, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l517, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l517, 12u32, 1i32)?;
                                                        l518 = l517;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l519 = s_i32_0;
                                                        ops::i32_store(vm, 0, l519, 0u32, ops::i32_add(l519, 16i32))?;
                                                        ops::i32_store(vm, 0, l519, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l519, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l519, 12u32, 1i32)?;
                                                        l520 = l519;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l521 = s_i32_0;
                                                        ops::i32_store(vm, 0, l521, 0u32, ops::i32_add(l521, 16i32))?;
                                                        ops::i32_store(vm, 0, l521, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l521, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l521, 12u32, 1i32)?;
                                                        l522 = l521;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l523 = s_i32_0;
                                                        ops::i32_store(vm, 0, l523, 0u32, ops::i32_add(l523, 16i32))?;
                                                        ops::i32_store(vm, 0, l523, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l523, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l523, 12u32, 1i32)?;
                                                        l524 = l523;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l525 = s_i32_0;
                                                        ops::i32_store(vm, 0, l525, 0u32, ops::i32_add(l525, 16i32))?;
                                                        ops::i32_store(vm, 0, l525, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l525, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l525, 12u32, 1i32)?;
                                                        l526 = l525;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                        l527 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l527, 0u32, l501)?;
                                                        ops::i32_store8(vm, 0, l527, 1u32, l502)?;
                                                        ops::i32_store8(vm, 0, l527, 2u32, l503)?;
                                                        ops::i32_store8(vm, 0, l527, 3u32, l504)?;
                                                        ops::i32_store8(vm, 0, l527, 4u32, l505)?;
                                                        ops::i32_store8(vm, 0, l527, 5u32, l506)?;
                                                        ops::i32_store(vm, 0, l527, 8u32, l510)?;
                                                        ops::i32_store(vm, 0, l527, 12u32, l512)?;
                                                        ops::i32_store(vm, 0, l527, 16u32, l514)?;
                                                        ops::i32_store(vm, 0, l527, 20u32, l516)?;
                                                        ops::i32_store(vm, 0, l527, 24u32, l518)?;
                                                        ops::i32_store(vm, 0, l527, 28u32, l520)?;
                                                        ops::i32_store(vm, 0, l527, 32u32, l522)?;
                                                        ops::i32_store(vm, 0, l527, 36u32, l524)?;
                                                        ops::i32_store(vm, 0, l527, 40u32, l526)?;
                                                        l528 = l527;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l529 = s_i32_0;
                                                        vm.deduct_1(host)?;
                                                        ops::i32_store8(vm, 0, l529, 0u32, l500)?;
                                                        ops::i32_store(vm, 0, l529, 4u32, l528)?;
                                                        s_i32_0 = l529;
                                                    }
                                                }
                                                l530 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l530, 0u32)?;
                                                'blk_136: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l530, 4u32)?;
                                                        l531 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l531, 5u32)?;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l532 = s_i32_0;
                                                l533 = l494;
                                                s_i32_1 = ops::i32_load(vm, 0, l362, 4u32)?;
                                                'blk_137: {
                                                    if ops::i64_lt_u(l533, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l534 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l362, l533, host)?;
                                                        l535 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l536 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l536, 0u32, l534)?;
                                                        ops::i32_store8(vm, 0, l536, 1u32, l535)?;
                                                        s_i32_0 = l536;
                                                    } else {
                                                        l537 = 0i32;
                                                        l538 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l539 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l539, 0u32, l537)?;
                                                        ops::i32_store8(vm, 0, l539, 1u32, l538)?;
                                                        s_i32_0 = l539;
                                                    }
                                                }
                                                l540 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l540, 0u32)?;
                                                'blk_138: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l540, 1u32)?;
                                                        l541 = s_i32_0;
                                                        s_i32_0 = l541;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l542 = s_i32_0;
                                                'blk_139: {
                                                    if ops::i32_eqz(l532) != 0 {
                                                        s_i32_0 = ops::i32_eqz(l542);
                                                    } else {
                                                        s_i32_0 = 0i32;
                                                    }
                                                }
                                                'blk_140: {
                                                    if s_i32_0 != 0 {
                                                        l543 = l494;
                                                        l544 = 1i32;
                                                        s_i32_1 = ops::i32_load(vm, 0, l362, 4u32)?;
                                                        'blk_141: {
                                                            if ops::i64_lt_u(l543, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 30usize, l362, l543, l544, host)?;
                                                                l545 = 1i32;
                                                                l546 = 0i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                l547 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l547, 0u32, l545)?;
                                                                ops::i32_store8(vm, 0, l547, 1u32, l546)?;
                                                                s_i32_0 = l547;
                                                            } else {
                                                                l548 = 0i32;
                                                                l549 = 2i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                l550 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l550, 0u32, l548)?;
                                                                ops::i32_store8(vm, 0, l550, 1u32, l549)?;
                                                                s_i32_0 = l550;
                                                            }
                                                        }
                                                        l551 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l551, 0u32)?;
                                                        'blk_142: {
                                                            if s_i32_0 != 0 {
                                                            } else {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l551, 1u32)?;
                                                                l552 = s_i32_0;
                                                            }
                                                        }
                                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 31usize, l363, l494, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l493 = ops::i32_add(l493, 1i32);
                                            continue 'blk_133;
                                            break 'blk_133;
                                        }
                                    }
                                } else {
                                }
                            }
                            continue 'blk_120;
                            break 'blk_120;
                        }
                    }
                } else {
                }
            }
            l323 = ops::i64_add(l323, 1i64);
            continue 'blk_102;
            break 'blk_102;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 33usize, -1i64, l158, host)?;
    l553 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, 0i32, l158, host)?;
    l554 = s_i32_0;
    l555 = 0i64;
    'blk_143: {
        'blk_144: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l555, l158)) != 0 {
                break 'blk_143;
            }
            l556 = l157;
            l557 = l555;
            s_i32_1 = ops::i32_load(vm, 0, l556, 4u32)?;
            'blk_145: {
                if ops::i64_lt_u(l557, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l558 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l556, l557, host)?;
                    l559 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l560 = s_i32_0;
                    ops::i32_store8(vm, 0, l560, 0u32, l558)?;
                    ops::i32_store(vm, 0, l560, 4u32, l559)?;
                    s_i32_0 = l560;
                } else {
                    l561 = 0i32;
                    l562 = 0i32;
                    l563 = 0i32;
                    l564 = 0i32;
                    l565 = 0i32;
                    l566 = 0i32;
                    l567 = 0i32;
                    l568 = 0i64;
                    l569 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l570 = s_i32_0;
                    ops::i64_store(vm, 0, l570, 0u32, l568)?;
                    ops::i64_store(vm, 0, l570, 8u32, l569)?;
                    l571 = l570;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l572 = s_i32_0;
                    ops::i32_store(vm, 0, l572, 0u32, ops::i32_add(l572, 16i32))?;
                    ops::i32_store(vm, 0, l572, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l572, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l572, 12u32, 1i32)?;
                    l573 = l572;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l574 = s_i32_0;
                    ops::i32_store(vm, 0, l574, 0u32, ops::i32_add(l574, 16i32))?;
                    ops::i32_store(vm, 0, l574, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l574, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l574, 12u32, 1i32)?;
                    l575 = l574;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l576 = s_i32_0;
                    ops::i32_store(vm, 0, l576, 0u32, ops::i32_add(l576, 16i32))?;
                    ops::i32_store(vm, 0, l576, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l576, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l576, 12u32, 1i32)?;
                    l577 = l576;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l578 = s_i32_0;
                    ops::i32_store(vm, 0, l578, 0u32, ops::i32_add(l578, 16i32))?;
                    ops::i32_store(vm, 0, l578, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l578, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l578, 12u32, 1i32)?;
                    l579 = l578;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l580 = s_i32_0;
                    ops::i32_store(vm, 0, l580, 0u32, ops::i32_add(l580, 16i32))?;
                    ops::i32_store(vm, 0, l580, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l580, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l580, 12u32, 1i32)?;
                    l581 = l580;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l582 = s_i32_0;
                    ops::i32_store(vm, 0, l582, 0u32, ops::i32_add(l582, 16i32))?;
                    ops::i32_store(vm, 0, l582, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l582, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l582, 12u32, 1i32)?;
                    l583 = l582;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l584 = s_i32_0;
                    ops::i32_store(vm, 0, l584, 0u32, ops::i32_add(l584, 16i32))?;
                    ops::i32_store(vm, 0, l584, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l584, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l584, 12u32, 1i32)?;
                    l585 = l584;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l586 = s_i32_0;
                    ops::i32_store(vm, 0, l586, 0u32, ops::i32_add(l586, 16i32))?;
                    ops::i32_store(vm, 0, l586, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l586, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l586, 12u32, 1i32)?;
                    l587 = l586;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l588 = s_i32_0;
                    ops::i32_store8(vm, 0, l588, 0u32, l562)?;
                    ops::i32_store8(vm, 0, l588, 1u32, l563)?;
                    ops::i32_store8(vm, 0, l588, 2u32, l564)?;
                    ops::i32_store8(vm, 0, l588, 3u32, l565)?;
                    ops::i32_store8(vm, 0, l588, 4u32, l566)?;
                    ops::i32_store8(vm, 0, l588, 5u32, l567)?;
                    ops::i32_store(vm, 0, l588, 8u32, l571)?;
                    ops::i32_store(vm, 0, l588, 12u32, l573)?;
                    ops::i32_store(vm, 0, l588, 16u32, l575)?;
                    ops::i32_store(vm, 0, l588, 20u32, l577)?;
                    ops::i32_store(vm, 0, l588, 24u32, l579)?;
                    ops::i32_store(vm, 0, l588, 28u32, l581)?;
                    ops::i32_store(vm, 0, l588, 32u32, l583)?;
                    ops::i32_store(vm, 0, l588, 36u32, l585)?;
                    ops::i32_store(vm, 0, l588, 40u32, l587)?;
                    l589 = l588;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l590 = s_i32_0;
                    ops::i32_store8(vm, 0, l590, 0u32, l561)?;
                    ops::i32_store(vm, 0, l590, 4u32, l589)?;
                    s_i32_0 = l590;
                }
            }
            vm.deduct_1(host)?;
            l591 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l591, 0u32)?;
            'blk_146: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l591, 4u32)?;
                    l592 = s_i32_0;
                    s_i32_0 = l592;
                } else {
                    break 'blk_143;
                }
            }
            l593 = s_i32_0;
            l594 = l555;
            s_i32_1 = ops::i32_load(vm, 0, l165, 4u32)?;
            'blk_147: {
                if ops::i64_lt_u(l594, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l595 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l165, l594, host)?;
                    l596 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l597 = s_i32_0;
                    ops::i32_store8(vm, 0, l597, 0u32, l595)?;
                    ops::i32_store8(vm, 0, l597, 1u32, l596)?;
                    s_i32_0 = l597;
                } else {
                    l598 = 0i32;
                    l599 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l600 = s_i32_0;
                    ops::i32_store8(vm, 0, l600, 0u32, l598)?;
                    ops::i32_store8(vm, 0, l600, 1u32, l599)?;
                    s_i32_0 = l600;
                }
            }
            l601 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l601, 0u32)?;
            'blk_148: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l601, 1u32)?;
                    l602 = s_i32_0;
                    s_i32_0 = l602;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l603 = s_i32_0;
            l604 = l555;
            s_i32_1 = ops::i32_load(vm, 0, l321, 4u32)?;
            'blk_149: {
                if ops::i64_lt_u(l604, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l605 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 32usize, l321, l604, host)?;
                    l606 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l607 = s_i32_0;
                    ops::i32_store8(vm, 0, l607, 0u32, l605)?;
                    ops::i64_store(vm, 0, l607, 8u32, l606)?;
                    s_i32_0 = l607;
                } else {
                    l608 = 0i32;
                    l609 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l610 = s_i32_0;
                    ops::i32_store8(vm, 0, l610, 0u32, l608)?;
                    ops::i64_store(vm, 0, l610, 8u32, l609)?;
                    s_i32_0 = l610;
                }
            }
            l611 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l611, 0u32)?;
            'blk_150: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l611, 8u32)?;
                    l612 = s_i64_0;
                    s_i64_0 = l612;
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l613 = s_i64_0;
            l614 = l555;
            s_i32_1 = ops::i32_load(vm, 0, l322, 4u32)?;
            'blk_151: {
                if ops::i64_lt_u(l614, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l615 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 32usize, l322, l614, host)?;
                    l616 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l617 = s_i32_0;
                    ops::i32_store8(vm, 0, l617, 0u32, l615)?;
                    ops::i64_store(vm, 0, l617, 8u32, l616)?;
                    s_i32_0 = l617;
                } else {
                    l618 = 0i32;
                    l619 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l620 = s_i32_0;
                    ops::i32_store8(vm, 0, l620, 0u32, l618)?;
                    ops::i64_store(vm, 0, l620, 8u32, l619)?;
                    s_i32_0 = l620;
                }
            }
            l621 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l621, 0u32)?;
            'blk_152: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l621, 8u32)?;
                    l622 = s_i64_0;
                    s_i64_0 = l622;
                } else {
                    s_i64_0 = -1i64;
                }
            }
            l623 = s_i64_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l593, 5u32)?;
            'blk_153: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    'blk_154: {
                        if ops::i32_eqz(l603) != 0 {
                            'blk_155: {
                                if ops::i64_eq(l613, 1i64) != 0 {
                                    s_i32_0 = ops::i64_ne(l623, -1i64);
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
            'blk_156: {
                if s_i32_0 != 0 {
                    l624 = l157;
                    l625 = l623;
                    s_i32_1 = ops::i32_load(vm, 0, l624, 4u32)?;
                    'blk_157: {
                        if ops::i64_lt_u(l625, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l626 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l624, l625, host)?;
                            l627 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l628 = s_i32_0;
                            ops::i32_store8(vm, 0, l628, 0u32, l626)?;
                            ops::i32_store(vm, 0, l628, 4u32, l627)?;
                            s_i32_0 = l628;
                        } else {
                            l629 = 0i32;
                            l630 = 0i32;
                            l631 = 0i32;
                            l632 = 0i32;
                            l633 = 0i32;
                            l634 = 0i32;
                            l635 = 0i32;
                            l636 = 0i64;
                            l637 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l638 = s_i32_0;
                            ops::i64_store(vm, 0, l638, 0u32, l636)?;
                            ops::i64_store(vm, 0, l638, 8u32, l637)?;
                            l639 = l638;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l640 = s_i32_0;
                            ops::i32_store(vm, 0, l640, 0u32, ops::i32_add(l640, 16i32))?;
                            ops::i32_store(vm, 0, l640, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l640, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l640, 12u32, 1i32)?;
                            l641 = l640;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l642 = s_i32_0;
                            ops::i32_store(vm, 0, l642, 0u32, ops::i32_add(l642, 16i32))?;
                            ops::i32_store(vm, 0, l642, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l642, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l642, 12u32, 1i32)?;
                            l643 = l642;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l644 = s_i32_0;
                            ops::i32_store(vm, 0, l644, 0u32, ops::i32_add(l644, 16i32))?;
                            ops::i32_store(vm, 0, l644, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l644, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l644, 12u32, 1i32)?;
                            l645 = l644;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l646 = s_i32_0;
                            ops::i32_store(vm, 0, l646, 0u32, ops::i32_add(l646, 16i32))?;
                            ops::i32_store(vm, 0, l646, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l646, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l646, 12u32, 1i32)?;
                            l647 = l646;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l648 = s_i32_0;
                            ops::i32_store(vm, 0, l648, 0u32, ops::i32_add(l648, 16i32))?;
                            ops::i32_store(vm, 0, l648, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l648, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l648, 12u32, 1i32)?;
                            vm.deduct_1(host)?;
                            l649 = l648;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l650 = s_i32_0;
                            ops::i32_store(vm, 0, l650, 0u32, ops::i32_add(l650, 16i32))?;
                            ops::i32_store(vm, 0, l650, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l650, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l650, 12u32, 1i32)?;
                            l651 = l650;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l652 = s_i32_0;
                            ops::i32_store(vm, 0, l652, 0u32, ops::i32_add(l652, 16i32))?;
                            ops::i32_store(vm, 0, l652, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l652, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l652, 12u32, 1i32)?;
                            l653 = l652;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l654 = s_i32_0;
                            ops::i32_store(vm, 0, l654, 0u32, ops::i32_add(l654, 16i32))?;
                            ops::i32_store(vm, 0, l654, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l654, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l654, 12u32, 1i32)?;
                            l655 = l654;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l656 = s_i32_0;
                            ops::i32_store8(vm, 0, l656, 0u32, l630)?;
                            ops::i32_store8(vm, 0, l656, 1u32, l631)?;
                            ops::i32_store8(vm, 0, l656, 2u32, l632)?;
                            ops::i32_store8(vm, 0, l656, 3u32, l633)?;
                            ops::i32_store8(vm, 0, l656, 4u32, l634)?;
                            ops::i32_store8(vm, 0, l656, 5u32, l635)?;
                            ops::i32_store(vm, 0, l656, 8u32, l639)?;
                            ops::i32_store(vm, 0, l656, 12u32, l641)?;
                            ops::i32_store(vm, 0, l656, 16u32, l643)?;
                            ops::i32_store(vm, 0, l656, 20u32, l645)?;
                            ops::i32_store(vm, 0, l656, 24u32, l647)?;
                            ops::i32_store(vm, 0, l656, 28u32, l649)?;
                            ops::i32_store(vm, 0, l656, 32u32, l651)?;
                            ops::i32_store(vm, 0, l656, 36u32, l653)?;
                            ops::i32_store(vm, 0, l656, 40u32, l655)?;
                            l657 = l656;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l658 = s_i32_0;
                            ops::i32_store8(vm, 0, l658, 0u32, l629)?;
                            ops::i32_store(vm, 0, l658, 4u32, l657)?;
                            s_i32_0 = l658;
                        }
                    }
                    l659 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l659, 0u32)?;
                    'blk_158: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l659, 4u32)?;
                            l660 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l660, 0u32)?;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l593, 0u32)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l661 = s_i32_0;
                    'blk_159: {
                        if l661 != 0 {
                            l662 = l555;
                            l663 = l623;
                            s_i32_1 = ops::i32_load(vm, 0, l553, 4u32)?;
                            'blk_160: {
                                if ops::i64_lt_u(l662, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 34usize, l553, l662, l663, host)?;
                                    l664 = 1i32;
                                    l665 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l666 = s_i32_0;
                                    ops::i32_store8(vm, 0, l666, 0u32, l664)?;
                                    ops::i32_store8(vm, 0, l666, 1u32, l665)?;
                                    s_i32_0 = l666;
                                } else {
                                    l667 = 0i32;
                                    l668 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l669 = s_i32_0;
                                    ops::i32_store8(vm, 0, l669, 0u32, l667)?;
                                    ops::i32_store8(vm, 0, l669, 1u32, l668)?;
                                    s_i32_0 = l669;
                                }
                            }
                            l670 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l670, 0u32)?;
                            'blk_161: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l670, 1u32)?;
                                    l671 = s_i32_0;
                                }
                            }
                            l672 = l555;
                            l673 = 1i32;
                            s_i32_1 = ops::i32_load(vm, 0, l554, 4u32)?;
                            'blk_162: {
                                if ops::i64_lt_u(l672, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 30usize, l554, l672, l673, host)?;
                                    l674 = 1i32;
                                    l675 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l676 = s_i32_0;
                                    ops::i32_store8(vm, 0, l676, 0u32, l674)?;
                                    ops::i32_store8(vm, 0, l676, 1u32, l675)?;
                                    s_i32_0 = l676;
                                } else {
                                    l677 = 0i32;
                                    l678 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l679 = s_i32_0;
                                    ops::i32_store8(vm, 0, l679, 0u32, l677)?;
                                    ops::i32_store8(vm, 0, l679, 1u32, l678)?;
                                    s_i32_0 = l679;
                                }
                            }
                            l680 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l680, 0u32)?;
                            'blk_163: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l680, 1u32)?;
                                    l681 = s_i32_0;
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l555 = ops::i64_add(l555, 1i64);
            continue 'blk_144;
            break 'blk_144;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l158, host)?;
    l682 = s_i32_0;
    l683 = 0i64;
    'blk_164: {
        'blk_165: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l683, l158)) != 0 {
                break 'blk_164;
            }
            l684 = l683;
            s_i32_1 = ops::i32_load(vm, 0, l554, 4u32)?;
            'blk_166: {
                if ops::i64_lt_u(l684, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l685 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l554, l684, host)?;
                    l686 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l687 = s_i32_0;
                    ops::i32_store8(vm, 0, l687, 0u32, l685)?;
                    ops::i32_store8(vm, 0, l687, 1u32, l686)?;
                    s_i32_0 = l687;
                } else {
                    l688 = 0i32;
                    l689 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l690 = s_i32_0;
                    ops::i32_store8(vm, 0, l690, 0u32, l688)?;
                    ops::i32_store8(vm, 0, l690, 1u32, l689)?;
                    s_i32_0 = l690;
                }
            }
            l691 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l691, 0u32)?;
            'blk_167: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l691, 1u32)?;
                    l692 = s_i32_0;
                    s_i32_0 = l692;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l693 = s_i32_0;
            'blk_168: {
                if ops::i32_eqz(l693) != 0 {
                    l694 = l157;
                    l695 = l683;
                    s_i32_1 = ops::i32_load(vm, 0, l694, 4u32)?;
                    'blk_169: {
                        if ops::i64_lt_u(l695, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l696 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l694, l695, host)?;
                            l697 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l698 = s_i32_0;
                            ops::i32_store8(vm, 0, l698, 0u32, l696)?;
                            ops::i32_store(vm, 0, l698, 4u32, l697)?;
                            s_i32_0 = l698;
                        } else {
                            l699 = 0i32;
                            l700 = 0i32;
                            l701 = 0i32;
                            l702 = 0i32;
                            l703 = 0i32;
                            l704 = 0i32;
                            l705 = 0i32;
                            l706 = 0i64;
                            l707 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l708 = s_i32_0;
                            ops::i64_store(vm, 0, l708, 0u32, l706)?;
                            ops::i64_store(vm, 0, l708, 8u32, l707)?;
                            l709 = l708;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l710 = s_i32_0;
                            ops::i32_store(vm, 0, l710, 0u32, ops::i32_add(l710, 16i32))?;
                            ops::i32_store(vm, 0, l710, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l710, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l710, 12u32, 1i32)?;
                            l711 = l710;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l712 = s_i32_0;
                            ops::i32_store(vm, 0, l712, 0u32, ops::i32_add(l712, 16i32))?;
                            ops::i32_store(vm, 0, l712, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l712, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l712, 12u32, 1i32)?;
                            l713 = l712;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l714 = s_i32_0;
                            ops::i32_store(vm, 0, l714, 0u32, ops::i32_add(l714, 16i32))?;
                            ops::i32_store(vm, 0, l714, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l714, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l714, 12u32, 1i32)?;
                            l715 = l714;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l716 = s_i32_0;
                            ops::i32_store(vm, 0, l716, 0u32, ops::i32_add(l716, 16i32))?;
                            ops::i32_store(vm, 0, l716, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l716, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l716, 12u32, 1i32)?;
                            l717 = l716;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l718 = s_i32_0;
                            ops::i32_store(vm, 0, l718, 0u32, ops::i32_add(l718, 16i32))?;
                            ops::i32_store(vm, 0, l718, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l718, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l718, 12u32, 1i32)?;
                            l719 = l718;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l720 = s_i32_0;
                            ops::i32_store(vm, 0, l720, 0u32, ops::i32_add(l720, 16i32))?;
                            ops::i32_store(vm, 0, l720, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l720, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l720, 12u32, 1i32)?;
                            l721 = l720;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l722 = s_i32_0;
                            ops::i32_store(vm, 0, l722, 0u32, ops::i32_add(l722, 16i32))?;
                            ops::i32_store(vm, 0, l722, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l722, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l722, 12u32, 1i32)?;
                            l723 = l722;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l724 = s_i32_0;
                            ops::i32_store(vm, 0, l724, 0u32, ops::i32_add(l724, 16i32))?;
                            ops::i32_store(vm, 0, l724, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l724, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l724, 12u32, 1i32)?;
                            l725 = l724;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l726 = s_i32_0;
                            ops::i32_store8(vm, 0, l726, 0u32, l700)?;
                            ops::i32_store8(vm, 0, l726, 1u32, l701)?;
                            ops::i32_store8(vm, 0, l726, 2u32, l702)?;
                            ops::i32_store8(vm, 0, l726, 3u32, l703)?;
                            ops::i32_store8(vm, 0, l726, 4u32, l704)?;
                            ops::i32_store8(vm, 0, l726, 5u32, l705)?;
                            ops::i32_store(vm, 0, l726, 8u32, l709)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l726, 12u32, l711)?;
                            ops::i32_store(vm, 0, l726, 16u32, l713)?;
                            ops::i32_store(vm, 0, l726, 20u32, l715)?;
                            ops::i32_store(vm, 0, l726, 24u32, l717)?;
                            ops::i32_store(vm, 0, l726, 28u32, l719)?;
                            ops::i32_store(vm, 0, l726, 32u32, l721)?;
                            ops::i32_store(vm, 0, l726, 36u32, l723)?;
                            ops::i32_store(vm, 0, l726, 40u32, l725)?;
                            l727 = l726;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l728 = s_i32_0;
                            ops::i32_store8(vm, 0, l728, 0u32, l699)?;
                            ops::i32_store(vm, 0, l728, 4u32, l727)?;
                            s_i32_0 = l728;
                        }
                    }
                    l729 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l729, 0u32)?;
                    'blk_170: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l729, 4u32)?;
                            l730 = s_i32_0;
                            s_i32_0 = l730;
                        } else {
                            break 'blk_164;
                        }
                    }
                    l731 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                    l732 = s_i32_0;
                    l733 = 0i64;
                    'blk_171: {
                        'blk_172: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l733, l158)) != 0 {
                                break 'blk_171;
                            }
                            l734 = l733;
                            s_i32_1 = ops::i32_load(vm, 0, l553, 4u32)?;
                            'blk_173: {
                                if ops::i64_lt_u(l734, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l735 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 32usize, l553, l734, host)?;
                                    l736 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l737 = s_i32_0;
                                    ops::i32_store8(vm, 0, l737, 0u32, l735)?;
                                    ops::i64_store(vm, 0, l737, 8u32, l736)?;
                                    s_i32_0 = l737;
                                } else {
                                    l738 = 0i32;
                                    l739 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l740 = s_i32_0;
                                    ops::i32_store8(vm, 0, l740, 0u32, l738)?;
                                    ops::i64_store(vm, 0, l740, 8u32, l739)?;
                                    s_i32_0 = l740;
                                }
                            }
                            l741 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l741, 0u32)?;
                            'blk_174: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l741, 8u32)?;
                                    l742 = s_i64_0;
                                    s_i64_0 = l742;
                                } else {
                                    s_i64_0 = -1i64;
                                }
                            }
                            l743 = s_i64_0;
                            'blk_175: {
                                if ops::i64_eq(l743, l683) != 0 {
                                    l744 = l157;
                                    l745 = l733;
                                    s_i32_1 = ops::i32_load(vm, 0, l744, 4u32)?;
                                    'blk_176: {
                                        if ops::i64_lt_u(l745, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l746 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l744, l745, host)?;
                                            l747 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l748 = s_i32_0;
                                            ops::i32_store8(vm, 0, l748, 0u32, l746)?;
                                            ops::i32_store(vm, 0, l748, 4u32, l747)?;
                                            s_i32_0 = l748;
                                        } else {
                                            l749 = 0i32;
                                            l750 = 0i32;
                                            l751 = 0i32;
                                            l752 = 0i32;
                                            l753 = 0i32;
                                            l754 = 0i32;
                                            l755 = 0i32;
                                            l756 = 0i64;
                                            l757 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l758 = s_i32_0;
                                            ops::i64_store(vm, 0, l758, 0u32, l756)?;
                                            ops::i64_store(vm, 0, l758, 8u32, l757)?;
                                            l759 = l758;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l760 = s_i32_0;
                                            ops::i32_store(vm, 0, l760, 0u32, ops::i32_add(l760, 16i32))?;
                                            ops::i32_store(vm, 0, l760, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l760, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l760, 12u32, 1i32)?;
                                            l761 = l760;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l762 = s_i32_0;
                                            ops::i32_store(vm, 0, l762, 0u32, ops::i32_add(l762, 16i32))?;
                                            ops::i32_store(vm, 0, l762, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l762, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l762, 12u32, 1i32)?;
                                            l763 = l762;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l764 = s_i32_0;
                                            ops::i32_store(vm, 0, l764, 0u32, ops::i32_add(l764, 16i32))?;
                                            ops::i32_store(vm, 0, l764, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l764, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l764, 12u32, 1i32)?;
                                            l765 = l764;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l766 = s_i32_0;
                                            ops::i32_store(vm, 0, l766, 0u32, ops::i32_add(l766, 16i32))?;
                                            ops::i32_store(vm, 0, l766, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l766, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l766, 12u32, 1i32)?;
                                            l767 = l766;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l768 = s_i32_0;
                                            ops::i32_store(vm, 0, l768, 0u32, ops::i32_add(l768, 16i32))?;
                                            ops::i32_store(vm, 0, l768, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l768, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l768, 12u32, 1i32)?;
                                            l769 = l768;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l770 = s_i32_0;
                                            ops::i32_store(vm, 0, l770, 0u32, ops::i32_add(l770, 16i32))?;
                                            ops::i32_store(vm, 0, l770, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l770, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l770, 12u32, 1i32)?;
                                            l771 = l770;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l772 = s_i32_0;
                                            ops::i32_store(vm, 0, l772, 0u32, ops::i32_add(l772, 16i32))?;
                                            ops::i32_store(vm, 0, l772, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l772, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l772, 12u32, 1i32)?;
                                            l773 = l772;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l774 = s_i32_0;
                                            ops::i32_store(vm, 0, l774, 0u32, ops::i32_add(l774, 16i32))?;
                                            ops::i32_store(vm, 0, l774, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l774, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l774, 12u32, 1i32)?;
                                            l775 = l774;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                            l776 = s_i32_0;
                                            ops::i32_store8(vm, 0, l776, 0u32, l750)?;
                                            ops::i32_store8(vm, 0, l776, 1u32, l751)?;
                                            ops::i32_store8(vm, 0, l776, 2u32, l752)?;
                                            ops::i32_store8(vm, 0, l776, 3u32, l753)?;
                                            ops::i32_store8(vm, 0, l776, 4u32, l754)?;
                                            ops::i32_store8(vm, 0, l776, 5u32, l755)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l776, 8u32, l759)?;
                                            ops::i32_store(vm, 0, l776, 12u32, l761)?;
                                            ops::i32_store(vm, 0, l776, 16u32, l763)?;
                                            ops::i32_store(vm, 0, l776, 20u32, l765)?;
                                            ops::i32_store(vm, 0, l776, 24u32, l767)?;
                                            ops::i32_store(vm, 0, l776, 28u32, l769)?;
                                            ops::i32_store(vm, 0, l776, 32u32, l771)?;
                                            ops::i32_store(vm, 0, l776, 36u32, l773)?;
                                            ops::i32_store(vm, 0, l776, 40u32, l775)?;
                                            l777 = l776;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l778 = s_i32_0;
                                            ops::i32_store8(vm, 0, l778, 0u32, l749)?;
                                            ops::i32_store(vm, 0, l778, 4u32, l777)?;
                                            s_i32_0 = l778;
                                        }
                                    }
                                    l779 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l779, 0u32)?;
                                    'blk_177: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l779, 4u32)?;
                                            l780 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l732, l780, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l733 = ops::i64_add(l733, 1i64);
                            continue 'blk_172;
                            break 'blk_172;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l732, 4u32)?;
                    'blk_178: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l682, l731, host)?;
                        } else {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l732, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l731, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l682, s_i32_1, host)?;
                        }
                    }
                } else {
                }
            }
            l683 = ops::i64_add(l683, 1i64);
            continue 'blk_165;
            break 'blk_165;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l682, host)?;
    l781 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l781, 4u32)?;
    l782 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l781, host)?;
    l783 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l782, host)?;
    l784 = s_i32_0;
    l785 = 0i64;
    'blk_179: {
        'blk_180: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l785, l782)) != 0 {
                break 'blk_179;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, 0i32, l782, host)?;
            l786 = s_i32_0;
            l787 = l785;
            l788 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l786, 4u32)?;
            'blk_181: {
                if ops::i64_lt_u(l787, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 30usize, l786, l787, l788, host)?;
                    l789 = 1i32;
                    l790 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l791 = s_i32_0;
                    ops::i32_store8(vm, 0, l791, 0u32, l789)?;
                    ops::i32_store8(vm, 0, l791, 1u32, l790)?;
                    s_i32_0 = l791;
                } else {
                    l792 = 0i32;
                    l793 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l794 = s_i32_0;
                    ops::i32_store8(vm, 0, l794, 0u32, l792)?;
                    ops::i32_store8(vm, 0, l794, 1u32, l793)?;
                    s_i32_0 = l794;
                }
            }
            l795 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l795, 0u32)?;
            'blk_182: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l795, 1u32)?;
                    l796 = s_i32_0;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 26usize, 8i64, host)?;
            l797 = s_i32_0;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 31usize, l797, l785, host)?;
            l798 = 0i64;
            'blk_183: {
                'blk_184: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l797, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l798, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_183;
                    }
                    l799 = l798;
                    s_i32_1 = ops::i32_load(vm, 0, l797, 4u32)?;
                    'blk_185: {
                        if ops::i64_lt_u(l799, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l800 = 1i32;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 32usize, l797, l799, host)?;
                            l801 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l802 = s_i32_0;
                            ops::i32_store8(vm, 0, l802, 0u32, l800)?;
                            ops::i64_store(vm, 0, l802, 8u32, l801)?;
                            s_i32_0 = l802;
                        } else {
                            l803 = 0i32;
                            l804 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l805 = s_i32_0;
                            ops::i32_store8(vm, 0, l805, 0u32, l803)?;
                            ops::i64_store(vm, 0, l805, 8u32, l804)?;
                            s_i32_0 = l805;
                        }
                    }
                    l806 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l806, 0u32)?;
                    'blk_186: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l806, 8u32)?;
                            l807 = s_i64_0;
                            s_i64_0 = l807;
                        } else {
                            break 'blk_183;
                        }
                    }
                    l808 = s_i64_0;
                    l798 = ops::i64_add(l798, 1i64);
                    l809 = l783;
                    l810 = l808;
                    s_i32_1 = ops::i32_load(vm, 0, l809, 4u32)?;
                    'blk_187: {
                        if ops::i64_lt_u(l810, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l811 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l809, l810, host)?;
                            l812 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l813 = s_i32_0;
                            ops::i32_store8(vm, 0, l813, 0u32, l811)?;
                            ops::i32_store(vm, 0, l813, 4u32, l812)?;
                            s_i32_0 = l813;
                        } else {
                            l814 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l815 = s_i32_0;
                            ops::i32_store(vm, 0, l815, 0u32, ops::i32_add(l815, 16i32))?;
                            ops::i32_store(vm, 0, l815, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l815, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l815, 12u32, 1i32)?;
                            l816 = l815;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l817 = s_i32_0;
                            ops::i32_store8(vm, 0, l817, 0u32, l814)?;
                            ops::i32_store(vm, 0, l817, 4u32, l816)?;
                            s_i32_0 = l817;
                        }
                    }
                    l818 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l818, 0u32)?;
                    'blk_188: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l818, 4u32)?;
                            l819 = s_i32_0;
                            l820 = l819;
                            s_i32_0 = ops::i32_load(vm, 0, l820, 0u32)?;
                            l821 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l820, 4u32)?;
                            l822 = s_i32_0;
                            l823 = 0i32;
                            'blk_189: {
                                'blk_190: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l823, l822) != 0 {
                                        break 'blk_189;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l821, ops::i32_mul(l823, 8i32)), 0u32)?;
                                    l824 = s_i64_0;
                                    'blk_191: {
                                        l825 = l824;
                                        s_i32_1 = ops::i32_load(vm, 0, l786, 4u32)?;
                                        'blk_192: {
                                            if ops::i64_lt_u(l825, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l826 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l786, l825, host)?;
                                                l827 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l828 = s_i32_0;
                                                ops::i32_store8(vm, 0, l828, 0u32, l826)?;
                                                ops::i32_store8(vm, 0, l828, 1u32, l827)?;
                                                s_i32_0 = l828;
                                            } else {
                                                l829 = 0i32;
                                                l830 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l831 = s_i32_0;
                                                ops::i32_store8(vm, 0, l831, 0u32, l829)?;
                                                ops::i32_store8(vm, 0, l831, 1u32, l830)?;
                                                s_i32_0 = l831;
                                            }
                                        }
                                        l832 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l832, 0u32)?;
                                        'blk_193: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l832, 1u32)?;
                                                l833 = s_i32_0;
                                                s_i32_0 = l833;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l834 = s_i32_0;
                                        'blk_194: {
                                            if ops::i32_eqz(l834) != 0 {
                                                l835 = l824;
                                                l836 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l786, 4u32)?;
                                                'blk_195: {
                                                    if ops::i64_lt_u(l835, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 30usize, l786, l835, l836, host)?;
                                                        l837 = 1i32;
                                                        l838 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l839 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l839, 0u32, l837)?;
                                                        ops::i32_store8(vm, 0, l839, 1u32, l838)?;
                                                        s_i32_0 = l839;
                                                    } else {
                                                        l840 = 0i32;
                                                        l841 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l842 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l842, 0u32, l840)?;
                                                        ops::i32_store8(vm, 0, l842, 1u32, l841)?;
                                                        s_i32_0 = l842;
                                                    }
                                                }
                                                l843 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l843, 0u32)?;
                                                'blk_196: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l843, 1u32)?;
                                                        l844 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 31usize, l797, l824, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l823 = ops::i32_add(l823, 1i32);
                                    continue 'blk_190;
                                    break 'blk_190;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_184;
                    break 'blk_184;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l786, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l784, s_i32_1, host)?;
            l785 = ops::i64_add(l785, 1i64);
            continue 'blk_180;
            break 'blk_180;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l784, host)?;
    l845 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, 0i32, l782, host)?;
    l846 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l782, host)?;
    l847 = s_i32_0;
    l848 = 0i64;
    'blk_197: {
        'blk_198: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l848, l782)) != 0 {
                break 'blk_197;
            }
            l849 = l848;
            s_i32_1 = ops::i32_load(vm, 0, l846, 4u32)?;
            'blk_199: {
                if ops::i64_lt_u(l849, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l850 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l846, l849, host)?;
                    l851 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l852 = s_i32_0;
                    ops::i32_store8(vm, 0, l852, 0u32, l850)?;
                    ops::i32_store8(vm, 0, l852, 1u32, l851)?;
                    s_i32_0 = l852;
                } else {
                    l853 = 0i32;
                    l854 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l855 = s_i32_0;
                    ops::i32_store8(vm, 0, l855, 0u32, l853)?;
                    ops::i32_store8(vm, 0, l855, 1u32, l854)?;
                    s_i32_0 = l855;
                }
            }
            l856 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l856, 0u32)?;
            'blk_200: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l856, 1u32)?;
                    l857 = s_i32_0;
                    s_i32_0 = l857;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l858 = s_i32_0;
            'blk_201: {
                if ops::i32_eqz(l858) != 0 {
                    l859 = l845;
                    l860 = l848;
                    s_i32_1 = ops::i32_load(vm, 0, l859, 4u32)?;
                    'blk_202: {
                        if ops::i64_lt_u(l860, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l861 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l859, l860, host)?;
                            l862 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l863 = s_i32_0;
                            ops::i32_store8(vm, 0, l863, 0u32, l861)?;
                            ops::i32_store(vm, 0, l863, 4u32, l862)?;
                            s_i32_0 = l863;
                        } else {
                            l864 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l865 = s_i32_0;
                            ops::i32_store(vm, 0, l865, 0u32, ops::i32_add(l865, 16i32))?;
                            ops::i32_store(vm, 0, l865, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l865, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l865, 12u32, 1i32)?;
                            l866 = l865;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l867 = s_i32_0;
                            ops::i32_store8(vm, 0, l867, 0u32, l864)?;
                            ops::i32_store(vm, 0, l867, 4u32, l866)?;
                            s_i32_0 = l867;
                        }
                    }
                    l868 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l868, 0u32)?;
                    'blk_203: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l868, 4u32)?;
                            l869 = s_i32_0;
                            s_i32_0 = l869;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l870 = s_i32_0;
                            ops::i32_store(vm, 0, l870, 0u32, ops::i32_add(l870, 16i32))?;
                            ops::i32_store(vm, 0, l870, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l870, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l870, 12u32, 1i32)?;
                            s_i32_0 = l870;
                        }
                    }
                    l871 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 26usize, 4i64, host)?;
                    l872 = s_i32_0;
                    l873 = l848;
                    'blk_204: {
                        'blk_205: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l873, l782)) != 0 {
                                break 'blk_204;
                            }
                            l874 = l873;
                            s_i32_1 = ops::i32_load(vm, 0, l846, 4u32)?;
                            'blk_206: {
                                if ops::i64_lt_u(l874, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l875 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l846, l874, host)?;
                                    l876 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l877 = s_i32_0;
                                    ops::i32_store8(vm, 0, l877, 0u32, l875)?;
                                    ops::i32_store8(vm, 0, l877, 1u32, l876)?;
                                    s_i32_0 = l877;
                                } else {
                                    l878 = 0i32;
                                    l879 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l880 = s_i32_0;
                                    ops::i32_store8(vm, 0, l880, 0u32, l878)?;
                                    ops::i32_store8(vm, 0, l880, 1u32, l879)?;
                                    s_i32_0 = l880;
                                }
                            }
                            l881 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l881, 0u32)?;
                            'blk_207: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l881, 1u32)?;
                                    l882 = s_i32_0;
                                    s_i32_0 = l882;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l883 = s_i32_0;
                            'blk_208: {
                                if ops::i32_eqz(l883) != 0 {
                                    l884 = l871;
                                    l885 = l873;
                                    s_i32_1 = ops::i32_load(vm, 0, l884, 4u32)?;
                                    'blk_209: {
                                        if ops::i64_lt_u(l885, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l886 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 36usize, l884, l885, host)?;
                                            l887 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l888 = s_i32_0;
                                            ops::i32_store8(vm, 0, l888, 0u32, l886)?;
                                            ops::i32_store8(vm, 0, l888, 1u32, l887)?;
                                            s_i32_0 = l888;
                                        } else {
                                            l889 = 0i32;
                                            l890 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l891 = s_i32_0;
                                            ops::i32_store8(vm, 0, l891, 0u32, l889)?;
                                            ops::i32_store8(vm, 0, l891, 1u32, l890)?;
                                            s_i32_0 = l891;
                                        }
                                    }
                                    l892 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l892, 0u32)?;
                                    'blk_210: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l892, 1u32)?;
                                            l893 = s_i32_0;
                                            s_i32_0 = l893;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l894 = s_i32_0;
                                    l895 = l845;
                                    l896 = l873;
                                    s_i32_1 = ops::i32_load(vm, 0, l895, 4u32)?;
                                    'blk_211: {
                                        if ops::i64_lt_u(l896, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l897 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l895, l896, host)?;
                                            l898 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l899 = s_i32_0;
                                            ops::i32_store8(vm, 0, l899, 0u32, l897)?;
                                            ops::i32_store(vm, 0, l899, 4u32, l898)?;
                                            s_i32_0 = l899;
                                        } else {
                                            l900 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l901 = s_i32_0;
                                            ops::i32_store(vm, 0, l901, 0u32, ops::i32_add(l901, 16i32))?;
                                            ops::i32_store(vm, 0, l901, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l901, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l901, 12u32, 1i32)?;
                                            l902 = l901;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l903 = s_i32_0;
                                            ops::i32_store8(vm, 0, l903, 0u32, l900)?;
                                            ops::i32_store(vm, 0, l903, 4u32, l902)?;
                                            s_i32_0 = l903;
                                        }
                                    }
                                    l904 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l904, 0u32)?;
                                    'blk_212: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l904, 4u32)?;
                                            l905 = s_i32_0;
                                            s_i32_0 = l905;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l906 = s_i32_0;
                                            ops::i32_store(vm, 0, l906, 0u32, ops::i32_add(l906, 16i32))?;
                                            ops::i32_store(vm, 0, l906, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l906, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l906, 12u32, 1i32)?;
                                            s_i32_0 = l906;
                                        }
                                    }
                                    l907 = s_i32_0;
                                    l908 = l907;
                                    l909 = l848;
                                    s_i32_1 = ops::i32_load(vm, 0, l908, 4u32)?;
                                    'blk_213: {
                                        if ops::i64_lt_u(l909, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l910 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 36usize, l908, l909, host)?;
                                            l911 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l912 = s_i32_0;
                                            ops::i32_store8(vm, 0, l912, 0u32, l910)?;
                                            ops::i32_store8(vm, 0, l912, 1u32, l911)?;
                                            s_i32_0 = l912;
                                        } else {
                                            l913 = 0i32;
                                            l914 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l915 = s_i32_0;
                                            ops::i32_store8(vm, 0, l915, 0u32, l913)?;
                                            ops::i32_store8(vm, 0, l915, 1u32, l914)?;
                                            s_i32_0 = l915;
                                        }
                                    }
                                    l916 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l916, 0u32)?;
                                    'blk_214: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l916, 1u32)?;
                                            l917 = s_i32_0;
                                            s_i32_0 = l917;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l918 = s_i32_0;
                                    'blk_215: {
                                        if l894 != 0 {
                                            s_i32_0 = l918;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_216: {
                                        if s_i32_0 != 0 {
                                            l919 = l873;
                                            l920 = 1i32;
                                            s_i32_1 = ops::i32_load(vm, 0, l846, 4u32)?;
                                            'blk_217: {
                                                if ops::i64_lt_u(l919, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 30usize, l846, l919, l920, host)?;
                                                    l921 = 1i32;
                                                    l922 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l923 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l923, 0u32, l921)?;
                                                    ops::i32_store8(vm, 0, l923, 1u32, l922)?;
                                                    s_i32_0 = l923;
                                                } else {
                                                    l924 = 0i32;
                                                    l925 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l926 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l926, 0u32, l924)?;
                                                    ops::i32_store8(vm, 0, l926, 1u32, l925)?;
                                                    s_i32_0 = l926;
                                                }
                                            }
                                            l927 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l927, 0u32)?;
                                            'blk_218: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l927, 1u32)?;
                                                    l928 = s_i32_0;
                                                }
                                            }
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 31usize, l872, l873, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l873 = ops::i64_add(l873, 1i64);
                            continue 'blk_205;
                            break 'blk_205;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l872, host)?;
                    l929 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l929, 4u32)?;
                    'blk_219: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            l930 = l781;
                            l931 = l848;
                            s_i32_1 = ops::i32_load(vm, 0, l930, 4u32)?;
                            'blk_220: {
                                if ops::i64_lt_u(l931, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l932 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l930, l931, host)?;
                                    l933 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l934 = s_i32_0;
                                    ops::i32_store8(vm, 0, l934, 0u32, l932)?;
                                    ops::i32_store(vm, 0, l934, 4u32, l933)?;
                                    s_i32_0 = l934;
                                } else {
                                    l935 = 0i32;
                                    l936 = 0i32;
                                    l937 = 0i32;
                                    l938 = 0i32;
                                    l939 = 0i32;
                                    l940 = 0i32;
                                    l941 = 0i32;
                                    l942 = 0i64;
                                    l943 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l944 = s_i32_0;
                                    ops::i64_store(vm, 0, l944, 0u32, l942)?;
                                    ops::i64_store(vm, 0, l944, 8u32, l943)?;
                                    l945 = l944;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l946 = s_i32_0;
                                    ops::i32_store(vm, 0, l946, 0u32, ops::i32_add(l946, 16i32))?;
                                    ops::i32_store(vm, 0, l946, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l946, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l946, 12u32, 1i32)?;
                                    l947 = l946;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l948 = s_i32_0;
                                    ops::i32_store(vm, 0, l948, 0u32, ops::i32_add(l948, 16i32))?;
                                    ops::i32_store(vm, 0, l948, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l948, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l948, 12u32, 1i32)?;
                                    l949 = l948;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l950 = s_i32_0;
                                    ops::i32_store(vm, 0, l950, 0u32, ops::i32_add(l950, 16i32))?;
                                    ops::i32_store(vm, 0, l950, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l950, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l950, 12u32, 1i32)?;
                                    l951 = l950;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l952 = s_i32_0;
                                    ops::i32_store(vm, 0, l952, 0u32, ops::i32_add(l952, 16i32))?;
                                    ops::i32_store(vm, 0, l952, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l952, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l952, 12u32, 1i32)?;
                                    l953 = l952;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l954 = s_i32_0;
                                    ops::i32_store(vm, 0, l954, 0u32, ops::i32_add(l954, 16i32))?;
                                    ops::i32_store(vm, 0, l954, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l954, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l954, 12u32, 1i32)?;
                                    l955 = l954;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    vm.deduct_1(host)?;
                                    l956 = s_i32_0;
                                    ops::i32_store(vm, 0, l956, 0u32, ops::i32_add(l956, 16i32))?;
                                    ops::i32_store(vm, 0, l956, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l956, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l956, 12u32, 1i32)?;
                                    l957 = l956;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l958 = s_i32_0;
                                    ops::i32_store(vm, 0, l958, 0u32, ops::i32_add(l958, 16i32))?;
                                    ops::i32_store(vm, 0, l958, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l958, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l958, 12u32, 1i32)?;
                                    l959 = l958;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l960 = s_i32_0;
                                    ops::i32_store(vm, 0, l960, 0u32, ops::i32_add(l960, 16i32))?;
                                    ops::i32_store(vm, 0, l960, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l960, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l960, 12u32, 1i32)?;
                                    l961 = l960;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                    l962 = s_i32_0;
                                    ops::i32_store8(vm, 0, l962, 0u32, l936)?;
                                    ops::i32_store8(vm, 0, l962, 1u32, l937)?;
                                    ops::i32_store8(vm, 0, l962, 2u32, l938)?;
                                    ops::i32_store8(vm, 0, l962, 3u32, l939)?;
                                    ops::i32_store8(vm, 0, l962, 4u32, l940)?;
                                    ops::i32_store8(vm, 0, l962, 5u32, l941)?;
                                    ops::i32_store(vm, 0, l962, 8u32, l945)?;
                                    ops::i32_store(vm, 0, l962, 12u32, l947)?;
                                    ops::i32_store(vm, 0, l962, 16u32, l949)?;
                                    ops::i32_store(vm, 0, l962, 20u32, l951)?;
                                    ops::i32_store(vm, 0, l962, 24u32, l953)?;
                                    ops::i32_store(vm, 0, l962, 28u32, l955)?;
                                    ops::i32_store(vm, 0, l962, 32u32, l957)?;
                                    ops::i32_store(vm, 0, l962, 36u32, l959)?;
                                    ops::i32_store(vm, 0, l962, 40u32, l961)?;
                                    l963 = l962;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l964 = s_i32_0;
                                    ops::i32_store8(vm, 0, l964, 0u32, l935)?;
                                    ops::i32_store(vm, 0, l964, 4u32, l963)?;
                                    s_i32_0 = l964;
                                }
                            }
                            l965 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l965, 0u32)?;
                            'blk_221: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l965, 4u32)?;
                                    l966 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l847, l966, host)?;
                                } else {
                                }
                            }
                        } else {
                            l967 = 0i64;
                            l968 = -1i64;
                            l969 = -1i64;
                            l970 = l929;
                            s_i32_0 = ops::i32_load(vm, 0, l970, 0u32)?;
                            l971 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l970, 4u32)?;
                            l972 = s_i32_0;
                            l973 = 0i32;
                            'blk_222: {
                                'blk_223: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l973, l972) != 0 {
                                        break 'blk_222;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l971, ops::i32_mul(l973, 8i32)), 0u32)?;
                                    l974 = s_i64_0;
                                    'blk_224: {
                                        l975 = l781;
                                        l976 = l974;
                                        s_i32_1 = ops::i32_load(vm, 0, l975, 4u32)?;
                                        'blk_225: {
                                            if ops::i64_lt_u(l976, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l977 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l975, l976, host)?;
                                                l978 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l979 = s_i32_0;
                                                ops::i32_store8(vm, 0, l979, 0u32, l977)?;
                                                ops::i32_store(vm, 0, l979, 4u32, l978)?;
                                                s_i32_0 = l979;
                                            } else {
                                                l980 = 0i32;
                                                l981 = 0i32;
                                                l982 = 0i32;
                                                l983 = 0i32;
                                                l984 = 0i32;
                                                l985 = 0i32;
                                                l986 = 0i32;
                                                l987 = 0i64;
                                                l988 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l989 = s_i32_0;
                                                ops::i64_store(vm, 0, l989, 0u32, l987)?;
                                                ops::i64_store(vm, 0, l989, 8u32, l988)?;
                                                l990 = l989;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l991 = s_i32_0;
                                                ops::i32_store(vm, 0, l991, 0u32, ops::i32_add(l991, 16i32))?;
                                                ops::i32_store(vm, 0, l991, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l991, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l991, 12u32, 1i32)?;
                                                l992 = l991;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l993 = s_i32_0;
                                                ops::i32_store(vm, 0, l993, 0u32, ops::i32_add(l993, 16i32))?;
                                                ops::i32_store(vm, 0, l993, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l993, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l993, 12u32, 1i32)?;
                                                l994 = l993;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l995 = s_i32_0;
                                                ops::i32_store(vm, 0, l995, 0u32, ops::i32_add(l995, 16i32))?;
                                                ops::i32_store(vm, 0, l995, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l995, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l995, 12u32, 1i32)?;
                                                l996 = l995;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l997 = s_i32_0;
                                                ops::i32_store(vm, 0, l997, 0u32, ops::i32_add(l997, 16i32))?;
                                                ops::i32_store(vm, 0, l997, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l997, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l997, 12u32, 1i32)?;
                                                l998 = l997;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l999 = s_i32_0;
                                                ops::i32_store(vm, 0, l999, 0u32, ops::i32_add(l999, 16i32))?;
                                                ops::i32_store(vm, 0, l999, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l999, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l999, 12u32, 1i32)?;
                                                l1000 = l999;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1001 = s_i32_0;
                                                ops::i32_store(vm, 0, l1001, 0u32, ops::i32_add(l1001, 16i32))?;
                                                ops::i32_store(vm, 0, l1001, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1001, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1001, 12u32, 1i32)?;
                                                l1002 = l1001;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1003 = s_i32_0;
                                                ops::i32_store(vm, 0, l1003, 0u32, ops::i32_add(l1003, 16i32))?;
                                                ops::i32_store(vm, 0, l1003, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1003, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1003, 12u32, 1i32)?;
                                                l1004 = l1003;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1005 = s_i32_0;
                                                ops::i32_store(vm, 0, l1005, 0u32, ops::i32_add(l1005, 16i32))?;
                                                ops::i32_store(vm, 0, l1005, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1005, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1005, 12u32, 1i32)?;
                                                l1006 = l1005;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                l1007 = s_i32_0;
                                                ops::i32_store8(vm, 0, l1007, 0u32, l981)?;
                                                ops::i32_store8(vm, 0, l1007, 1u32, l982)?;
                                                ops::i32_store8(vm, 0, l1007, 2u32, l983)?;
                                                ops::i32_store8(vm, 0, l1007, 3u32, l984)?;
                                                ops::i32_store8(vm, 0, l1007, 4u32, l985)?;
                                                ops::i32_store8(vm, 0, l1007, 5u32, l986)?;
                                                ops::i32_store(vm, 0, l1007, 8u32, l990)?;
                                                ops::i32_store(vm, 0, l1007, 12u32, l992)?;
                                                ops::i32_store(vm, 0, l1007, 16u32, l994)?;
                                                ops::i32_store(vm, 0, l1007, 20u32, l996)?;
                                                ops::i32_store(vm, 0, l1007, 24u32, l998)?;
                                                ops::i32_store(vm, 0, l1007, 28u32, l1000)?;
                                                ops::i32_store(vm, 0, l1007, 32u32, l1002)?;
                                                ops::i32_store(vm, 0, l1007, 36u32, l1004)?;
                                                ops::i32_store(vm, 0, l1007, 40u32, l1006)?;
                                                l1008 = l1007;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l1009 = s_i32_0;
                                                vm.deduct_1(host)?;
                                                ops::i32_store8(vm, 0, l1009, 0u32, l980)?;
                                                ops::i32_store(vm, 0, l1009, 4u32, l1008)?;
                                                s_i32_0 = l1009;
                                            }
                                        }
                                        l1010 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l1010, 0u32)?;
                                        'blk_226: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l1010, 4u32)?;
                                                l1011 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1011, 4u32)?;
                                                'blk_227: {
                                                    if s_i32_0 != 0 {
                                                        l967 = ops::i64_add(l967, 1i64);
                                                        'blk_228: {
                                                            if ops::i64_eq(l968, -1i64) != 0 {
                                                                l968 = l974;
                                                            } else {
                                                            }
                                                        }
                                                    } else {
                                                    }
                                                }
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1011, 5u32)?;
                                                'blk_229: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i64_eq(l969, -1i64);
                                                    } else {
                                                        s_i32_0 = 0i32;
                                                    }
                                                }
                                                'blk_230: {
                                                    if s_i32_0 != 0 {
                                                        l969 = l974;
                                                    } else {
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                    }
                                    l973 = ops::i32_add(l973, 1i32);
                                    continue 'blk_223;
                                    break 'blk_223;
                                }
                            }
                            'blk_231: {
                                if ops::i64_gt_u(l967, 1i64) != 0 {
                                    l1012 = l929;
                                    s_i32_0 = ops::i32_load(vm, 0, l1012, 0u32)?;
                                    l1013 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l1012, 4u32)?;
                                    l1014 = s_i32_0;
                                    l1015 = 0i32;
                                    'blk_232: {
                                        'blk_233: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l1015, l1014) != 0 {
                                                break 'blk_232;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1013, ops::i32_mul(l1015, 8i32)), 0u32)?;
                                            l1016 = s_i64_0;
                                            'blk_234: {
                                                l1017 = l781;
                                                l1018 = l1016;
                                                s_i32_1 = ops::i32_load(vm, 0, l1017, 4u32)?;
                                                'blk_235: {
                                                    if ops::i64_lt_u(l1018, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l1019 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l1017, l1018, host)?;
                                                        l1020 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l1021 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1021, 0u32, l1019)?;
                                                        ops::i32_store(vm, 0, l1021, 4u32, l1020)?;
                                                        s_i32_0 = l1021;
                                                    } else {
                                                        l1022 = 0i32;
                                                        l1023 = 0i32;
                                                        l1024 = 0i32;
                                                        l1025 = 0i32;
                                                        l1026 = 0i32;
                                                        l1027 = 0i32;
                                                        l1028 = 0i32;
                                                        l1029 = 0i64;
                                                        l1030 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1031 = s_i32_0;
                                                        ops::i64_store(vm, 0, l1031, 0u32, l1029)?;
                                                        ops::i64_store(vm, 0, l1031, 8u32, l1030)?;
                                                        l1032 = l1031;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1033 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1033, 0u32, ops::i32_add(l1033, 16i32))?;
                                                        ops::i32_store(vm, 0, l1033, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1033, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1033, 12u32, 1i32)?;
                                                        l1034 = l1033;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1035 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1035, 0u32, ops::i32_add(l1035, 16i32))?;
                                                        ops::i32_store(vm, 0, l1035, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1035, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1035, 12u32, 1i32)?;
                                                        l1036 = l1035;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1037 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1037, 0u32, ops::i32_add(l1037, 16i32))?;
                                                        ops::i32_store(vm, 0, l1037, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1037, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1037, 12u32, 1i32)?;
                                                        l1038 = l1037;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1039 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1039, 0u32, ops::i32_add(l1039, 16i32))?;
                                                        ops::i32_store(vm, 0, l1039, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1039, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1039, 12u32, 1i32)?;
                                                        l1040 = l1039;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1041 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1041, 0u32, ops::i32_add(l1041, 16i32))?;
                                                        ops::i32_store(vm, 0, l1041, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1041, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1041, 12u32, 1i32)?;
                                                        l1042 = l1041;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1043 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1043, 0u32, ops::i32_add(l1043, 16i32))?;
                                                        ops::i32_store(vm, 0, l1043, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1043, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1043, 12u32, 1i32)?;
                                                        l1044 = l1043;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1045 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1045, 0u32, ops::i32_add(l1045, 16i32))?;
                                                        ops::i32_store(vm, 0, l1045, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1045, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1045, 12u32, 1i32)?;
                                                        l1046 = l1045;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1047 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1047, 0u32, ops::i32_add(l1047, 16i32))?;
                                                        ops::i32_store(vm, 0, l1047, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1047, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1047, 12u32, 1i32)?;
                                                        l1048 = l1047;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                        l1049 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1049, 0u32, l1023)?;
                                                        ops::i32_store8(vm, 0, l1049, 1u32, l1024)?;
                                                        ops::i32_store8(vm, 0, l1049, 2u32, l1025)?;
                                                        ops::i32_store8(vm, 0, l1049, 3u32, l1026)?;
                                                        ops::i32_store8(vm, 0, l1049, 4u32, l1027)?;
                                                        ops::i32_store8(vm, 0, l1049, 5u32, l1028)?;
                                                        ops::i32_store(vm, 0, l1049, 8u32, l1032)?;
                                                        ops::i32_store(vm, 0, l1049, 12u32, l1034)?;
                                                        ops::i32_store(vm, 0, l1049, 16u32, l1036)?;
                                                        ops::i32_store(vm, 0, l1049, 20u32, l1038)?;
                                                        ops::i32_store(vm, 0, l1049, 24u32, l1040)?;
                                                        ops::i32_store(vm, 0, l1049, 28u32, l1042)?;
                                                        ops::i32_store(vm, 0, l1049, 32u32, l1044)?;
                                                        ops::i32_store(vm, 0, l1049, 36u32, l1046)?;
                                                        ops::i32_store(vm, 0, l1049, 40u32, l1048)?;
                                                        l1050 = l1049;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l1051 = s_i32_0;
                                                        vm.deduct_1(host)?;
                                                        ops::i32_store8(vm, 0, l1051, 0u32, l1022)?;
                                                        ops::i32_store(vm, 0, l1051, 4u32, l1050)?;
                                                        s_i32_0 = l1051;
                                                    }
                                                }
                                                l1052 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1052, 0u32)?;
                                                'blk_236: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l1052, 4u32)?;
                                                        l1053 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l847, l1053, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l1015 = ops::i32_add(l1015, 1i32);
                                            continue 'blk_233;
                                            break 'blk_233;
                                        }
                                    }
                                } else {
                                    'blk_237: {
                                        if ops::i64_eq(l968, -1i64) != 0 {
                                            'blk_238: {
                                                if ops::i64_ne(l969, -1i64) != 0 {
                                                    s_i64_0 = l969;
                                                } else {
                                                    s_i64_0 = l848;
                                                }
                                            }
                                            l968 = s_i64_0;
                                        } else {
                                        }
                                    }
                                    l1054 = l781;
                                    l1055 = l968;
                                    s_i32_1 = ops::i32_load(vm, 0, l1054, 4u32)?;
                                    'blk_239: {
                                        if ops::i64_lt_u(l1055, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1056 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l1054, l1055, host)?;
                                            l1057 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1058 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1058, 0u32, l1056)?;
                                            ops::i32_store(vm, 0, l1058, 4u32, l1057)?;
                                            s_i32_0 = l1058;
                                        } else {
                                            l1059 = 0i32;
                                            l1060 = 0i32;
                                            l1061 = 0i32;
                                            l1062 = 0i32;
                                            l1063 = 0i32;
                                            l1064 = 0i32;
                                            l1065 = 0i32;
                                            l1066 = 0i64;
                                            l1067 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1068 = s_i32_0;
                                            ops::i64_store(vm, 0, l1068, 0u32, l1066)?;
                                            ops::i64_store(vm, 0, l1068, 8u32, l1067)?;
                                            l1069 = l1068;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1070 = s_i32_0;
                                            ops::i32_store(vm, 0, l1070, 0u32, ops::i32_add(l1070, 16i32))?;
                                            ops::i32_store(vm, 0, l1070, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1070, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1070, 12u32, 1i32)?;
                                            l1071 = l1070;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1072 = s_i32_0;
                                            ops::i32_store(vm, 0, l1072, 0u32, ops::i32_add(l1072, 16i32))?;
                                            ops::i32_store(vm, 0, l1072, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1072, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1072, 12u32, 1i32)?;
                                            l1073 = l1072;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1074 = s_i32_0;
                                            ops::i32_store(vm, 0, l1074, 0u32, ops::i32_add(l1074, 16i32))?;
                                            ops::i32_store(vm, 0, l1074, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1074, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1074, 12u32, 1i32)?;
                                            l1075 = l1074;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1076 = s_i32_0;
                                            ops::i32_store(vm, 0, l1076, 0u32, ops::i32_add(l1076, 16i32))?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l1076, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1076, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1076, 12u32, 1i32)?;
                                            l1077 = l1076;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1078 = s_i32_0;
                                            ops::i32_store(vm, 0, l1078, 0u32, ops::i32_add(l1078, 16i32))?;
                                            ops::i32_store(vm, 0, l1078, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1078, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1078, 12u32, 1i32)?;
                                            l1079 = l1078;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1080 = s_i32_0;
                                            ops::i32_store(vm, 0, l1080, 0u32, ops::i32_add(l1080, 16i32))?;
                                            ops::i32_store(vm, 0, l1080, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1080, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1080, 12u32, 1i32)?;
                                            l1081 = l1080;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1082 = s_i32_0;
                                            ops::i32_store(vm, 0, l1082, 0u32, ops::i32_add(l1082, 16i32))?;
                                            ops::i32_store(vm, 0, l1082, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1082, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1082, 12u32, 1i32)?;
                                            l1083 = l1082;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1084 = s_i32_0;
                                            ops::i32_store(vm, 0, l1084, 0u32, ops::i32_add(l1084, 16i32))?;
                                            ops::i32_store(vm, 0, l1084, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1084, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1084, 12u32, 1i32)?;
                                            l1085 = l1084;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                            l1086 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1086, 0u32, l1060)?;
                                            ops::i32_store8(vm, 0, l1086, 1u32, l1061)?;
                                            ops::i32_store8(vm, 0, l1086, 2u32, l1062)?;
                                            ops::i32_store8(vm, 0, l1086, 3u32, l1063)?;
                                            ops::i32_store8(vm, 0, l1086, 4u32, l1064)?;
                                            ops::i32_store8(vm, 0, l1086, 5u32, l1065)?;
                                            ops::i32_store(vm, 0, l1086, 8u32, l1069)?;
                                            ops::i32_store(vm, 0, l1086, 12u32, l1071)?;
                                            ops::i32_store(vm, 0, l1086, 16u32, l1073)?;
                                            ops::i32_store(vm, 0, l1086, 20u32, l1075)?;
                                            ops::i32_store(vm, 0, l1086, 24u32, l1077)?;
                                            ops::i32_store(vm, 0, l1086, 28u32, l1079)?;
                                            ops::i32_store(vm, 0, l1086, 32u32, l1081)?;
                                            ops::i32_store(vm, 0, l1086, 36u32, l1083)?;
                                            ops::i32_store(vm, 0, l1086, 40u32, l1085)?;
                                            l1087 = l1086;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1088 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1088, 0u32, l1059)?;
                                            ops::i32_store(vm, 0, l1088, 4u32, l1087)?;
                                            s_i32_0 = l1088;
                                        }
                                    }
                                    l1089 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1089, 0u32)?;
                                    'blk_240: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1089, 4u32)?;
                                            l1090 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l929, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                            l1091 = s_i32_0;
                                            l1092 = l929;
                                            s_i32_0 = ops::i32_load(vm, 0, l1092, 0u32)?;
                                            l1093 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l1092, 4u32)?;
                                            l1094 = s_i32_0;
                                            l1095 = 0i32;
                                            'blk_241: {
                                                'blk_242: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l1095, l1094) != 0 {
                                                        break 'blk_241;
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1093, ops::i32_mul(l1095, 8i32)), 0u32)?;
                                                    l1096 = s_i64_0;
                                                    'blk_243: {
                                                        'blk_244: {
                                                            if ops::i64_ne(l1096, l968) != 0 {
                                                                l1097 = l781;
                                                                l1098 = l1096;
                                                                s_i32_1 = ops::i32_load(vm, 0, l1097, 4u32)?;
                                                                'blk_245: {
                                                                    if ops::i64_lt_u(l1098, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                        l1099 = 1i32;
                                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l1097, l1098, host)?;
                                                                        l1100 = s_i32_0;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                        l1101 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l1101, 0u32, l1099)?;
                                                                        ops::i32_store(vm, 0, l1101, 4u32, l1100)?;
                                                                        s_i32_0 = l1101;
                                                                    } else {
                                                                        l1102 = 0i32;
                                                                        l1103 = 0i32;
                                                                        l1104 = 0i32;
                                                                        l1105 = 0i32;
                                                                        l1106 = 0i32;
                                                                        l1107 = 0i32;
                                                                        l1108 = 0i32;
                                                                        l1109 = 0i64;
                                                                        l1110 = 0i64;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1111 = s_i32_0;
                                                                        ops::i64_store(vm, 0, l1111, 0u32, l1109)?;
                                                                        ops::i64_store(vm, 0, l1111, 8u32, l1110)?;
                                                                        l1112 = l1111;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1113 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1113, 0u32, ops::i32_add(l1113, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1113, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1113, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1113, 12u32, 1i32)?;
                                                                        l1114 = l1113;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1115 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1115, 0u32, ops::i32_add(l1115, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1115, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1115, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1115, 12u32, 1i32)?;
                                                                        l1116 = l1115;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1117 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1117, 0u32, ops::i32_add(l1117, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1117, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1117, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1117, 12u32, 1i32)?;
                                                                        l1118 = l1117;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1119 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1119, 0u32, ops::i32_add(l1119, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1119, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1119, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1119, 12u32, 1i32)?;
                                                                        l1120 = l1119;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1121 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1121, 0u32, ops::i32_add(l1121, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1121, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1121, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1121, 12u32, 1i32)?;
                                                                        l1122 = l1121;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1123 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1123, 0u32, ops::i32_add(l1123, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1123, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1123, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1123, 12u32, 1i32)?;
                                                                        l1124 = l1123;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1125 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1125, 0u32, ops::i32_add(l1125, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1125, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1125, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1125, 12u32, 1i32)?;
                                                                        l1126 = l1125;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1127 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1127, 0u32, ops::i32_add(l1127, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1127, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1127, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1127, 12u32, 1i32)?;
                                                                        l1128 = l1127;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                                        l1129 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l1129, 0u32, l1103)?;
                                                                        ops::i32_store8(vm, 0, l1129, 1u32, l1104)?;
                                                                        ops::i32_store8(vm, 0, l1129, 2u32, l1105)?;
                                                                        ops::i32_store8(vm, 0, l1129, 3u32, l1106)?;
                                                                        ops::i32_store8(vm, 0, l1129, 4u32, l1107)?;
                                                                        ops::i32_store8(vm, 0, l1129, 5u32, l1108)?;
                                                                        ops::i32_store(vm, 0, l1129, 8u32, l1112)?;
                                                                        ops::i32_store(vm, 0, l1129, 12u32, l1114)?;
                                                                        ops::i32_store(vm, 0, l1129, 16u32, l1116)?;
                                                                        ops::i32_store(vm, 0, l1129, 20u32, l1118)?;
                                                                        ops::i32_store(vm, 0, l1129, 24u32, l1120)?;
                                                                        ops::i32_store(vm, 0, l1129, 28u32, l1122)?;
                                                                        ops::i32_store(vm, 0, l1129, 32u32, l1124)?;
                                                                        ops::i32_store(vm, 0, l1129, 36u32, l1126)?;
                                                                        ops::i32_store(vm, 0, l1129, 40u32, l1128)?;
                                                                        vm.deduct_1(host)?;
                                                                        l1130 = l1129;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                        l1131 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l1131, 0u32, l1102)?;
                                                                        ops::i32_store(vm, 0, l1131, 4u32, l1130)?;
                                                                        s_i32_0 = l1131;
                                                                    }
                                                                }
                                                                l1132 = s_i32_0;
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1132, 0u32)?;
                                                                'blk_246: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l1132, 4u32)?;
                                                                        l1133 = s_i32_0;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1091, l1133, host)?;
                                                                    } else {
                                                                    }
                                                                }
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l1095 = ops::i32_add(l1095, 1i32);
                                                    continue 'blk_242;
                                                    break 'blk_242;
                                                }
                                            }
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l1091, host)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l1090, s_i32_2, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l847, s_i32_1, host)?;
                                        } else {
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                }
            }
            l848 = ops::i64_add(l848, 1i64);
            continue 'blk_198;
            break 'blk_198;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l847, host)?;
    l1134 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l1135 = s_i32_0;
    l1136 = l9;
    s_i32_0 = ops::i32_load(vm, 0, l1136, 0u32)?;
    l1137 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1136, 4u32)?;
    l1138 = s_i32_0;
    l1139 = 0i32;
    'blk_247: {
        'blk_248: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1139, l1138) != 0 {
                break 'blk_247;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1137, ops::i32_mul(l1139, 4i32)), 0u32)?;
            l1140 = s_i32_0;
            'blk_249: {
                s_i32_0 = ops::i32_load(vm, 0, l1140, 32u32)?;
                l1141 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1141, 0u32)?;
                l1142 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1141, 4u32)?;
                l1143 = s_i32_0;
                l1144 = 0i32;
                'blk_250: {
                    'blk_251: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l1144, l1143) != 0 {
                            break 'blk_250;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1142, ops::i32_mul(l1144, 4i32)), 0u32)?;
                        l1145 = s_i32_0;
                        'blk_252: {
                            s_i32_0 = ops::i32_load(vm, 0, l1140, 28u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 37usize, s_i32_0, l1145, host)?;
                            'blk_253: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l1135, l1145, host)?;
                                    l1135 = s_i32_0;
                                } else {
                                }
                            }
                        }
                        l1144 = ops::i32_add(l1144, 1i32);
                        continue 'blk_251;
                        break 'blk_251;
                    }
                }
            }
            l1139 = ops::i32_add(l1139, 1i32);
            continue 'blk_248;
            break 'blk_248;
        }
    }
    l1146 = l1134;
    s_i32_0 = ops::i32_load(vm, 0, l1146, 0u32)?;
    l1147 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1146, 4u32)?;
    l1148 = s_i32_0;
    l1149 = 0i32;
    'blk_254: {
        'blk_255: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1149, l1148) != 0 {
                break 'blk_254;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1147, ops::i32_mul(l1149, 4i32)), 0u32)?;
            l1150 = s_i32_0;
            'blk_256: {
                s_i32_0 = ops::i32_load(vm, 0, l1150, 32u32)?;
                l1151 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1151, 0u32)?;
                l1152 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1151, 4u32)?;
                l1153 = s_i32_0;
                l1154 = 0i32;
                'blk_257: {
                    'blk_258: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l1154, l1153) != 0 {
                            break 'blk_257;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1152, ops::i32_mul(l1154, 4i32)), 0u32)?;
                        l1155 = s_i32_0;
                        'blk_259: {
                            s_i32_0 = ops::i32_load(vm, 0, l1150, 28u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 37usize, s_i32_0, l1155, host)?;
                            'blk_260: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l1135, l1155, host)?;
                                    l1135 = s_i32_0;
                                } else {
                                }
                            }
                        }
                        l1154 = ops::i32_add(l1154, 1i32);
                        continue 'blk_258;
                        break 'blk_258;
                    }
                }
            }
            l1149 = ops::i32_add(l1149, 1i32);
            continue 'blk_255;
            break 'blk_255;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1134, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l1156 = s_i32_0;
    l1157 = l1134;
    s_i32_0 = ops::i32_load(vm, 0, l1157, 0u32)?;
    l1158 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1157, 4u32)?;
    l1159 = s_i32_0;
    l1160 = 0i32;
    'blk_261: {
        'blk_262: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1160, l1159) != 0 {
                break 'blk_261;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1158, ops::i32_mul(l1160, 4i32)), 0u32)?;
            l1161 = s_i32_0;
            'blk_263: {
                s_i32_0 = ops::i32_load(vm, 0, l1161, 24u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l1161, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 38usize, s_i32_0, s_i32_1, host)?;
                l1162 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1161, 36u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 39usize, s_i32_0, l1135, host)?;
                l1163 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l1161, 0u32)?;
                s_i32_2 = ops::i32_load(vm, 0, l1161, 16u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 40usize, s_i32_0, 1i32, s_i32_2, l1162, l1163, host)?;
                l1164 = s_i32_0;
                l1165 = l1161;
                l1166 = l1162;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                l1167 = s_i32_1;
                vm.memory_copy(0, 0, l1167, l1165, 44i32, host)?;
                ops::i32_store(vm, 0, l1167, 24u32, l1166)?;
                l1168 = l1167;
                l1169 = l1164;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                l1170 = s_i32_1;
                vm.memory_copy(0, 0, l1170, l1168, 44i32, host)?;
                ops::i32_store(vm, 0, l1170, 40u32, l1169)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1156, l1170, host)?;
            }
            l1160 = ops::i32_add(l1160, 1i32);
            continue 'blk_262;
            break 'blk_262;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l1156, host)?;
    l1171 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1171, 4u32)?;
    l1172 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, 0i32, l1172, host)?;
    l1173 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1024i64), host)?;
    l1174 = s_i32_0;
    l1175 = 0i64;
    'blk_264: {
        'blk_265: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l1175, l1172)) != 0 {
                break 'blk_264;
            }
            l1176 = -1i64;
            l1177 = 0i64;
            'blk_266: {
                'blk_267: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l1177, l1172)) != 0 {
                        break 'blk_266;
                    }
                    l1178 = l1177;
                    s_i32_1 = ops::i32_load(vm, 0, l1173, 4u32)?;
                    'blk_268: {
                        if ops::i64_lt_u(l1178, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l1179 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l1173, l1178, host)?;
                            l1180 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l1181 = s_i32_0;
                            ops::i32_store8(vm, 0, l1181, 0u32, l1179)?;
                            ops::i32_store8(vm, 0, l1181, 1u32, l1180)?;
                            s_i32_0 = l1181;
                        } else {
                            l1182 = 0i32;
                            l1183 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l1184 = s_i32_0;
                            ops::i32_store8(vm, 0, l1184, 0u32, l1182)?;
                            ops::i32_store8(vm, 0, l1184, 1u32, l1183)?;
                            s_i32_0 = l1184;
                        }
                    }
                    l1185 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1185, 0u32)?;
                    'blk_269: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1185, 1u32)?;
                            l1186 = s_i32_0;
                            s_i32_0 = l1186;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l1187 = s_i32_0;
                    'blk_270: {
                        if ops::i32_eqz(l1187) != 0 {
                            l1188 = l1171;
                            l1189 = l1177;
                            s_i32_1 = ops::i32_load(vm, 0, l1188, 4u32)?;
                            'blk_271: {
                                if ops::i64_lt_u(l1189, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l1190 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l1188, l1189, host)?;
                                    l1191 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l1192 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1192, 0u32, l1190)?;
                                    ops::i32_store(vm, 0, l1192, 4u32, l1191)?;
                                    s_i32_0 = l1192;
                                } else {
                                    l1193 = 0i32;
                                    l1194 = 0i32;
                                    l1195 = 0i32;
                                    l1196 = 0i32;
                                    l1197 = 0i32;
                                    l1198 = 0i32;
                                    l1199 = 0i32;
                                    l1200 = 0i64;
                                    l1201 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1202 = s_i32_0;
                                    ops::i64_store(vm, 0, l1202, 0u32, l1200)?;
                                    ops::i64_store(vm, 0, l1202, 8u32, l1201)?;
                                    l1203 = l1202;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1204 = s_i32_0;
                                    ops::i32_store(vm, 0, l1204, 0u32, ops::i32_add(l1204, 16i32))?;
                                    ops::i32_store(vm, 0, l1204, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1204, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1204, 12u32, 1i32)?;
                                    l1205 = l1204;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1206 = s_i32_0;
                                    ops::i32_store(vm, 0, l1206, 0u32, ops::i32_add(l1206, 16i32))?;
                                    ops::i32_store(vm, 0, l1206, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1206, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1206, 12u32, 1i32)?;
                                    l1207 = l1206;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1208 = s_i32_0;
                                    ops::i32_store(vm, 0, l1208, 0u32, ops::i32_add(l1208, 16i32))?;
                                    ops::i32_store(vm, 0, l1208, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1208, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1208, 12u32, 1i32)?;
                                    l1209 = l1208;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1210 = s_i32_0;
                                    ops::i32_store(vm, 0, l1210, 0u32, ops::i32_add(l1210, 16i32))?;
                                    ops::i32_store(vm, 0, l1210, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1210, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1210, 12u32, 1i32)?;
                                    l1211 = l1210;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1212 = s_i32_0;
                                    ops::i32_store(vm, 0, l1212, 0u32, ops::i32_add(l1212, 16i32))?;
                                    ops::i32_store(vm, 0, l1212, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1212, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1212, 12u32, 1i32)?;
                                    l1213 = l1212;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1214 = s_i32_0;
                                    ops::i32_store(vm, 0, l1214, 0u32, ops::i32_add(l1214, 16i32))?;
                                    ops::i32_store(vm, 0, l1214, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1214, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1214, 12u32, 1i32)?;
                                    l1215 = l1214;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1216 = s_i32_0;
                                    ops::i32_store(vm, 0, l1216, 0u32, ops::i32_add(l1216, 16i32))?;
                                    ops::i32_store(vm, 0, l1216, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1216, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1216, 12u32, 1i32)?;
                                    l1217 = l1216;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1218 = s_i32_0;
                                    ops::i32_store(vm, 0, l1218, 0u32, ops::i32_add(l1218, 16i32))?;
                                    ops::i32_store(vm, 0, l1218, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1218, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1218, 12u32, 1i32)?;
                                    l1219 = l1218;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                    l1220 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1220, 0u32, l1194)?;
                                    ops::i32_store8(vm, 0, l1220, 1u32, l1195)?;
                                    ops::i32_store8(vm, 0, l1220, 2u32, l1196)?;
                                    ops::i32_store8(vm, 0, l1220, 3u32, l1197)?;
                                    ops::i32_store8(vm, 0, l1220, 4u32, l1198)?;
                                    ops::i32_store8(vm, 0, l1220, 5u32, l1199)?;
                                    ops::i32_store(vm, 0, l1220, 8u32, l1203)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l1220, 12u32, l1205)?;
                                    ops::i32_store(vm, 0, l1220, 16u32, l1207)?;
                                    ops::i32_store(vm, 0, l1220, 20u32, l1209)?;
                                    ops::i32_store(vm, 0, l1220, 24u32, l1211)?;
                                    ops::i32_store(vm, 0, l1220, 28u32, l1213)?;
                                    ops::i32_store(vm, 0, l1220, 32u32, l1215)?;
                                    ops::i32_store(vm, 0, l1220, 36u32, l1217)?;
                                    ops::i32_store(vm, 0, l1220, 40u32, l1219)?;
                                    l1221 = l1220;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l1222 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1222, 0u32, l1193)?;
                                    ops::i32_store(vm, 0, l1222, 4u32, l1221)?;
                                    s_i32_0 = l1222;
                                }
                            }
                            l1223 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1223, 0u32)?;
                            'blk_272: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l1223, 4u32)?;
                                    l1224 = s_i32_0;
                                    s_i32_0 = l1224;
                                } else {
                                    break 'blk_266;
                                }
                            }
                            l1225 = s_i32_0;
                            l1226 = 1i32;
                            l1227 = 0i64;
                            'blk_273: {
                                'blk_274: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l1227, l1172)) != 0 {
                                        break 'blk_273;
                                    }
                                    'blk_275: {
                                        if ops::i64_ne(l1227, l1177) != 0 {
                                            l1228 = l1227;
                                            s_i32_1 = ops::i32_load(vm, 0, l1173, 4u32)?;
                                            'blk_276: {
                                                if ops::i64_lt_u(l1228, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l1229 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l1173, l1228, host)?;
                                                    l1230 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1231 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1231, 0u32, l1229)?;
                                                    ops::i32_store8(vm, 0, l1231, 1u32, l1230)?;
                                                    s_i32_0 = l1231;
                                                } else {
                                                    l1232 = 0i32;
                                                    l1233 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1234 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1234, 0u32, l1232)?;
                                                    ops::i32_store8(vm, 0, l1234, 1u32, l1233)?;
                                                    s_i32_0 = l1234;
                                                }
                                            }
                                            l1235 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1235, 0u32)?;
                                            'blk_277: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1235, 1u32)?;
                                                    l1236 = s_i32_0;
                                                    s_i32_0 = l1236;
                                                } else {
                                                    s_i32_0 = 1i32;
                                                }
                                            }
                                            l1237 = s_i32_0;
                                            'blk_278: {
                                                if ops::i32_eqz(l1237) != 0 {
                                                    l1238 = l1171;
                                                    l1239 = l1227;
                                                    s_i32_1 = ops::i32_load(vm, 0, l1238, 4u32)?;
                                                    'blk_279: {
                                                        if ops::i64_lt_u(l1239, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l1240 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l1238, l1239, host)?;
                                                            l1241 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                            l1242 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1242, 0u32, l1240)?;
                                                            ops::i32_store(vm, 0, l1242, 4u32, l1241)?;
                                                            s_i32_0 = l1242;
                                                        } else {
                                                            l1243 = 0i32;
                                                            l1244 = 0i32;
                                                            l1245 = 0i32;
                                                            l1246 = 0i32;
                                                            l1247 = 0i32;
                                                            l1248 = 0i32;
                                                            l1249 = 0i32;
                                                            l1250 = 0i64;
                                                            l1251 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l1252 = s_i32_0;
                                                            ops::i64_store(vm, 0, l1252, 0u32, l1250)?;
                                                            ops::i64_store(vm, 0, l1252, 8u32, l1251)?;
                                                            l1253 = l1252;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l1254 = s_i32_0;
                                                            ops::i32_store(vm, 0, l1254, 0u32, ops::i32_add(l1254, 16i32))?;
                                                            ops::i32_store(vm, 0, l1254, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1254, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1254, 12u32, 1i32)?;
                                                            l1255 = l1254;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l1256 = s_i32_0;
                                                            ops::i32_store(vm, 0, l1256, 0u32, ops::i32_add(l1256, 16i32))?;
                                                            ops::i32_store(vm, 0, l1256, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1256, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1256, 12u32, 1i32)?;
                                                            l1257 = l1256;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l1258 = s_i32_0;
                                                            ops::i32_store(vm, 0, l1258, 0u32, ops::i32_add(l1258, 16i32))?;
                                                            ops::i32_store(vm, 0, l1258, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1258, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1258, 12u32, 1i32)?;
                                                            l1259 = l1258;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l1260 = s_i32_0;
                                                            ops::i32_store(vm, 0, l1260, 0u32, ops::i32_add(l1260, 16i32))?;
                                                            ops::i32_store(vm, 0, l1260, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1260, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1260, 12u32, 1i32)?;
                                                            l1261 = l1260;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l1262 = s_i32_0;
                                                            ops::i32_store(vm, 0, l1262, 0u32, ops::i32_add(l1262, 16i32))?;
                                                            ops::i32_store(vm, 0, l1262, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1262, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1262, 12u32, 1i32)?;
                                                            l1263 = l1262;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l1264 = s_i32_0;
                                                            ops::i32_store(vm, 0, l1264, 0u32, ops::i32_add(l1264, 16i32))?;
                                                            ops::i32_store(vm, 0, l1264, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1264, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1264, 12u32, 1i32)?;
                                                            l1265 = l1264;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l1266 = s_i32_0;
                                                            ops::i32_store(vm, 0, l1266, 0u32, ops::i32_add(l1266, 16i32))?;
                                                            ops::i32_store(vm, 0, l1266, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1266, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1266, 12u32, 1i32)?;
                                                            l1267 = l1266;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l1268 = s_i32_0;
                                                            ops::i32_store(vm, 0, l1268, 0u32, ops::i32_add(l1268, 16i32))?;
                                                            ops::i32_store(vm, 0, l1268, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1268, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l1268, 12u32, 1i32)?;
                                                            l1269 = l1268;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                            l1270 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1270, 0u32, l1244)?;
                                                            ops::i32_store8(vm, 0, l1270, 1u32, l1245)?;
                                                            ops::i32_store8(vm, 0, l1270, 2u32, l1246)?;
                                                            ops::i32_store8(vm, 0, l1270, 3u32, l1247)?;
                                                            ops::i32_store8(vm, 0, l1270, 4u32, l1248)?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store8(vm, 0, l1270, 5u32, l1249)?;
                                                            ops::i32_store(vm, 0, l1270, 8u32, l1253)?;
                                                            ops::i32_store(vm, 0, l1270, 12u32, l1255)?;
                                                            ops::i32_store(vm, 0, l1270, 16u32, l1257)?;
                                                            ops::i32_store(vm, 0, l1270, 20u32, l1259)?;
                                                            ops::i32_store(vm, 0, l1270, 24u32, l1261)?;
                                                            ops::i32_store(vm, 0, l1270, 28u32, l1263)?;
                                                            ops::i32_store(vm, 0, l1270, 32u32, l1265)?;
                                                            ops::i32_store(vm, 0, l1270, 36u32, l1267)?;
                                                            ops::i32_store(vm, 0, l1270, 40u32, l1269)?;
                                                            l1271 = l1270;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                            l1272 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1272, 0u32, l1243)?;
                                                            ops::i32_store(vm, 0, l1272, 4u32, l1271)?;
                                                            s_i32_0 = l1272;
                                                        }
                                                    }
                                                    l1273 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1273, 0u32)?;
                                                    'blk_280: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l1273, 4u32)?;
                                                            l1274 = s_i32_0;
                                                            s_i32_0 = l1274;
                                                        } else {
                                                            break 'blk_273;
                                                        }
                                                    }
                                                    l1275 = s_i32_0;
                                                    l1276 = 0i32;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1225, 0u32)?;
                                                    'blk_281: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1275, 0u32)?;
                                                            'blk_282: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l1225, 12u32)?;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l1275, 12u32)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 41usize, s_i32_0, s_i32_1, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_283: {
                                                        if s_i32_0 != 0 {
                                                            l1276 = 1i32;
                                                        } else {
                                                        }
                                                    }
                                                    'blk_284: {
                                                        if ops::i32_eqz(l1276) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l1225, 20u32)?;
                                                            s_i32_1 = ops::i32_load(vm, 0, l1275, 12u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_285: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1225, 0u32)?;
                                                            'blk_286: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1275, 0u32)?;
                                                                    'blk_287: {
                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_1 = ops::i32_load(vm, 0, l1275, 12u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l1171, s_i32_1, host)?;
                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            'blk_288: {
                                                                if s_i32_0 != 0 {
                                                                    l1276 = 1i32;
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                    'blk_289: {
                                                        if ops::i32_eqz(l1276) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l1225, 32u32)?;
                                                            l1277 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l1277, 0u32)?;
                                                            l1278 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l1277, 4u32)?;
                                                            l1279 = s_i32_0;
                                                            l1280 = 0i32;
                                                            'blk_290: {
                                                                'blk_291: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_ge_u(l1280, l1279) != 0 {
                                                                        break 'blk_290;
                                                                    }
                                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1278, ops::i32_mul(l1280, 4i32)), 0u32)?;
                                                                    l1281 = s_i32_0;
                                                                    'blk_292: {
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l1225, l1281, host)?;
                                                                        'blk_293: {
                                                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l1275, l1281, host)?;
                                                                            } else {
                                                                                s_i32_0 = 0i32;
                                                                            }
                                                                        }
                                                                        'blk_294: {
                                                                            if s_i32_0 != 0 {
                                                                                l1276 = 1i32;
                                                                                break 'blk_290;
                                                                            } else {
                                                                            }
                                                                        }
                                                                    }
                                                                    l1280 = ops::i32_add(l1280, 1i32);
                                                                    continue 'blk_291;
                                                                    break 'blk_291;
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                    'blk_295: {
                                                        if l1276 != 0 {
                                                            l1226 = 0i32;
                                                            break 'blk_273;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    l1227 = ops::i64_add(l1227, 1i64);
                                    continue 'blk_274;
                                    break 'blk_274;
                                }
                            }
                            'blk_296: {
                                if l1226 != 0 {
                                    l1176 = l1177;
                                    break 'blk_266;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l1177 = ops::i64_add(l1177, 1i64);
                    continue 'blk_267;
                    break 'blk_267;
                }
            }
            'blk_297: {
                if ops::i64_eq(l1176, -1i64) != 0 {
                    l1282 = 0i64;
                    'blk_298: {
                        'blk_299: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l1282, l1172)) != 0 {
                                break 'blk_298;
                            }
                            l1283 = l1282;
                            s_i32_1 = ops::i32_load(vm, 0, l1173, 4u32)?;
                            'blk_300: {
                                if ops::i64_lt_u(l1283, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l1284 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l1173, l1283, host)?;
                                    l1285 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l1286 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1286, 0u32, l1284)?;
                                    ops::i32_store8(vm, 0, l1286, 1u32, l1285)?;
                                    s_i32_0 = l1286;
                                } else {
                                    l1287 = 0i32;
                                    l1288 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l1289 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1289, 0u32, l1287)?;
                                    ops::i32_store8(vm, 0, l1289, 1u32, l1288)?;
                                    s_i32_0 = l1289;
                                }
                            }
                            l1290 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1290, 0u32)?;
                            'blk_301: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1290, 1u32)?;
                                    l1291 = s_i32_0;
                                    s_i32_0 = l1291;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l1292 = s_i32_0;
                            'blk_302: {
                                if ops::i32_eqz(l1292) != 0 {
                                    l1293 = l1171;
                                    l1294 = l1282;
                                    s_i32_1 = ops::i32_load(vm, 0, l1293, 4u32)?;
                                    'blk_303: {
                                        if ops::i64_lt_u(l1294, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1295 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l1293, l1294, host)?;
                                            l1296 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1297 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1297, 0u32, l1295)?;
                                            ops::i32_store(vm, 0, l1297, 4u32, l1296)?;
                                            s_i32_0 = l1297;
                                        } else {
                                            l1298 = 0i32;
                                            l1299 = 0i32;
                                            l1300 = 0i32;
                                            l1301 = 0i32;
                                            l1302 = 0i32;
                                            l1303 = 0i32;
                                            l1304 = 0i32;
                                            l1305 = 0i64;
                                            l1306 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1307 = s_i32_0;
                                            ops::i64_store(vm, 0, l1307, 0u32, l1305)?;
                                            ops::i64_store(vm, 0, l1307, 8u32, l1306)?;
                                            l1308 = l1307;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1309 = s_i32_0;
                                            ops::i32_store(vm, 0, l1309, 0u32, ops::i32_add(l1309, 16i32))?;
                                            ops::i32_store(vm, 0, l1309, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1309, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1309, 12u32, 1i32)?;
                                            l1310 = l1309;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1311 = s_i32_0;
                                            ops::i32_store(vm, 0, l1311, 0u32, ops::i32_add(l1311, 16i32))?;
                                            ops::i32_store(vm, 0, l1311, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1311, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1311, 12u32, 1i32)?;
                                            l1312 = l1311;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1313 = s_i32_0;
                                            ops::i32_store(vm, 0, l1313, 0u32, ops::i32_add(l1313, 16i32))?;
                                            ops::i32_store(vm, 0, l1313, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1313, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1313, 12u32, 1i32)?;
                                            l1314 = l1313;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1315 = s_i32_0;
                                            ops::i32_store(vm, 0, l1315, 0u32, ops::i32_add(l1315, 16i32))?;
                                            ops::i32_store(vm, 0, l1315, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1315, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1315, 12u32, 1i32)?;
                                            l1316 = l1315;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1317 = s_i32_0;
                                            ops::i32_store(vm, 0, l1317, 0u32, ops::i32_add(l1317, 16i32))?;
                                            ops::i32_store(vm, 0, l1317, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1317, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1317, 12u32, 1i32)?;
                                            l1318 = l1317;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1319 = s_i32_0;
                                            ops::i32_store(vm, 0, l1319, 0u32, ops::i32_add(l1319, 16i32))?;
                                            ops::i32_store(vm, 0, l1319, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1319, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1319, 12u32, 1i32)?;
                                            l1320 = l1319;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1321 = s_i32_0;
                                            ops::i32_store(vm, 0, l1321, 0u32, ops::i32_add(l1321, 16i32))?;
                                            ops::i32_store(vm, 0, l1321, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1321, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1321, 12u32, 1i32)?;
                                            l1322 = l1321;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1323 = s_i32_0;
                                            ops::i32_store(vm, 0, l1323, 0u32, ops::i32_add(l1323, 16i32))?;
                                            ops::i32_store(vm, 0, l1323, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1323, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1323, 12u32, 1i32)?;
                                            l1324 = l1323;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                            l1325 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1325, 0u32, l1299)?;
                                            ops::i32_store8(vm, 0, l1325, 1u32, l1300)?;
                                            ops::i32_store8(vm, 0, l1325, 2u32, l1301)?;
                                            ops::i32_store8(vm, 0, l1325, 3u32, l1302)?;
                                            ops::i32_store8(vm, 0, l1325, 4u32, l1303)?;
                                            ops::i32_store8(vm, 0, l1325, 5u32, l1304)?;
                                            ops::i32_store(vm, 0, l1325, 8u32, l1308)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l1325, 12u32, l1310)?;
                                            ops::i32_store(vm, 0, l1325, 16u32, l1312)?;
                                            ops::i32_store(vm, 0, l1325, 20u32, l1314)?;
                                            ops::i32_store(vm, 0, l1325, 24u32, l1316)?;
                                            ops::i32_store(vm, 0, l1325, 28u32, l1318)?;
                                            ops::i32_store(vm, 0, l1325, 32u32, l1320)?;
                                            ops::i32_store(vm, 0, l1325, 36u32, l1322)?;
                                            ops::i32_store(vm, 0, l1325, 40u32, l1324)?;
                                            l1326 = l1325;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1327 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1327, 0u32, l1298)?;
                                            ops::i32_store(vm, 0, l1327, 4u32, l1326)?;
                                            s_i32_0 = l1327;
                                        }
                                    }
                                    l1328 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1328, 0u32)?;
                                    'blk_304: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1328, 4u32)?;
                                            l1329 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1329, 0u32)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l1330 = s_i32_0;
                                    'blk_305: {
                                        if l1330 != 0 {
                                            l1176 = l1282;
                                            break 'blk_298;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l1282 = ops::i64_add(l1282, 1i64);
                            continue 'blk_299;
                            break 'blk_299;
                        }
                    }
                    'blk_306: {
                        if ops::i64_eq(l1176, -1i64) != 0 {
                            l1331 = 0i64;
                            'blk_307: {
                                'blk_308: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l1331, l1172)) != 0 {
                                        break 'blk_307;
                                    }
                                    l1332 = l1331;
                                    s_i32_1 = ops::i32_load(vm, 0, l1173, 4u32)?;
                                    'blk_309: {
                                        if ops::i64_lt_u(l1332, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1333 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l1173, l1332, host)?;
                                            l1334 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1335 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1335, 0u32, l1333)?;
                                            ops::i32_store8(vm, 0, l1335, 1u32, l1334)?;
                                            s_i32_0 = l1335;
                                        } else {
                                            l1336 = 0i32;
                                            l1337 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1338 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1338, 0u32, l1336)?;
                                            ops::i32_store8(vm, 0, l1338, 1u32, l1337)?;
                                            s_i32_0 = l1338;
                                        }
                                    }
                                    l1339 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1339, 0u32)?;
                                    'blk_310: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1339, 1u32)?;
                                            l1340 = s_i32_0;
                                            s_i32_0 = l1340;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l1341 = s_i32_0;
                                    'blk_311: {
                                        if ops::i32_eqz(l1341) != 0 {
                                            l1176 = l1331;
                                            break 'blk_307;
                                        } else {
                                        }
                                    }
                                    l1331 = ops::i64_add(l1331, 1i64);
                                    continue 'blk_308;
                                    break 'blk_308;
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            'blk_312: {
                if ops::i64_eq(l1176, -1i64) != 0 {
                    break 'blk_264;
                } else {
                }
            }
            l1342 = l1176;
            l1343 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l1173, 4u32)?;
            'blk_313: {
                if ops::i64_lt_u(l1342, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 30usize, l1173, l1342, l1343, host)?;
                    l1344 = 1i32;
                    l1345 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l1346 = s_i32_0;
                    ops::i32_store8(vm, 0, l1346, 0u32, l1344)?;
                    ops::i32_store8(vm, 0, l1346, 1u32, l1345)?;
                    s_i32_0 = l1346;
                } else {
                    l1347 = 0i32;
                    l1348 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l1349 = s_i32_0;
                    ops::i32_store8(vm, 0, l1349, 0u32, l1347)?;
                    ops::i32_store8(vm, 0, l1349, 1u32, l1348)?;
                    s_i32_0 = l1349;
                }
            }
            l1350 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l1350, 0u32)?;
            'blk_314: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1350, 1u32)?;
                    l1351 = s_i32_0;
                }
            }
            l1352 = l1171;
            l1353 = l1176;
            s_i32_1 = ops::i32_load(vm, 0, l1352, 4u32)?;
            'blk_315: {
                if ops::i64_lt_u(l1353, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l1354 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l1352, l1353, host)?;
                    l1355 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l1356 = s_i32_0;
                    ops::i32_store8(vm, 0, l1356, 0u32, l1354)?;
                    ops::i32_store(vm, 0, l1356, 4u32, l1355)?;
                    s_i32_0 = l1356;
                } else {
                    l1357 = 0i32;
                    l1358 = 0i32;
                    l1359 = 0i32;
                    l1360 = 0i32;
                    l1361 = 0i32;
                    l1362 = 0i32;
                    l1363 = 0i32;
                    l1364 = 0i64;
                    l1365 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1366 = s_i32_0;
                    ops::i64_store(vm, 0, l1366, 0u32, l1364)?;
                    ops::i64_store(vm, 0, l1366, 8u32, l1365)?;
                    l1367 = l1366;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1368 = s_i32_0;
                    ops::i32_store(vm, 0, l1368, 0u32, ops::i32_add(l1368, 16i32))?;
                    ops::i32_store(vm, 0, l1368, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1368, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1368, 12u32, 1i32)?;
                    l1369 = l1368;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1370 = s_i32_0;
                    ops::i32_store(vm, 0, l1370, 0u32, ops::i32_add(l1370, 16i32))?;
                    ops::i32_store(vm, 0, l1370, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1370, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1370, 12u32, 1i32)?;
                    l1371 = l1370;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1372 = s_i32_0;
                    ops::i32_store(vm, 0, l1372, 0u32, ops::i32_add(l1372, 16i32))?;
                    ops::i32_store(vm, 0, l1372, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1372, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1372, 12u32, 1i32)?;
                    l1373 = l1372;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1374 = s_i32_0;
                    ops::i32_store(vm, 0, l1374, 0u32, ops::i32_add(l1374, 16i32))?;
                    ops::i32_store(vm, 0, l1374, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1374, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1374, 12u32, 1i32)?;
                    l1375 = l1374;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1376 = s_i32_0;
                    ops::i32_store(vm, 0, l1376, 0u32, ops::i32_add(l1376, 16i32))?;
                    ops::i32_store(vm, 0, l1376, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1376, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1376, 12u32, 1i32)?;
                    l1377 = l1376;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1378 = s_i32_0;
                    ops::i32_store(vm, 0, l1378, 0u32, ops::i32_add(l1378, 16i32))?;
                    ops::i32_store(vm, 0, l1378, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1378, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1378, 12u32, 1i32)?;
                    l1379 = l1378;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1380 = s_i32_0;
                    ops::i32_store(vm, 0, l1380, 0u32, ops::i32_add(l1380, 16i32))?;
                    ops::i32_store(vm, 0, l1380, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1380, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1380, 12u32, 1i32)?;
                    l1381 = l1380;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1382 = s_i32_0;
                    ops::i32_store(vm, 0, l1382, 0u32, ops::i32_add(l1382, 16i32))?;
                    ops::i32_store(vm, 0, l1382, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1382, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1382, 12u32, 1i32)?;
                    l1383 = l1382;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l1384 = s_i32_0;
                    ops::i32_store8(vm, 0, l1384, 0u32, l1358)?;
                    ops::i32_store8(vm, 0, l1384, 1u32, l1359)?;
                    ops::i32_store8(vm, 0, l1384, 2u32, l1360)?;
                    ops::i32_store8(vm, 0, l1384, 3u32, l1361)?;
                    ops::i32_store8(vm, 0, l1384, 4u32, l1362)?;
                    ops::i32_store8(vm, 0, l1384, 5u32, l1363)?;
                    ops::i32_store(vm, 0, l1384, 8u32, l1367)?;
                    ops::i32_store(vm, 0, l1384, 12u32, l1369)?;
                    ops::i32_store(vm, 0, l1384, 16u32, l1371)?;
                    ops::i32_store(vm, 0, l1384, 20u32, l1373)?;
                    ops::i32_store(vm, 0, l1384, 24u32, l1375)?;
                    ops::i32_store(vm, 0, l1384, 28u32, l1377)?;
                    ops::i32_store(vm, 0, l1384, 32u32, l1379)?;
                    ops::i32_store(vm, 0, l1384, 36u32, l1381)?;
                    ops::i32_store(vm, 0, l1384, 40u32, l1383)?;
                    l1385 = l1384;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l1386 = s_i32_0;
                    ops::i32_store8(vm, 0, l1386, 0u32, l1357)?;
                    ops::i32_store(vm, 0, l1386, 4u32, l1385)?;
                    s_i32_0 = l1386;
                }
            }
            l1387 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l1387, 0u32)?;
            'blk_316: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l1387, 4u32)?;
                    l1388 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l1388, 40u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 43usize, l1174, s_i32_1, host)?;
                } else {
                }
            }
            l1175 = ops::i64_add(l1175, 1i64);
            continue 'blk_265;
            break 'blk_265;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 43usize, l1174, l1, host)?;
    l1389 = l10;
    l1390 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l1174, host)?;
    l1391 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l1392 = s_i32_0;
    ops::i32_store(vm, 0, l1392, 0u32, l1389)?;
    ops::i32_store8(vm, 0, l1392, 4u32, l1390)?;
    ops::i32_store(vm, 0, l1392, 8u32, l1391)?;
    l1393 = l1392;
    return Ok(l1393);
    }

    #[inline(never)]
    pub fn f_98ad1027b6cf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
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
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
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
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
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
    let mut l88: i64 = 0i64;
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
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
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
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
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
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l3 = s_i32_0;
    l4 = 1116692i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l6, host)?;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
                l12 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                'blk_4: {
                    if ops::i32_ne(l12, s_i32_1) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l13 = 0i32;
                        l14 = 0i32;
                        l15 = 0i32;
                        l16 = 0i64;
                        'blk_6: {
                            'blk_7: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l16, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_6;
                                }
                                l17 = l16;
                                s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                                'blk_8: {
                                    if ops::i64_lt_u(l17, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l18 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l3, l17, host)?;
                                        l19 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l20 = s_i32_0;
                                        ops::i32_store8(vm, 0, l20, 0u32, l18)?;
                                        ops::i32_store(vm, 0, l20, 4u32, l19)?;
                                        s_i32_0 = l20;
                                    } else {
                                        l21 = 0i32;
                                        l22 = 0i64;
                                        l23 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l24 = s_i32_0;
                                        ops::i64_store(vm, 0, l24, 0u32, l22)?;
                                        ops::i64_store(vm, 0, l24, 8u32, l23)?;
                                        l25 = l24;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l26 = s_i32_0;
                                        ops::i32_store8(vm, 0, l26, 0u32, l21)?;
                                        ops::i32_store(vm, 0, l26, 4u32, l25)?;
                                        s_i32_0 = l26;
                                    }
                                }
                                l27 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                                'blk_9: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                        l28 = s_i32_0;
                                        s_i32_0 = l28;
                                    } else {
                                        break 'blk_6;
                                    }
                                }
                                l29 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l29, host)?;
                                l30 = s_i32_0;
                                'blk_10: {
                                    if ops::i32_eq(l30, l12) != 0 {
                                        l13 = 1i32;
                                    } else {
                                    }
                                }
                                'blk_11: {
                                    if ops::i32_eq(l30, 2535i32) != 0 {
                                        l14 = 1i32;
                                    } else {
                                    }
                                }
                                'blk_12: {
                                    if ops::i32_eq(l30, 2536i32) != 0 {
                                        l15 = 1i32;
                                    } else {
                                    }
                                }
                                l16 = ops::i64_add(l16, 1i64);
                                continue 'blk_7;
                                break 'blk_7;
                            }
                        }
                        'blk_13: {
                            if ops::i32_eqz(l13) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l11, host)?;
                            } else {
                            }
                        }
                        'blk_14: {
                            if ops::i32_eq(l12, 2535i32) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = ops::i32_eq(l12, 2536i32);
                            }
                        }
                        'blk_15: {
                            if s_i32_0 != 0 {
                                'blk_16: {
                                    if ops::i32_eqz(l14) != 0 {
                                        s_i32_0 = ops::i32_ne(l12, 2535i32);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_17: {
                                    if s_i32_0 != 0 {
                                        l31 = 1116647i64;
                                        l32 = 0i64;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l33 = s_i32_1;
                                        ops::i64_store(vm, 0, l33, 0u32, l31)?;
                                        ops::i64_store(vm, 0, l33, 8u32, l32)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l33, host)?;
                                    } else {
                                    }
                                }
                                'blk_18: {
                                    if ops::i32_eqz(l15) != 0 {
                                        s_i32_0 = ops::i32_ne(l12, 2536i32);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_19: {
                                    if s_i32_0 != 0 {
                                        l34 = 1116648i64;
                                        l35 = 0i64;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l36 = s_i32_1;
                                        ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                        ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l36, host)?;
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
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l3, host)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 512i64), host)?;
    l38 = s_i32_0;
    l39 = 1114671i64;
    l40 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_1;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l41, host)?;
    l42 = 1114387i64;
    l43 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l44 = s_i32_1;
    ops::i64_store(vm, 0, l44, 0u32, l42)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l44, host)?;
    l45 = 1114387i64;
    l46 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l47 = s_i32_1;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l47, host)?;
    l48 = 1114723i64;
    l49 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l50 = s_i32_0;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    l51 = l50;
    l52 = 1114683i64;
    l53 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l54 = s_i32_0;
    ops::i64_store(vm, 0, l54, 0u32, l52)?;
    ops::i64_store(vm, 0, l54, 8u32, l53)?;
    l55 = l54;
    l56 = 1114726i64;
    l57 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l58 = s_i32_0;
    ops::i64_store(vm, 0, l58, 0u32, l56)?;
    ops::i64_store(vm, 0, l58, 8u32, l57)?;
    l59 = l58;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l60, 16u32, l51)?;
    ops::i32_store(vm, 0, l60, 20u32, l55)?;
    ops::i32_store(vm, 0, l60, 24u32, l59)?;
    l61 = l60;
    l62 = l37;
    s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
    l64 = s_i32_0;
    l65 = 0i32;
    'blk_20: {
        'blk_21: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l65, l64) != 0 {
                break 'blk_20;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l63, ops::i32_mul(l65, 4i32)), 0u32)?;
            l66 = s_i32_0;
            'blk_22: {
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
                l67 = s_i32_0;
                l68 = l61;
                s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
                l69 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                l70 = s_i32_0;
                l71 = 0i32;
                'blk_23: {
                    'blk_24: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l71, l70) != 0 {
                            break 'blk_23;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l69, ops::i32_mul(l71, 4i32)), 0u32)?;
                        l72 = s_i32_0;
                        'blk_25: {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l2, l66, l72, host)?;
                            l73 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l73, 4u32)?;
                            'blk_26: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l74 = l2;
                                    l75 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l73, 12u32)?;
                                    l76 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l77 = s_i32_0;
                                    ops::i32_store(vm, 0, l77, 0u32, l74)?;
                                    ops::i32_store8(vm, 0, l77, 4u32, l75)?;
                                    ops::i32_store(vm, 0, l77, 8u32, l76)?;
                                    l78 = l77;
                                    return Ok(l78);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l73, 8u32)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
                            l80 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
                            l81 = s_i32_0;
                            l82 = 0i32;
                            'blk_27: {
                                'blk_28: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l82, l81) != 0 {
                                        break 'blk_27;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l80, ops::i32_mul(l82, 4i32)), 0u32)?;
                                    l83 = s_i32_0;
                                    'blk_29: {
                                        s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                        l84 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l84, host)?;
                                        'blk_30: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_29;
                                            } else {
                                            }
                                        }
                                        l85 = 1114758i64;
                                        l86 = 0i64;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l87 = s_i32_2;
                                        ops::i64_store(vm, 0, l87, 0u32, l85)?;
                                        ops::i64_store(vm, 0, l87, 8u32, l86)?;
                                        s_i32_4 = ops::i32_load(vm, 0, l83, 0u32)?;
                                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_4, host)?;
                                        l88 = 1114112i64;
                                        l89 = 0i64;
                                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l90 = s_i32_6;
                                        ops::i64_store(vm, 0, l90, 0u32, l88)?;
                                        ops::i64_store(vm, 0, l90, 8u32, l89)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l2, 1i32, l87, 1i32, s_i32_4, 0i32, l90, host)?;
                                        l91 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                                        l2 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l91, 4u32)?;
                                        'blk_31: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l92 = l2;
                                                l93 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l91, 12u32)?;
                                                l94 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l95 = s_i32_0;
                                                ops::i32_store(vm, 0, l95, 0u32, l92)?;
                                                ops::i32_store8(vm, 0, l95, 4u32, l93)?;
                                                ops::i32_store(vm, 0, l95, 8u32, l94)?;
                                                l96 = l95;
                                                return Ok(l96);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l91, 8u32)?;
                                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                        'blk_32: {
                                            if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                break 'blk_29;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l2, l84, host)?;
                                        l97 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
                                        l2 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
                                        'blk_33: {
                                            if s_i32_0 != 0 {
                                                l98 = l2;
                                                l99 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                                                l100 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l101 = s_i32_0;
                                                ops::i32_store(vm, 0, l101, 0u32, l98)?;
                                                ops::i32_store8(vm, 0, l101, 4u32, l99)?;
                                                ops::i32_store(vm, 0, l101, 8u32, l100)?;
                                                l102 = l101;
                                                return Ok(l102);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 1i32, host)?;
                                        'blk_34: {
                                            if s_i32_0 != 0 {
                                                break 'blk_29;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                                        l103 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l103, host)?;
                                        'blk_35: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l103, host)?;
                                            }
                                        }
                                        'blk_36: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_29;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l103, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 2i64), host)?;
                                        l104 = s_i32_0;
                                        l105 = 1114112i64;
                                        l106 = 0i64;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l107 = s_i32_2;
                                        ops::i64_store(vm, 0, l107, 0u32, l105)?;
                                        ops::i64_store(vm, 0, l107, 8u32, l106)?;
                                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l103, 0i64, l107, host)?;
                                        l108 = 1116039i64;
                                        l109 = 0i64;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l110 = s_i32_1;
                                        ops::i64_store(vm, 0, l110, 0u32, l108)?;
                                        ops::i64_store(vm, 0, l110, 8u32, l109)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, l110, host)?;
                                        'blk_37: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l111 = 1116039i64;
                                                l112 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l113 = s_i32_1;
                                                ops::i64_store(vm, 0, l113, 0u32, l111)?;
                                                ops::i64_store(vm, 0, l113, 8u32, l112)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l104, l113, host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l104, l103, host)?;
                                                l114 = 1116040i64;
                                                l115 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l116 = s_i32_1;
                                                ops::i64_store(vm, 0, l116, 0u32, l114)?;
                                                ops::i64_store(vm, 0, l116, 8u32, l115)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l104, l116, host)?;
                                            } else {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l104, l103, host)?;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l104, host)?;
                                        l117 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l91, 8u32)?;
                                        l118 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l118, 0u32)?;
                                        l119 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l118, 4u32)?;
                                        l120 = s_i32_0;
                                        l121 = 0i32;
                                        'blk_38: {
                                            'blk_39: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l121, l120) != 0 {
                                                    break 'blk_38;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l119, ops::i32_mul(l121, 4i32)), 0u32)?;
                                                l122 = s_i32_0;
                                                'blk_40: {
                                                    s_i32_0 = ops::i32_load(vm, 0, l122, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                                    l123 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l125 = s_i32_0;
                                                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                                                    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                                                    l124 = l125;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l123, host)?;
                                                    'blk_41: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l2, l123, host)?;
                                                            l126 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l126, 0u32)?;
                                                            l2 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
                                                            'blk_42: {
                                                                if s_i32_0 != 0 {
                                                                    l127 = l2;
                                                                    l128 = 0i32;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l126, 8u32)?;
                                                                    l129 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l130 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l130, 0u32, l127)?;
                                                                    ops::i32_store8(vm, 0, l130, 4u32, l128)?;
                                                                    ops::i32_store(vm, 0, l130, 8u32, l129)?;
                                                                    l131 = l130;
                                                                    return Ok(l131);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 1i32, host)?;
                                                            'blk_43: {
                                                                if s_i32_0 != 0 {
                                                                    break 'blk_40;
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, l126, 8u32)?;
                                                            l124 = s_i32_0;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l122, 12u32)?;
                                                            l132 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                                            l133 = s_i32_0;
                                                            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                                                            ops::i32_store(vm, 0, l133, 4u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l133, 8u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l133, 16u32, l132)?;
                                                            l124 = l133;
                                                        }
                                                    }
                                                    l134 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
                                                    l135 = ops::i64_extend_i32_u(s_i32_0);
                                                    l136 = 0i64;
                                                    'blk_44: {
                                                        'blk_45: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_eqz(ops::i64_lt_u(l136, l135)) != 0 {
                                                                break 'blk_44;
                                                            }
                                                            l137 = l136;
                                                            s_i32_1 = ops::i32_load(vm, 0, l67, 4u32)?;
                                                            'blk_46: {
                                                                if ops::i64_lt_u(l137, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    l138 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l67, l137, host)?;
                                                                    l139 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l140 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l140, 0u32, l138)?;
                                                                    ops::i32_store(vm, 0, l140, 4u32, l139)?;
                                                                    s_i32_0 = l140;
                                                                } else {
                                                                    l141 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l142 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                                                                    ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                                                                    l143 = l142;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l144 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l144, 0u32, l141)?;
                                                                    ops::i32_store(vm, 0, l144, 4u32, l143)?;
                                                                    s_i32_0 = l144;
                                                                }
                                                            }
                                                            l145 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l145, 0u32)?;
                                                            'blk_47: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l145, 4u32)?;
                                                                    l146 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l146, l124, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            l147 = s_i32_0;
                                                            'blk_48: {
                                                                if l147 != 0 {
                                                                    l134 = 1i32;
                                                                    break 'blk_44;
                                                                } else {
                                                                }
                                                            }
                                                            l136 = ops::i64_add(l136, 1i64);
                                                            continue 'blk_45;
                                                            break 'blk_45;
                                                        }
                                                    }
                                                    'blk_49: {
                                                        if l134 != 0 {
                                                            break 'blk_40;
                                                        } else {
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l67, l124, host)?;
                                                    l148 = 1114626i64;
                                                    l149 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l150 = s_i32_1;
                                                    ops::i64_store(vm, 0, l150, 0u32, l148)?;
                                                    ops::i64_store(vm, 0, l150, 8u32, l149)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l150, host)?;
                                                    l151 = 1114422i64;
                                                    l152 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l153 = s_i32_1;
                                                    ops::i64_store(vm, 0, l153, 0u32, l151)?;
                                                    ops::i64_store(vm, 0, l153, 8u32, l152)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l153, host)?;
                                                    l154 = 1114387i64;
                                                    l155 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l156 = s_i32_1;
                                                    ops::i64_store(vm, 0, l156, 0u32, l154)?;
                                                    ops::i64_store(vm, 0, l156, 8u32, l155)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l156, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l66, host)?;
                                                    l157 = l124;
                                                    s_i32_0 = ops::i32_load(vm, 0, l157, 0u32)?;
                                                    l158 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l157, 4u32)?;
                                                    l159 = s_i32_0;
                                                    l160 = 0i32;
                                                    'blk_50: {
                                                        'blk_51: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l160, l159) != 0 {
                                                                break 'blk_50;
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l158, ops::i32_mul(l160, 4i32)), 0u32)?;
                                                            l161 = s_i32_0;
                                                            'blk_52: {
                                                                l162 = 1114424i64;
                                                                l163 = 0i64;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                l164 = s_i32_1;
                                                                ops::i64_store(vm, 0, l164, 0u32, l162)?;
                                                                ops::i64_store(vm, 0, l164, 8u32, l163)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l164, host)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l161, host)?;
                                                            }
                                                            l160 = ops::i32_add(l160, 1i32);
                                                            continue 'blk_51;
                                                            break 'blk_51;
                                                        }
                                                    }
                                                    l165 = 1114423i64;
                                                    l166 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l167 = s_i32_1;
                                                    ops::i64_store(vm, 0, l167, 0u32, l165)?;
                                                    ops::i64_store(vm, 0, l167, 8u32, l166)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l167, host)?;
                                                    l168 = 1114424i64;
                                                    l169 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l170 = s_i32_1;
                                                    ops::i64_store(vm, 0, l170, 0u32, l168)?;
                                                    ops::i64_store(vm, 0, l170, 8u32, l169)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l170, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l38, l117, host)?;
                                                    l171 = 1114627i64;
                                                    l172 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l173 = s_i32_1;
                                                    ops::i64_store(vm, 0, l173, 0u32, l171)?;
                                                    ops::i64_store(vm, 0, l173, 8u32, l172)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l173, host)?;
                                                }
                                                l121 = ops::i32_add(l121, 1i32);
                                                continue 'blk_39;
                                                break 'blk_39;
                                            }
                                        }
                                    }
                                    l82 = ops::i32_add(l82, 1i32);
                                    continue 'blk_28;
                                    break 'blk_28;
                                }
                            }
                        }
                        l71 = ops::i32_add(l71, 1i32);
                        continue 'blk_24;
                        break 'blk_24;
                    }
                }
            }
            l65 = ops::i32_add(l65, 1i32);
            continue 'blk_21;
            break 'blk_21;
        }
    }
    l174 = 1114672i64;
    l175 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l176 = s_i32_1;
    ops::i64_store(vm, 0, l176, 0u32, l174)?;
    ops::i64_store(vm, 0, l176, 8u32, l175)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l38, l176, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l38, l1, host)?;
    l177 = l2;
    l178 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l38, host)?;
    l179 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l180 = s_i32_0;
    ops::i32_store(vm, 0, l180, 0u32, l177)?;
    ops::i32_store8(vm, 0, l180, 4u32, l178)?;
    ops::i32_store(vm, 0, l180, 8u32, l179)?;
    l181 = l180;
    return Ok(l181);
    }

    #[inline(never)]
    pub fn f_419c1a3b749d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 28i64, host)?;
    l1 = s_i32_0;
    l2 = 1116304i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l4, host)?;
    l5 = 1114428i64;
    l6 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_1;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l7, host)?;
    l8 = 1116315i64;
    l9 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_1;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l10, host)?;
    l11 = 1114630i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l13, host)?;
    l14 = 1114428i64;
    l15 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l16 = s_i32_1;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l16, host)?;
    l17 = 1116688i64;
    l18 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_1;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l19, host)?;
    l20 = 2228427i64;
    l21 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l22 = s_i32_1;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l22, host)?;
    l23 = 1114382i64;
    l24 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_1;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l25, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l26 = s_i32_1;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l26, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l26, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l26, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l26, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l26, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    l27 = 1114383i64;
    l28 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l29 = s_i32_1;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l29, host)?;
    l30 = 1116317i64;
    l31 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l32 = s_i32_1;
    ops::i64_store(vm, 0, l32, 0u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l32, host)?;
    l33 = 1116688i64;
    l34 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l35 = s_i32_1;
    ops::i64_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l35, host)?;
    l36 = 2228427i64;
    l37 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l38 = s_i32_1;
    ops::i64_store(vm, 0, l38, 0u32, l36)?;
    ops::i64_store(vm, 0, l38, 8u32, l37)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l38, host)?;
    l39 = 1114382i64;
    l40 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_1;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l41, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l42 = s_i32_1;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l42, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l42, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l42, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l42, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l42, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l42, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l42, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    l43 = 1114383i64;
    l44 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l45 = s_i32_1;
    ops::i64_store(vm, 0, l45, 0u32, l43)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l45, host)?;
    l46 = 1116323i64;
    l47 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l48 = s_i32_1;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l48, host)?;
    l49 = 1114367i64;
    l50 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l51 = s_i32_1;
    ops::i64_store(vm, 0, l51, 0u32, l49)?;
    ops::i64_store(vm, 0, l51, 8u32, l50)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l51, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l52 = 1114382i64;
            l53 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_1;
            ops::i64_store(vm, 0, l54, 0u32, l52)?;
            ops::i64_store(vm, 0, l54, 8u32, l53)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l54, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l55 = 1114367i64;
            l56 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_1;
            ops::i64_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l57, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l0, host)?;
    l58 = 1116314i64;
    l59 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l60 = s_i32_1;
    ops::i64_store(vm, 0, l60, 0u32, l58)?;
    ops::i64_store(vm, 0, l60, 8u32, l59)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l60, host)?;
    l61 = 1114428i64;
    l62 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l63 = s_i32_1;
    ops::i64_store(vm, 0, l63, 0u32, l61)?;
    ops::i64_store(vm, 0, l63, 8u32, l62)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l63, host)?;
    l64 = 1114382i64;
    l65 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l66 = s_i32_1;
    ops::i64_store(vm, 0, l66, 0u32, l64)?;
    ops::i64_store(vm, 0, l66, 8u32, l65)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l66, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l67 = s_i32_1;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    ops::i32_store(vm, 0, l67, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l67, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l67, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l67, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l67, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l67, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l67, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    l68 = 1114383i64;
    l69 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l70 = s_i32_1;
    ops::i64_store(vm, 0, l70, 0u32, l68)?;
    ops::i64_store(vm, 0, l70, 8u32, l69)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l70, host)?;
    l71 = 1116324i64;
    l72 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l73 = s_i32_1;
    ops::i64_store(vm, 0, l73, 0u32, l71)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l73, host)?;
    l74 = 1116316i64;
    l75 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l76 = s_i32_1;
    ops::i64_store(vm, 0, l76, 0u32, l74)?;
    ops::i64_store(vm, 0, l76, 8u32, l75)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l76, host)?;
    l77 = 1116305i64;
    l78 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l79 = s_i32_1;
    ops::i64_store(vm, 0, l79, 0u32, l77)?;
    ops::i64_store(vm, 0, l79, 8u32, l78)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l79, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l80 = s_i32_0;
    return Ok(l80);
    }

    #[inline(never)]
    pub fn f_a71492e901e5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_a71492e901e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a71492e901e5_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_04531d293696_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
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
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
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
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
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
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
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
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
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
    let mut l220: i64 = 0i64;
    let mut l221: i64 = 0i64;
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
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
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
    let mut l332: i64 = 0i64;
    let mut l333: i64 = 0i64;
    let mut l334: i64 = 0i64;
    let mut l335: i32 = 0i32;
    let mut l336: i64 = 0i64;
    let mut l337: i64 = 0i64;
    let mut l338: i32 = 0i32;
    let mut l339: i64 = 0i64;
    let mut l340: i64 = 0i64;
    let mut l341: i32 = 0i32;
    let mut l342: i64 = 0i64;
    let mut l343: i64 = 0i64;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, 0i64, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 54i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l3, 16u32, 8017287467666271557i64)?;
            ops::i64_store(vm, 0, l3, 24u32, 6008721594768520814i64)?;
            ops::i64_store(vm, 0, l3, 32u32, 6300347206925382260i64)?;
            ops::i64_store(vm, 0, l3, 40u32, 8031728383256523617i64)?;
            ops::i32_store8(vm, 0, l3, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l3, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l3, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l3, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l3, 52u32, 111i32)?;
            ops::i32_store8(vm, 0, l3, 53u32, 110i32)?;
            let __t0 = l3;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, l2, l6, host)?;
    l7 = s_i32_0;
    l8 = 1116720i64;
    l9 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l10 = s_i32_2;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l1, l7, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l12)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 66i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l18, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l18, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l18, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l18, 40u32, 2338621054691339372i64)?;
            ops::i64_store(vm, 0, l18, 48u32, 7599578554797876578i64)?;
            ops::i64_store(vm, 0, l18, 56u32, 3905219437600467060i64)?;
            ops::i32_store8(vm, 0, l18, 64u32, 48i32)?;
            ops::i32_store8(vm, 0, l18, 65u32, 56i32)?;
            let __t1 = l18;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l2, 1i64), host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 66i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l19, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l19, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l19, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l19, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l19, 48u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l19, 56u32, 7308626857453232221i64)?;
            ops::i32_store8(vm, 0, l19, 64u32, 110i32)?;
            ops::i32_store8(vm, 0, l19, 65u32, 116i32)?;
            let __t2 = l19;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t2);
        } else {
        }
    }
    l20 = 0i32;
    l21 = 1114112i64;
    l22 = 0i64;
    vm.deduct_1(host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_2;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, l2, l23, host)?;
    l24 = 1114370i64;
    l25 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_1;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l26, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l20 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l2, 1i64), host)?;
            l2 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
    l27 = s_i32_0;
    l28 = l27;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    'blk_6: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
            l29 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l29, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l2 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
            l30 = s_i32_0;
            l31 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            l34 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l31)?;
            ops::i32_store(vm, 0, l35, 4u32, l33)?;
            ops::i32_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l36));
        }
    }
    l37 = s_i32_0;
    'blk_7: {
        if l20 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_8: {
                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l38 = 1114112i64;
                    l39 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l40 = s_i32_2;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, l2, l40, host)?;
                    l41 = 1114371i64;
                    l42 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l43 = s_i32_1;
                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l43, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 84i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 68i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 68i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l44, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l44, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l44, 32u32, 2321945572294214702i64)?;
                    ops::i64_store(vm, 0, l44, 40u32, 7310579615589884272i64)?;
                    ops::i64_store(vm, 0, l44, 48u32, 7593478464387358834i64)?;
                    ops::i64_store(vm, 0, l44, 56u32, 4836987397590902126i64)?;
                    ops::i64_store(vm, 0, l44, 64u32, 7152970142848544367i64)?;
                    ops::i64_store(vm, 0, l44, 72u32, 8022150560166868051i64)?;
                    ops::i32_store8(vm, 0, l44, 80u32, 87i32)?;
                    ops::i32_store8(vm, 0, l44, 81u32, 97i32)?;
                    ops::i32_store8(vm, 0, l44, 82u32, 115i32)?;
                    ops::i32_store8(vm, 0, l44, 83u32, 109i32)?;
                    let __t3 = l44;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t3);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l2, 1i64), host)?;
            l2 = s_i64_0;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_10: {
        if ops::i64_ne(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 88i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 72i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 72i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l45, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l45, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l45, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l45, 40u32, 8243122676036563822i64)?;
            ops::i64_store(vm, 0, l45, 48u32, 8390880615077987104i64)?;
            ops::i64_store(vm, 0, l45, 56u32, 7453010373643559748i64)?;
            ops::i64_store(vm, 0, l45, 64u32, 6566368599027969876i64)?;
            ops::i64_store(vm, 0, l45, 72u32, 2332133905960957043i64)?;
            ops::i64_store(vm, 0, l45, 80u32, 8389754676633367137i64)?;
            let __t4 = l45;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l37, host)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
    'blk_11: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 83i32, host)?;
            l47 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l47, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l47, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l47, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l47, 40u32, 7165055622724282226i64)?;
            ops::i64_store(vm, 0, l47, 48u32, 8026294645344791925i64)?;
            ops::i64_store(vm, 0, l47, 56u32, 7935469461478405230i64)?;
            ops::i64_store(vm, 0, l47, 64u32, 8391722768137527407i64)?;
            ops::i64_store(vm, 0, l47, 72u32, 7741533966962549345i64)?;
            ops::i32_store8(vm, 0, l47, 80u32, 101i32)?;
            ops::i32_store8(vm, 0, l47, 81u32, 110i32)?;
            ops::i32_store8(vm, 0, l47, 82u32, 115i32)?;
            let __t5 = l47;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t5);
        } else {
        }
    }
    l48 = 1114112i64;
    vm.deduct_1(host)?;
    l49 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l50 = s_i32_2;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l46, 0i64, l50, host)?;
    l51 = s_i32_0;
    l53 = 1114753i64;
    l54 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l55 = s_i32_1;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l51, l55, host)?;
    l52 = s_i32_0;
    'blk_12: {
        if ops::i32_eqz(l52) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l51, host)?;
            l56 = 8589934592i64;
            l57 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l58 = s_i32_1;
            ops::i64_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l58, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l59 = 1114753i64;
            l60 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l61 = s_i32_2;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l1, l51, l61, host)?;
            l62 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 4u32)?;
            'blk_14: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l63 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    s_i32_0 = ops::i32_load(vm, 0, l62, 8u32)?;
                    l66 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, l63)?;
                    ops::i32_store(vm, 0, l67, 4u32, l65)?;
                    ops::i32_store(vm, 0, l67, 8u32, l66)?;
                    l68 = l67;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l68));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 5u32)?;
            l52 = s_i32_0;
        } else {
        }
    }
    'blk_15: {
        if l52 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l69 = s_i32_0;
            l70 = 1114753i64;
            l71 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l72 = s_i32_1;
            ops::i64_store(vm, 0, l72, 0u32, l70)?;
            ops::i64_store(vm, 0, l72, 8u32, l71)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l69, l72, host)?;
            l73 = l46;
            l74 = 1i64;
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            l75 = ops::i64_extend_i32_u(s_i32_0);
            'blk_16: {
                if ops::i64_le_u(l74, l75) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l73, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l75, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    l76 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, l73, l74, l75, host)?;
                    l77 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store8(vm, 0, l78, 0u32, l76)?;
                    ops::i32_store(vm, 0, l78, 4u32, l77)?;
                    s_i32_0 = l78;
                } else {
                    l79 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    l81 = l80;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store8(vm, 0, l82, 0u32, l79)?;
                    ops::i32_store(vm, 0, l82, 4u32, l81)?;
                    s_i32_0 = l82;
                }
            }
            l83 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
                    l84 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l69, l84, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l69, host)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l85, 0i64, host)?;
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
            'blk_19: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                    l87 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l1, host)?;
                    l88 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l88, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 4u32)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l89 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l90 = s_i32_0;
                            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                            l91 = l90;
                            s_i32_0 = ops::i32_load(vm, 0, l88, 12u32)?;
                            l92 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l93 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l93, 0u32, l89)?;
                            ops::i32_store(vm, 0, l93, 4u32, l91)?;
                            ops::i32_store(vm, 0, l93, 8u32, l92)?;
                            l94 = l93;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l94));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l88, 8u32)?;
                    l95 = s_i32_0;
                    l96 = 0i64;
                    s_i32_1 = ops::i32_load(vm, 0, l95, 4u32)?;
                    'blk_21: {
                        if ops::i64_lt_u(l96, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l97 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l95, l96, host)?;
                            l98 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l99 = s_i32_0;
                            ops::i32_store8(vm, 0, l99, 0u32, l97)?;
                            ops::i32_store(vm, 0, l99, 4u32, l98)?;
                            s_i32_0 = l99;
                        } else {
                            l100 = 0i32;
                            l101 = 0i64;
                            l102 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l103 = s_i32_0;
                            ops::i64_store(vm, 0, l103, 0u32, l101)?;
                            ops::i64_store(vm, 0, l103, 8u32, l102)?;
                            l104 = l103;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l105 = s_i32_0;
                            ops::i32_store8(vm, 0, l105, 0u32, l100)?;
                            ops::i32_store(vm, 0, l105, 4u32, l104)?;
                            s_i32_0 = l105;
                        }
                    }
                    l106 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l106, 0u32)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l106, 4u32)?;
                            l107 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l87, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, l107, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 85i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                                    ops::i32_store(vm, 0, l108, 4u32, 69i32)?;
                                    ops::i32_store(vm, 0, l108, 8u32, 69i32)?;
                                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l108, 16u32, 8026576111581163081i64)?;
                                    ops::i64_store(vm, 0, l108, 24u32, 4909051611330737507i64)?;
                                    ops::i64_store(vm, 0, l108, 32u32, 7597607967075475555i64)?;
                                    ops::i64_store(vm, 0, l108, 40u32, 7234299854336630894i64)?;
                                    ops::i64_store(vm, 0, l108, 48u32, 7311146993687011443i64)?;
                                    ops::i64_store(vm, 0, l108, 56u32, 2334102031857971232i64)?;
                                    ops::i64_store(vm, 0, l108, 64u32, 7431059667674167635i64)?;
                                    ops::i64_store(vm, 0, l108, 72u32, 7020675452145525106i64)?;
                                    ops::i32_store8(vm, 0, l108, 80u32, 112i32)?;
                                    ops::i32_store8(vm, 0, l108, 81u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l108, 82u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l108, 83u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l108, 84u32, 116i32)?;
                                    let __t6 = l108;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t6);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l109 = l46;
                    s_i64_0 = ops::i64_load(vm, 0, l87, 8u32)?;
                    l110 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
                    l111 = ops::i64_extend_i32_u(s_i32_0);
                    'blk_24: {
                        if ops::i64_le_u(l110, l111) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l109, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l111, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_25: {
                        if s_i32_0 != 0 {
                            l112 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, l109, l110, l111, host)?;
                            l113 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store8(vm, 0, l114, 0u32, l112)?;
                            ops::i32_store(vm, 0, l114, 4u32, l113)?;
                            s_i32_0 = l114;
                        } else {
                            l115 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l116 = s_i32_0;
                            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                            l117 = l116;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l118 = s_i32_0;
                            ops::i32_store8(vm, 0, l118, 0u32, l115)?;
                            ops::i32_store(vm, 0, l118, 4u32, l117)?;
                            s_i32_0 = l118;
                        }
                    }
                    l119 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l119, 0u32)?;
                    'blk_26: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l119, 4u32)?;
                            l120 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l120, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                            s_i32_0 = l121;
                        }
                    }
                    l46 = s_i32_0;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                    'blk_27: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 75i32, host)?;
                            l122 = s_i32_0;
                            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                            ops::i32_store(vm, 0, l122, 4u32, 59i32)?;
                            ops::i32_store(vm, 0, l122, 8u32, 59i32)?;
                            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l122, 16u32, 2334106421097295433i64)?;
                            ops::i64_store(vm, 0, l122, 24u32, 2334956330749617516i64)?;
                            ops::i64_store(vm, 0, l122, 32u32, 8315162648046563419i64)?;
                            ops::i64_store(vm, 0, l122, 40u32, 7957695015410037347i64)?;
                            ops::i64_store(vm, 0, l122, 48u32, 7306080439996325981i64)?;
                            ops::i64_store(vm, 0, l122, 56u32, 2338605601487156256i64)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l122, 64u32, 7887319652481655620i64)?;
                            ops::i32_store8(vm, 0, l122, 72u32, 101i32)?;
                            ops::i32_store8(vm, 0, l122, 73u32, 110i32)?;
                            ops::i32_store8(vm, 0, l122, 74u32, 116i32)?;
                            let __t7 = l122;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t7);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                            l123 = s_i32_0;
                            l124 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l125 = s_i32_0;
                            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                            ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                            l126 = l125;
                            l127 = l123;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l128 = s_i32_0;
                            ops::i32_store(vm, 0, l128, 0u32, l124)?;
                            ops::i32_store(vm, 0, l128, 4u32, l126)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l128, 8u32, l127)?;
                            l129 = l128;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l129));
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            'blk_28: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 78i32, host)?;
                    l130 = s_i32_0;
                    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                    ops::i32_store(vm, 0, l130, 4u32, 62i32)?;
                    ops::i32_store(vm, 0, l130, 8u32, 62i32)?;
                    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l130, 16u32, 4909051572709908820i64)?;
                    ops::i64_store(vm, 0, l130, 24u32, 7308626840223228003i64)?;
                    ops::i64_store(vm, 0, l130, 32u32, 7022359143660942446i64)?;
                    ops::i64_store(vm, 0, l130, 40u32, 8749489599638892137i64)?;
                    ops::i64_store(vm, 0, l130, 48u32, 7232620925712097568i64)?;
                    ops::i64_store(vm, 0, l130, 56u32, 7598822069473866597i64)?;
                    ops::i64_store(vm, 0, l130, 64u32, 7935452968665509487i64)?;
                    ops::i32_store8(vm, 0, l130, 72u32, 111i32)?;
                    ops::i32_store8(vm, 0, l130, 73u32, 32i32)?;
                    ops::i32_store8(vm, 0, l130, 74u32, 98i32)?;
                    ops::i32_store8(vm, 0, l130, 75u32, 111i32)?;
                    ops::i32_store8(vm, 0, l130, 76u32, 100i32)?;
                    ops::i32_store8(vm, 0, l130, 77u32, 121i32)?;
                    let __t8 = l130;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t8);
                } else {
                }
            }
        } else {
        }
    }
    l131 = 1114112i64;
    l132 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l133 = s_i32_2;
    ops::i64_store(vm, 0, l133, 0u32, l131)?;
    ops::i64_store(vm, 0, l133, 8u32, l132)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l46, 0i64, l133, host)?;
    l134 = s_i32_0;
    l135 = 1116039i64;
    l136 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l137 = s_i32_1;
    ops::i64_store(vm, 0, l137, 0u32, l135)?;
    ops::i64_store(vm, 0, l137, 8u32, l136)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l134, l137, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l46, host)?;
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l1, l46, host)?;
            l138 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l138, 4u32)?;
            'blk_31: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l139 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l140 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
                    ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
                    l141 = l140;
                    s_i32_0 = ops::i32_load(vm, 0, l138, 8u32)?;
                    l142 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l143 = s_i32_0;
                    ops::i32_store(vm, 0, l143, 0u32, l139)?;
                    ops::i32_store(vm, 0, l143, 4u32, l141)?;
                    ops::i32_store(vm, 0, l143, 8u32, l142)?;
                    l144 = l143;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l144));
                } else {
                }
            }
            l145 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l138, 8u32)?;
            l146 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l147 = s_i32_0;
            ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
            ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
            l148 = l147;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l149 = s_i32_0;
            ops::i32_store(vm, 0, l149, 0u32, l145)?;
            ops::i32_store(vm, 0, l149, 4u32, l146)?;
            ops::i32_store(vm, 0, l149, 8u32, l148)?;
            l150 = l149;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l150));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
    'blk_32: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l1, l134, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, s_i32_0, host)?;
            l151 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l151, 0u32)?;
            vm.deduct_1(host)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l151, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, s_i32_0, 2i32, host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    l152 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l153 = s_i32_0;
                    ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
                    ops::i32_store(vm, 0, l153, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l153, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
                    l154 = l153;
                    s_i32_0 = ops::i32_load(vm, 0, l151, 8u32)?;
                    l155 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l156 = s_i32_0;
                    ops::i32_store(vm, 0, l156, 0u32, l152)?;
                    ops::i32_store(vm, 0, l156, 4u32, l154)?;
                    ops::i32_store(vm, 0, l156, 8u32, l155)?;
                    l157 = l156;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l157));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l151, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, s_i32_0, 1i32, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l151, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l1, s_i32_1, host)?;
                    l158 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l158, 4u32)?;
                    'blk_35: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l159 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l160 = s_i32_0;
                            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                            ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                            l161 = l160;
                            s_i32_0 = ops::i32_load(vm, 0, l158, 8u32)?;
                            l162 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l163 = s_i32_0;
                            ops::i32_store(vm, 0, l163, 0u32, l159)?;
                            ops::i32_store(vm, 0, l163, 4u32, l161)?;
                            ops::i32_store(vm, 0, l163, 8u32, l162)?;
                            l164 = l163;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l164));
                        } else {
                        }
                    }
                    l165 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l158, 8u32)?;
                    l166 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l167 = s_i32_0;
                    ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                    ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                    l168 = l167;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l169 = s_i32_0;
                    ops::i32_store(vm, 0, l169, 0u32, l165)?;
                    ops::i32_store(vm, 0, l169, 4u32, l166)?;
                    ops::i32_store(vm, 0, l169, 8u32, l168)?;
                    l170 = l169;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l170));
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l1, l134, host)?;
    l171 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l171, 0u32)?;
    l1 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l171, 4u32)?;
    'blk_36: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l172 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l173 = s_i32_0;
            ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
            ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
            l174 = l173;
            s_i32_0 = ops::i32_load(vm, 0, l171, 12u32)?;
            l175 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l176 = s_i32_0;
            ops::i32_store(vm, 0, l176, 0u32, l172)?;
            ops::i32_store(vm, 0, l176, 4u32, l174)?;
            ops::i32_store(vm, 0, l176, 8u32, l175)?;
            l177 = l176;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l177));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l171, 8u32)?;
    l178 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l178, s_i32_1, host)?;
    'blk_37: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l1, l46, host)?;
            l179 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l179, 4u32)?;
            'blk_38: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l180 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l181 = s_i32_0;
                    ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
                    ops::i32_store(vm, 0, l181, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l181, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
                    l182 = l181;
                    s_i32_0 = ops::i32_load(vm, 0, l179, 8u32)?;
                    l183 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l184 = s_i32_0;
                    ops::i32_store(vm, 0, l184, 0u32, l180)?;
                    ops::i32_store(vm, 0, l184, 4u32, l182)?;
                    ops::i32_store(vm, 0, l184, 8u32, l183)?;
                    l185 = l184;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l185));
                } else {
                }
            }
            l186 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l179, 8u32)?;
            l187 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l188 = s_i32_0;
            ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
            ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
            l189 = l188;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l190 = s_i32_0;
            ops::i32_store(vm, 0, l190, 0u32, l186)?;
            ops::i32_store(vm, 0, l190, 4u32, l187)?;
            ops::i32_store(vm, 0, l190, 8u32, l189)?;
            l191 = l190;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l191));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l1, host)?;
    l192 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l192, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l192, 4u32)?;
    'blk_39: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l193 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l194 = s_i32_0;
            ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
            ops::i32_store(vm, 0, l194, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l194, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
            l195 = l194;
            s_i32_0 = ops::i32_load(vm, 0, l192, 12u32)?;
            l196 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l197 = s_i32_0;
            ops::i32_store(vm, 0, l197, 0u32, l193)?;
            ops::i32_store(vm, 0, l197, 4u32, l195)?;
            ops::i32_store(vm, 0, l197, 8u32, l196)?;
            l198 = l197;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l198));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l192, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_40: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 80i32, host)?;
            l199 = s_i32_0;
            ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
            ops::i32_store(vm, 0, l199, 4u32, 64i32)?;
            ops::i32_store(vm, 0, l199, 8u32, 64i32)?;
            ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l199, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l199, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l199, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l199, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l199, 48u32, 8101242550510120480i64)?;
            ops::i64_store(vm, 0, l199, 56u32, 7310595060052031860i64)?;
            ops::i64_store(vm, 0, l199, 64u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l199, 72u32, 8390039475830484595i64)?;
            let __t9 = l199;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t9);
        } else {
        }
    }
    l200 = 1116039i64;
    l201 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l202 = s_i32_2;
    ops::i64_store(vm, 0, l202, 0u32, l200)?;
    ops::i64_store(vm, 0, l202, 8u32, l201)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, l1, l178, l202, host)?;
    vm.deduct_1(host)?;
    l203 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l203, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l203, 4u32)?;
    'blk_41: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l204 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l205 = s_i32_0;
            ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
            ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
            l206 = l205;
            s_i32_0 = ops::i32_load(vm, 0, l203, 12u32)?;
            l207 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l208 = s_i32_0;
            ops::i32_store(vm, 0, l208, 0u32, l204)?;
            ops::i32_store(vm, 0, l208, 4u32, l206)?;
            ops::i32_store(vm, 0, l208, 8u32, l207)?;
            l209 = l208;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l209));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l203, 8u32)?;
    l210 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l212 = s_i32_0;
    ops::i32_store(vm, 0, l212, 0u32, ops::i32_add(l212, 16i32))?;
    ops::i32_store(vm, 0, l212, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l212, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l212, 12u32, 1i32)?;
    l211 = l212;
    s_i32_0 = ops::i32_load(vm, 0, l210, 4u32)?;
    'blk_42: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 29usize, l1, host)?;
            l213 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l213, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l213, 4u32)?;
            'blk_43: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l214 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l215 = s_i32_0;
                    ops::i32_store(vm, 0, l215, 0u32, ops::i32_add(l215, 16i32))?;
                    ops::i32_store(vm, 0, l215, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l215, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l215, 12u32, 1i32)?;
                    l216 = l215;
                    s_i32_0 = ops::i32_load(vm, 0, l213, 12u32)?;
                    l217 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l218 = s_i32_0;
                    ops::i32_store(vm, 0, l218, 0u32, l214)?;
                    ops::i32_store(vm, 0, l218, 4u32, l216)?;
                    ops::i32_store(vm, 0, l218, 8u32, l217)?;
                    l219 = l218;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l219));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l213, 8u32)?;
            l211 = s_i32_0;
            l220 = 1116039i64;
            l221 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l222 = s_i32_3;
            ops::i64_store(vm, 0, l222, 0u32, l220)?;
            ops::i64_store(vm, 0, l222, 8u32, l221)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 30usize, l1, l211, l178, l222, host)?;
            l223 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l223, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l223, 4u32)?;
            'blk_44: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l224 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l225 = s_i32_0;
                    ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
                    ops::i32_store(vm, 0, l225, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l225, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
                    l226 = l225;
                    s_i32_0 = ops::i32_load(vm, 0, l223, 12u32)?;
                    l227 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l228 = s_i32_0;
                    ops::i32_store(vm, 0, l228, 0u32, l224)?;
                    ops::i32_store(vm, 0, l228, 4u32, l226)?;
                    ops::i32_store(vm, 0, l228, 8u32, l227)?;
                    l229 = l228;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l229));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l223, 8u32)?;
            l210 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l210, 4u32)?;
    'blk_45: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 83i32, host)?;
            l230 = s_i32_0;
            ops::i32_store(vm, 0, l230, 0u32, ops::i32_add(l230, 16i32))?;
            ops::i32_store(vm, 0, l230, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l230, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l230, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l230, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l230, 24u32, 8243124909658808421i64)?;
            ops::i64_store(vm, 0, l230, 32u32, 8391736016636110196i64)?;
            ops::i64_store(vm, 0, l230, 40u32, 7142834830620061289i64)?;
            ops::i64_store(vm, 0, l230, 48u32, 8462094514329837928i64)?;
            ops::i64_store(vm, 0, l230, 56u32, 8742366960238486638i64)?;
            ops::i64_store(vm, 0, l230, 64u32, 7021788157996004467i64)?;
            ops::i64_store(vm, 0, l230, 72u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l230, 80u32, 104i32)?;
            ops::i32_store8(vm, 0, l230, 81u32, 111i32)?;
            ops::i32_store8(vm, 0, l230, 82u32, 116i32)?;
            let __t10 = l230;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t10);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l231 = l46;
    l232 = l210;
    s_i32_0 = ops::i32_load(vm, 0, l232, 0u32)?;
    l233 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l232, 4u32)?;
    l234 = s_i32_0;
    l235 = 0i32;
    'blk_46: {
        'blk_47: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l235, l234) != 0 {
                break 'blk_46;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l233, ops::i32_mul(l235, 4i32)), 0u32)?;
            l236 = s_i32_0;
            'blk_48: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l231, host)?;
                l237 = s_i32_0;
                s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l237, 0i64, s_i32_2, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, s_i32_0, host)?;
                l238 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l236, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, s_i32_0, host)?;
                l239 = ops::i32_eq(s_i32_0, 1927i32);
                l240 = ops::i32_eq(l238, 2192i32);
                s_i32_0 = ops::i32_load(vm, 0, l236, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, s_i32_0, host)?;
                l241 = ops::i32_eq(s_i32_0, 2221i32);
                'blk_49: {
                    if ops::i32_eq(l238, 2221i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_eq(l238, 2192i32);
                    }
                }
                l242 = s_i32_0;
                l243 = l231;
                'blk_50: {
                    if l239 != 0 {
                        s_i32_0 = l240;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_51: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 32usize, l1, l231, 0i32, host)?;
                        l244 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l244, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l244, 4u32)?;
                        'blk_52: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l245 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l246 = s_i32_0;
                                ops::i32_store(vm, 0, l246, 0u32, ops::i32_add(l246, 16i32))?;
                                ops::i32_store(vm, 0, l246, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l246, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l246, 12u32, 1i32)?;
                                l247 = l246;
                                s_i32_0 = ops::i32_load(vm, 0, l244, 8u32)?;
                                l248 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l249 = s_i32_0;
                                ops::i32_store(vm, 0, l249, 0u32, l245)?;
                                ops::i32_store(vm, 0, l249, 4u32, l247)?;
                                ops::i32_store(vm, 0, l249, 8u32, l248)?;
                                l250 = l249;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l250));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l244, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l1, s_i32_1, host)?;
                        l251 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l251, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l251, 4u32)?;
                        'blk_53: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l252 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l253 = s_i32_0;
                                ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                                ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                                l254 = l253;
                                s_i32_0 = ops::i32_load(vm, 0, l251, 8u32)?;
                                l255 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l256 = s_i32_0;
                                ops::i32_store(vm, 0, l256, 0u32, l252)?;
                                ops::i32_store(vm, 0, l256, 4u32, l254)?;
                                ops::i32_store(vm, 0, l256, 8u32, l255)?;
                                l257 = l256;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l257));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l251, 8u32)?;
                        l243 = s_i32_0;
                    } else {
                        'blk_54: {
                            if l241 != 0 {
                                s_i32_0 = l242;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_55: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 32usize, l1, l231, 1i32, host)?;
                                l258 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l258, 0u32)?;
                                l1 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l258, 4u32)?;
                                'blk_56: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l259 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l260 = s_i32_0;
                                        ops::i32_store(vm, 0, l260, 0u32, ops::i32_add(l260, 16i32))?;
                                        ops::i32_store(vm, 0, l260, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l260, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l260, 12u32, 1i32)?;
                                        l261 = l260;
                                        s_i32_0 = ops::i32_load(vm, 0, l258, 8u32)?;
                                        l262 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                        l263 = s_i32_0;
                                        ops::i32_store(vm, 0, l263, 0u32, l259)?;
                                        ops::i32_store(vm, 0, l263, 4u32, l261)?;
                                        ops::i32_store(vm, 0, l263, 8u32, l262)?;
                                        l264 = l263;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l264));
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l258, 8u32)?;
                                l243 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l236, 18u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, s_i32_0, 0i32, host)?;
                'blk_57: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l236, 19u32)?;
                        'blk_58: {
                            if s_i32_0 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l236, 24u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 34usize, l1, s_i32_1, l243, host)?;
                            } else {
                                s_i32_1 = ops::i32_load(vm, 0, l236, 20u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 35usize, l1, s_i32_1, l243, host)?;
                            }
                        }
                        l265 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l265, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l265, 4u32)?;
                        'blk_59: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l266 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l267 = s_i32_0;
                                ops::i32_store(vm, 0, l267, 0u32, ops::i32_add(l267, 16i32))?;
                                ops::i32_store(vm, 0, l267, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l267, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l267, 12u32, 1i32)?;
                                l268 = l267;
                                s_i32_0 = ops::i32_load(vm, 0, l265, 8u32)?;
                                l269 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l270 = s_i32_0;
                                ops::i32_store(vm, 0, l270, 0u32, l266)?;
                                ops::i32_store(vm, 0, l270, 4u32, l268)?;
                                ops::i32_store(vm, 0, l270, 8u32, l269)?;
                                l271 = l270;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l271));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l265, 8u32)?;
                        l231 = s_i32_0;
                    } else {
                        l272 = 0i32;
                        l273 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l275 = s_i32_0;
                        ops::i32_store(vm, 0, l275, 0u32, ops::i32_add(l275, 16i32))?;
                        ops::i32_store(vm, 0, l275, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l275, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l275, 12u32, 1i32)?;
                        l274 = l275;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l277 = s_i32_0;
                        ops::i32_store(vm, 0, l277, 0u32, ops::i32_add(l277, 16i32))?;
                        ops::i32_store(vm, 0, l277, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l277, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l277, 12u32, 1i32)?;
                        l276 = l277;
                        l278 = l210;
                        s_i32_0 = ops::i32_load(vm, 0, l278, 0u32)?;
                        l279 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l278, 4u32)?;
                        l280 = s_i32_0;
                        l281 = 0i32;
                        'blk_60: {
                            'blk_61: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l281, l280) != 0 {
                                    break 'blk_60;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l279, ops::i32_mul(l281, 4i32)), 0u32)?;
                                l282 = s_i32_0;
                                'blk_62: {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l282, 18u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, s_i32_0, 0i32, host)?;
                                    'blk_63: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l282, 17u32)?;
                                            'blk_64: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l282, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, s_i32_0, host)?;
                                                    'blk_65: {
                                                        if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l282, 12u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, s_i32_0, host)?;
                                                            s_i32_0 = ops::i32_eq(s_i32_0, 1927i32);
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
                                    'blk_66: {
                                        if s_i32_0 != 0 {
                                            l272 = 1i32;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l282, 19u32)?;
                                            l273 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l282, 20u32)?;
                                            l274 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l282, 24u32)?;
                                            l276 = s_i32_0;
                                            break 'blk_60;
                                        } else {
                                        }
                                    }
                                }
                                l281 = ops::i32_add(l281, 1i32);
                                continue 'blk_61;
                                break 'blk_61;
                            }
                        }
                        'blk_67: {
                            if ops::i32_eqz(l272) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l211, 4u32)?;
                                'blk_68: {
                                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 29usize, l1, host)?;
                                        l283 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l283, 0u32)?;
                                        l1 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l283, 4u32)?;
                                        'blk_69: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l284 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l285 = s_i32_0;
                                                ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
                                                ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
                                                l286 = l285;
                                                vm.deduct_1(host)?;
                                                s_i32_0 = ops::i32_load(vm, 0, l283, 12u32)?;
                                                l287 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                l288 = s_i32_0;
                                                ops::i32_store(vm, 0, l288, 0u32, l284)?;
                                                ops::i32_store(vm, 0, l288, 4u32, l286)?;
                                                ops::i32_store(vm, 0, l288, 8u32, l287)?;
                                                l289 = l288;
                                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l289));
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l283, 8u32)?;
                                        l211 = s_i32_0;
                                    } else {
                                    }
                                }
                                l290 = l211;
                                s_i32_0 = ops::i32_load(vm, 0, l290, 0u32)?;
                                l291 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l290, 4u32)?;
                                l292 = s_i32_0;
                                l293 = 0i32;
                                'blk_70: {
                                    'blk_71: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l293, l292) != 0 {
                                            break 'blk_70;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l291, ops::i32_mul(l293, 4i32)), 0u32)?;
                                        l294 = s_i32_0;
                                        'blk_72: {
                                            s_i32_0 = ops::i32_load(vm, 0, l294, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, s_i32_0, host)?;
                                            'blk_73: {
                                                if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l294, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, s_i32_0, host)?;
                                                    s_i32_0 = ops::i32_eq(s_i32_0, 1927i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_74: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l294, 0u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l1, s_i32_1, host)?;
                                                    l295 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l295, 0u32)?;
                                                    l1 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l295, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, s_i32_0, 2i32, host)?;
                                                    'blk_75: {
                                                        if s_i32_0 != 0 {
                                                            l296 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l297 = s_i32_0;
                                                            ops::i32_store(vm, 0, l297, 0u32, ops::i32_add(l297, 16i32))?;
                                                            ops::i32_store(vm, 0, l297, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l297, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l297, 12u32, 1i32)?;
                                                            l298 = l297;
                                                            s_i32_0 = ops::i32_load(vm, 0, l295, 8u32)?;
                                                            l299 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                            l300 = s_i32_0;
                                                            ops::i32_store(vm, 0, l300, 0u32, l296)?;
                                                            ops::i32_store(vm, 0, l300, 4u32, l298)?;
                                                            ops::i32_store(vm, 0, l300, 8u32, l299)?;
                                                            l301 = l300;
                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l301));
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l295, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, s_i32_0, 1i32, host)?;
                                                    'blk_76: {
                                                        if s_i32_0 != 0 {
                                                            l272 = 1i32;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l295, 5u32)?;
                                                            l273 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l295, 8u32)?;
                                                            l274 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l295, 12u32)?;
                                                            l276 = s_i32_0;
                                                            break 'blk_70;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l293 = ops::i32_add(l293, 1i32);
                                        continue 'blk_71;
                                        break 'blk_71;
                                    }
                                }
                            } else {
                            }
                        }
                        'blk_77: {
                            if ops::i32_eqz(l272) != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 81i32, host)?;
                                l302 = s_i32_0;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l302, 0u32, ops::i32_add(l302, 16i32))?;
                                ops::i32_store(vm, 0, l302, 4u32, 65i32)?;
                                ops::i32_store(vm, 0, l302, 8u32, 65i32)?;
                                ops::i32_store(vm, 0, l302, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l302, 16u32, 8532478939210215246i64)?;
                                ops::i64_store(vm, 0, l302, 24u32, 5504919787791392869i64)?;
                                ops::i64_store(vm, 0, l302, 32u32, 5571869006667674669i64)?;
                                ops::i64_store(vm, 0, l302, 40u32, 8390880615077995296i64)?;
                                ops::i64_store(vm, 0, l302, 48u32, 7236850772546187877i64)?;
                                ops::i64_store(vm, 0, l302, 56u32, 8391183928654719264i64)?;
                                ops::i64_store(vm, 0, l302, 64u32, 7525622121320443237i64)?;
                                ops::i64_store(vm, 0, l302, 72u32, 8027793262296068896i64)?;
                                ops::i32_store8(vm, 0, l302, 80u32, 116i32)?;
                                let __t11 = l302;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t11);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l236, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 36usize, s_i32_0, host)?;
                        l303 = s_i32_0;
                        vm.deduct_1(host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 32usize, l1, l303, 0i32, host)?;
                        l304 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l304, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l304, 4u32)?;
                        'blk_78: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l305 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l306 = s_i32_0;
                                ops::i32_store(vm, 0, l306, 0u32, ops::i32_add(l306, 16i32))?;
                                ops::i32_store(vm, 0, l306, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l306, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l306, 12u32, 1i32)?;
                                l307 = l306;
                                s_i32_0 = ops::i32_load(vm, 0, l304, 8u32)?;
                                l308 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l309 = s_i32_0;
                                ops::i32_store(vm, 0, l309, 0u32, l305)?;
                                ops::i32_store(vm, 0, l309, 4u32, l307)?;
                                ops::i32_store(vm, 0, l309, 8u32, l308)?;
                                l310 = l309;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l310));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l304, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l1, s_i32_1, host)?;
                        l311 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l311, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l311, 4u32)?;
                        'blk_79: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l312 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l313 = s_i32_0;
                                ops::i32_store(vm, 0, l313, 0u32, ops::i32_add(l313, 16i32))?;
                                ops::i32_store(vm, 0, l313, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l313, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l313, 12u32, 1i32)?;
                                l314 = l313;
                                s_i32_0 = ops::i32_load(vm, 0, l311, 8u32)?;
                                l315 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l316 = s_i32_0;
                                ops::i32_store(vm, 0, l316, 0u32, l312)?;
                                ops::i32_store(vm, 0, l316, 4u32, l314)?;
                                ops::i32_store(vm, 0, l316, 8u32, l315)?;
                                l317 = l316;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l317));
                            } else {
                            }
                        }
                        'blk_80: {
                            if l273 != 0 {
                                s_i32_2 = ops::i32_load(vm, 0, l311, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 37usize, l1, l276, s_i32_2, host)?;
                            } else {
                                s_i32_2 = ops::i32_load(vm, 0, l311, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 38usize, l1, l274, s_i32_2, host)?;
                            }
                        }
                        l318 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l318, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l318, 4u32)?;
                        'blk_81: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l319 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l320 = s_i32_0;
                                ops::i32_store(vm, 0, l320, 0u32, ops::i32_add(l320, 16i32))?;
                                ops::i32_store(vm, 0, l320, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l320, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l320, 12u32, 1i32)?;
                                l321 = l320;
                                s_i32_0 = ops::i32_load(vm, 0, l318, 12u32)?;
                                l322 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l323 = s_i32_0;
                                ops::i32_store(vm, 0, l323, 0u32, l319)?;
                                ops::i32_store(vm, 0, l323, 4u32, l321)?;
                                ops::i32_store(vm, 0, l323, 8u32, l322)?;
                                l324 = l323;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l324));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l318, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 34usize, l1, s_i32_1, l243, host)?;
                        l325 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l325, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l325, 4u32)?;
                        'blk_82: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l326 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l327 = s_i32_0;
                                ops::i32_store(vm, 0, l327, 0u32, ops::i32_add(l327, 16i32))?;
                                ops::i32_store(vm, 0, l327, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l327, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l327, 12u32, 1i32)?;
                                l328 = l327;
                                s_i32_0 = ops::i32_load(vm, 0, l325, 8u32)?;
                                l329 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l330 = s_i32_0;
                                ops::i32_store(vm, 0, l330, 0u32, l326)?;
                                ops::i32_store(vm, 0, l330, 4u32, l328)?;
                                ops::i32_store(vm, 0, l330, 8u32, l329)?;
                                l331 = l330;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l331));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l325, 8u32)?;
                        l231 = s_i32_0;
                    }
                }
            }
            l235 = ops::i32_add(l235, 1i32);
            continue 'blk_47;
            break 'blk_47;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l231, 4u32)?;
    l332 = ops::i64_extend_i32_u(s_i32_0);
    'blk_83: {
        if ops::i64_ge_u(l332, 2i64) != 0 {
            l333 = 1114112i64;
            l334 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l335 = s_i32_2;
            ops::i64_store(vm, 0, l335, 0u32, l333)?;
            ops::i64_store(vm, 0, l335, 8u32, l334)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l231, 0i64, l335, host)?;
            l336 = 1116039i64;
            l337 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l338 = s_i32_1;
            ops::i64_store(vm, 0, l338, 0u32, l336)?;
            ops::i64_store(vm, 0, l338, 8u32, l337)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l338, host)?;
            'blk_84: {
                if s_i32_0 != 0 {
                    l339 = 1114112i64;
                    l340 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l341 = s_i32_2;
                    ops::i64_store(vm, 0, l341, 0u32, l339)?;
                    ops::i64_store(vm, 0, l341, 8u32, l340)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l231, ops::i64_sub(l332, 1i64), l341, host)?;
                    l342 = 1116040i64;
                    l343 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l344 = s_i32_1;
                    ops::i64_store(vm, 0, l344, 0u32, l342)?;
                    ops::i64_store(vm, 0, l344, 8u32, l343)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l344, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_85: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l231, host)?;
        }
    }
    l345 = s_i32_0;
    'blk_86: {
        if ops::i32_eqz(l345) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 87i32, host)?;
            l346 = s_i32_0;
            ops::i32_store(vm, 0, l346, 0u32, ops::i32_add(l346, 16i32))?;
            ops::i32_store(vm, 0, l346, 4u32, 71i32)?;
            ops::i32_store(vm, 0, l346, 8u32, 71i32)?;
            ops::i32_store(vm, 0, l346, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l346, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l346, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l346, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l346, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l346, 48u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l346, 56u32, 8030604369593581911i64)?;
            ops::i64_store(vm, 0, l346, 64u32, 7152886227910357607i64)?;
            ops::i64_store(vm, 0, l346, 72u32, 4912915058108477728i64)?;
            ops::i32_store8(vm, 0, l346, 80u32, 99i32)?;
            ops::i32_store8(vm, 0, l346, 81u32, 32i32)?;
            ops::i32_store8(vm, 0, l346, 82u32, 49i32)?;
            ops::i32_store8(vm, 0, l346, 83u32, 57i32)?;
            ops::i32_store8(vm, 0, l346, 84u32, 50i32)?;
            ops::i32_store8(vm, 0, l346, 85u32, 56i32)?;
            ops::i32_store8(vm, 0, l346, 86u32, 41i32)?;
            let __t12 = l346;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l1, l231, host)?;
    l347 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l347, 4u32)?;
    'blk_87: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l348 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l349 = s_i32_0;
            ops::i32_store(vm, 0, l349, 0u32, ops::i32_add(l349, 16i32))?;
            ops::i32_store(vm, 0, l349, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l349, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l349, 12u32, 1i32)?;
            l350 = l349;
            s_i32_0 = ops::i32_load(vm, 0, l347, 8u32)?;
            l351 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l352 = s_i32_0;
            ops::i32_store(vm, 0, l352, 0u32, l348)?;
            ops::i32_store(vm, 0, l352, 4u32, l350)?;
            ops::i32_store(vm, 0, l352, 8u32, l351)?;
            l353 = l352;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l353));
        } else {
        }
    }
    l354 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l347, 8u32)?;
    l355 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l356 = s_i32_0;
    ops::i32_store(vm, 0, l356, 0u32, ops::i32_add(l356, 16i32))?;
    ops::i32_store(vm, 0, l356, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l356, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l356, 12u32, 1i32)?;
    l357 = l356;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l358 = s_i32_0;
    ops::i32_store(vm, 0, l358, 0u32, l354)?;
    ops::i32_store(vm, 0, l358, 4u32, l355)?;
    ops::i32_store(vm, 0, l358, 8u32, l357)?;
    l359 = l358;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l359));
    }

    #[inline(never)]
    pub fn f_04531d293696(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_04531d293696_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3c745fa9157c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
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
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    l2 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l2, s_i32_2, host)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            l4 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l4, 255i32) != 0 {
                    l5 = ops::i64_add(l2, 1i64);
                    'blk_4: {
                        if ops::i64_lt_u(l5, l1) != 0 {
                            s_i64_0 = ops::i64_add(l5, 1i64);
                        } else {
                            s_i64_0 = l5;
                        }
                    }
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l4, 203i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_6;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l2, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            l6 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_8: {
                                if ops::i32_eq(l6, 204i32) != 0 {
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
            'blk_9: {
                if ops::i32_eq(l4, 6i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_10;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l2, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            l7 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_12: {
                                if ops::i32_eq(l7, 7i32) != 0 {
                                    break 'blk_10;
                                } else {
                                }
                            }
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_13: {
                if ops::i32_eq(l4, 270i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_14: {
                        'blk_15: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_14;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l2, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            l8 = s_i32_0;
                            'blk_16: {
                                if ops::i32_eq(l8, 255i32) != 0 {
                                    l9 = ops::i64_add(l2, 1i64);
                                    'blk_17: {
                                        if ops::i64_lt_u(l9, l1) != 0 {
                                            s_i64_0 = ops::i64_add(l9, 1i64);
                                        } else {
                                            s_i64_0 = l9;
                                        }
                                    }
                                    l2 = s_i64_0;
                                    continue 'blk_15;
                                } else {
                                }
                            }
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_18: {
                                if ops::i32_eq(l8, 271i32) != 0 {
                                    break 'blk_14;
                                } else {
                                }
                            }
                            continue 'blk_15;
                            break 'blk_15;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_19: {
                if ops::i32_ne(l4, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l10 = 1i32;
                            return Ok(l10);
                        } else {
                        }
                    }
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
            l11 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_21: {
                if ops::i32_ne(l11, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l12 = 1i32;
                            return Ok(l12);
                        } else {
                        }
                    }
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    l14 = 1i32;
                    return Ok(l14);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l13, s_i32_1, host)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l13, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_25: {
                if s_i32_0 != 0 {
                    l15 = 1i32;
                    return Ok(l15);
                } else {
                }
            }
            l2 = ops::i64_add(l2, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l16 = 0i32;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_e5e266eea04b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 17u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = l0;
            l3 = 1i32;
            l4 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l2)?;
            ops::i32_store8(vm, 0, l7, 4u32, l3)?;
            ops::i32_store(vm, 0, l7, 8u32, l4)?;
            ops::i32_store(vm, 0, l7, 12u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l10;
            l12 = 2i32;
            l13 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l11)?;
            ops::i32_store8(vm, 0, l15, 4u32, l12)?;
            ops::i32_store(vm, 0, l15, 8u32, l13)?;
            ops::i32_store(vm, 0, l15, 12u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l17 = l1;
            l18 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l19 = s_i32_0;
            vm.memory_copy(0, 0, l19, l17, 28i32, host)?;
            ops::i32_store8(vm, 0, l19, 17u32, l18)?;
            l20 = l19;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l22 = s_i32_0;
            vm.memory_copy(0, 0, l22, l20, 28i32, host)?;
            ops::i32_store8(vm, 0, l22, 18u32, l21)?;
            l23 = l22;
            s_i32_0 = ops::i32_load8_u(vm, 0, l9, 5u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l25 = s_i32_0;
            vm.memory_copy(0, 0, l25, l23, 28i32, host)?;
            ops::i32_store8(vm, 0, l25, 19u32, l24)?;
            l26 = l25;
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l28 = s_i32_0;
            vm.memory_copy(0, 0, l28, l26, 28i32, host)?;
            ops::i32_store(vm, 0, l28, 20u32, l27)?;
            l29 = l28;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l31 = s_i32_0;
            vm.memory_copy(0, 0, l31, l29, 28i32, host)?;
            ops::i32_store(vm, 0, l31, 24u32, l30)?;
            l32 = l31;
            l33 = l10;
            l34 = 1i32;
            l35 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            l37 = l36;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l33)?;
            ops::i32_store8(vm, 0, l38, 4u32, l34)?;
            ops::i32_store(vm, 0, l38, 8u32, l35)?;
            ops::i32_store(vm, 0, l38, 12u32, l37)?;
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l10, s_i32_1, 1i32, host)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l41 = l10;
            l42 = 2i32;
            l43 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, l41)?;
            ops::i32_store8(vm, 0, l45, 4u32, l42)?;
            ops::i32_store(vm, 0, l45, 8u32, l43)?;
            ops::i32_store(vm, 0, l45, 12u32, l44)?;
            l46 = l45;
            return Ok(l46);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l47 = l1;
            l48 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l49 = s_i32_0;
            vm.memory_copy(0, 0, l49, l47, 28i32, host)?;
            ops::i32_store8(vm, 0, l49, 17u32, l48)?;
            l50 = l49;
            l51 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l52 = s_i32_0;
            vm.memory_copy(0, 0, l52, l50, 28i32, host)?;
            ops::i32_store8(vm, 0, l52, 18u32, l51)?;
            l53 = l52;
            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l55 = s_i32_0;
            vm.memory_copy(0, 0, l55, l53, 28i32, host)?;
            ops::i32_store(vm, 0, l55, 20u32, l54)?;
            l56 = l55;
            l57 = l10;
            l58 = 1i32;
            l59 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            l61 = l60;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, l57)?;
            ops::i32_store8(vm, 0, l62, 4u32, l58)?;
            ops::i32_store(vm, 0, l62, 8u32, l59)?;
            ops::i32_store(vm, 0, l62, 12u32, l61)?;
            l63 = l62;
            return Ok(l63);
        } else {
        }
    }
    l64 = l10;
    l65 = 0i32;
    l66 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    l68 = l67;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l69 = s_i32_0;
    ops::i32_store(vm, 0, l69, 0u32, l64)?;
    ops::i32_store8(vm, 0, l69, 4u32, l65)?;
    ops::i32_store(vm, 0, l69, 8u32, l66)?;
    ops::i32_store(vm, 0, l69, 12u32, l68)?;
    l70 = l69;
    return Ok(l70);
    }

    #[inline(never)]
    pub fn f_9c7ce9c1b410(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = -3750763034362895579i64;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_mul(ops::i64_xor(l1, ops::i64_extend_i32_u(s_i32_1)), 1099511628211i64);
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
                l7 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                'blk_4: {
                    if ops::i32_ne(l7, s_i32_1) != 0 {
                        l1 = ops::i64_mul(ops::i64_xor(l1, ops::i64_extend_i32_u(l7)), 1099511628211i64);
                        break 'blk_3;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
                l8 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                'blk_5: {
                    if ops::i32_ne(l8, s_i32_1) != 0 {
                        l1 = ops::i64_mul(ops::i64_xor(l1, ops::i64_add(2228224i64, ops::i64_extend_i32_u(l8))), 1099511628211i64);
                        break 'blk_3;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
                l9 = s_i32_0;
                l10 = 0i64;
                l11 = 0i64;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, s_i32_1, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                        l12 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
                                l13 = s_i64_0;
                                s_i64_0 = l13;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l12, 16u32)?;
                                l14 = s_i32_0;
                                s_i64_0 = 0i64;
                            }
                        }
                        l10 = s_i64_0;
                    } else {
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, s_i32_1, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                        l15 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
                                l16 = s_i64_0;
                                s_i64_0 = l16;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l15, 16u32)?;
                                l17 = s_i32_0;
                                s_i64_0 = 0i64;
                            }
                        }
                        l10 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l9, 64i32, host)?;
                        l18 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                                l19 = s_i32_0;
                                s_i32_0 = l19;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l18, 8u32)?;
                                l20 = s_i32_0;
                                s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            }
                        }
                        l21 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l21, host)?;
                        l22 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                s_i64_0 = ops::i64_load(vm, 0, l22, 8u32)?;
                                l23 = s_i64_0;
                                s_i64_0 = l23;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l22, 16u32)?;
                                l24 = s_i32_0;
                                s_i64_0 = 0i64;
                            }
                        }
                        l11 = s_i64_0;
                    }
                }
                l1 = ops::i64_mul(ops::i64_xor(l1, l10), 1099511628211i64);
                'blk_11: {
                    if ops::i64_ne(l11, 0i64) != 0 {
                        l1 = ops::i64_mul(ops::i64_xor(l1, l11), 1099511628211i64);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l25 = l1;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_2c3943b5dfda(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 63i64;
    l2 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_1;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l5 = s_i64_0;
            s_i64_0 = l5;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 16u32)?;
            l6 = s_i32_0;
            s_i64_0 = 0i64;
        }
    }
    l7 = s_i64_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_ddef7396f086(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 64i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, 64i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l1, host)?;
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_d9a21be549c4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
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
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l12 = s_i32_0;
            s_i32_0 = l12;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    let __t0 = l14;
    let __t1 = l1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d9a21be549c4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d9a21be549c4_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9f4c4c0374ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = s_i64_0;
    l3 = l0;
    l4 = l2;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_2: {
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l16 = l0;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l17, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 64i64, host)?;
    l18 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l18, l0, host)?;
    l19 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l17, host)?;
    l20 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
    'blk_4: {
        if ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l18, l19, l20, host)?;
            l21 = 1i32;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
            ops::i32_store8(vm, 0, l23, 1u32, l22)?;
            s_i32_0 = l23;
        } else {
            l24 = 0i32;
            l25 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l24)?;
            ops::i32_store8(vm, 0, l26, 1u32, l25)?;
            s_i32_0 = l26;
        }
    }
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 1u32)?;
            l28 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l18, host)?;
    l29 = s_i32_0;
    return Ok(l29);
    }

    #[inline(never)]
    pub fn f_957b733432c1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 4i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 1i64, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 559i32) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, ops::i64_sub(l1, 2i64), s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 560i32) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, ops::i64_sub(l1, 1i64), s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 1928i32);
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
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_6c8a1c3df591(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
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
    pub fn f_d0076618766f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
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
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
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
    let mut l108: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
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
                s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l7, 28u32)?;
                l9 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                l10 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                l11 = s_i32_0;
                l12 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l12, l11) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 4i32)), 0u32)?;
                        l13 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l13, host)?;
                            l8 = s_i32_0;
                        }
                        l12 = ops::i32_add(l12, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l8, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l15 = s_i32_0;
    l16 = 0i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l16, l1)) != 0 {
                break 'blk_7;
            }
            l17 = l0;
            l18 = l16;
            s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
            'blk_9: {
                if ops::i64_lt_u(l18, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l19 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l17, l18, host)?;
                    l20 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                } else {
                    l22 = 0i32;
                    l23 = 0i32;
                    l24 = 0i32;
                    l25 = 0i32;
                    l26 = 0i32;
                    l27 = 0i32;
                    l28 = 0i32;
                    l29 = 0i64;
                    l30 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    l38 = l37;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    l44 = l43;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    l46 = l45;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    l48 = l47;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store8(vm, 0, l49, 0u32, l23)?;
                    ops::i32_store8(vm, 0, l49, 1u32, l24)?;
                    ops::i32_store8(vm, 0, l49, 2u32, l25)?;
                    ops::i32_store8(vm, 0, l49, 3u32, l26)?;
                    ops::i32_store8(vm, 0, l49, 4u32, l27)?;
                    ops::i32_store8(vm, 0, l49, 5u32, l28)?;
                    ops::i32_store(vm, 0, l49, 8u32, l32)?;
                    ops::i32_store(vm, 0, l49, 12u32, l34)?;
                    ops::i32_store(vm, 0, l49, 16u32, l36)?;
                    ops::i32_store(vm, 0, l49, 20u32, l38)?;
                    ops::i32_store(vm, 0, l49, 24u32, l40)?;
                    ops::i32_store(vm, 0, l49, 28u32, l42)?;
                    ops::i32_store(vm, 0, l49, 32u32, l44)?;
                    ops::i32_store(vm, 0, l49, 36u32, l46)?;
                    ops::i32_store(vm, 0, l49, 40u32, l48)?;
                    l50 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l22)?;
                    ops::i32_store(vm, 0, l51, 4u32, l50)?;
                    s_i32_0 = l51;
                }
            }
            vm.deduct_1(host)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = l53;
                } else {
                    break 'blk_7;
                }
            }
            l54 = s_i32_0;
            l55 = l14;
            l56 = l16;
            s_i32_1 = ops::i32_load(vm, 0, l55, 4u32)?;
            'blk_11: {
                if ops::i64_lt_u(l56, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l57 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l55, l56, host)?;
                    l58 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store8(vm, 0, l59, 0u32, l57)?;
                    ops::i32_store(vm, 0, l59, 4u32, l58)?;
                    s_i32_0 = l59;
                } else {
                    l60 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store8(vm, 0, l63, 0u32, l60)?;
                    ops::i32_store(vm, 0, l63, 4u32, l62)?;
                    s_i32_0 = l63;
                }
            }
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                    l65 = s_i32_0;
                    s_i32_0 = l65;
                } else {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                }
            }
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 4i64, host)?;
            l67 = s_i32_0;
            l68 = 0i64;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l68, l1)) != 0 {
                        break 'blk_13;
                    }
                    'blk_15: {
                        if ops::i64_ne(l16, l68) != 0 {
                            l69 = l0;
                            l70 = l68;
                            s_i32_1 = ops::i32_load(vm, 0, l69, 4u32)?;
                            'blk_16: {
                                if ops::i64_lt_u(l70, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l71 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l69, l70, host)?;
                                    l72 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store8(vm, 0, l73, 0u32, l71)?;
                                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                                    s_i32_0 = l73;
                                } else {
                                    l74 = 0i32;
                                    l75 = 0i32;
                                    l76 = 0i32;
                                    l77 = 0i32;
                                    l78 = 0i32;
                                    l79 = 0i32;
                                    l80 = 0i32;
                                    l81 = 0i64;
                                    l82 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l83 = s_i32_0;
                                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                                    l84 = l83;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                                    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                                    l86 = l85;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l87 = s_i32_0;
                                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                                    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                                    l88 = l87;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                    l90 = l89;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l91 = s_i32_0;
                                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                    l92 = l91;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l93 = s_i32_0;
                                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                                    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                                    l94 = l93;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l95 = s_i32_0;
                                    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                                    ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                                    l96 = l95;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                    l98 = l97;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                                    l100 = l99;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                                    l101 = s_i32_0;
                                    ops::i32_store8(vm, 0, l101, 0u32, l75)?;
                                    ops::i32_store8(vm, 0, l101, 1u32, l76)?;
                                    ops::i32_store8(vm, 0, l101, 2u32, l77)?;
                                    ops::i32_store8(vm, 0, l101, 3u32, l78)?;
                                    ops::i32_store8(vm, 0, l101, 4u32, l79)?;
                                    ops::i32_store8(vm, 0, l101, 5u32, l80)?;
                                    ops::i32_store(vm, 0, l101, 8u32, l84)?;
                                    ops::i32_store(vm, 0, l101, 12u32, l86)?;
                                    ops::i32_store(vm, 0, l101, 16u32, l88)?;
                                    ops::i32_store(vm, 0, l101, 20u32, l90)?;
                                    ops::i32_store(vm, 0, l101, 24u32, l92)?;
                                    ops::i32_store(vm, 0, l101, 28u32, l94)?;
                                    ops::i32_store(vm, 0, l101, 32u32, l96)?;
                                    ops::i32_store(vm, 0, l101, 36u32, l98)?;
                                    ops::i32_store(vm, 0, l101, 40u32, l100)?;
                                    l102 = l101;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i32_store8(vm, 0, l103, 0u32, l74)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l103, 4u32, l102)?;
                                    s_i32_0 = l103;
                                }
                            }
                            l104 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l104, 0u32)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l104, 4u32)?;
                                    l105 = s_i32_0;
                                    s_i32_0 = l105;
                                } else {
                                    break 'blk_13;
                                }
                            }
                            l106 = s_i32_0;
                            l107 = l14;
                            l108 = l68;
                            s_i32_1 = ops::i32_load(vm, 0, l107, 4u32)?;
                            'blk_18: {
                                if ops::i64_lt_u(l108, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l109 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l107, l108, host)?;
                                    l110 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l111 = s_i32_0;
                                    ops::i32_store8(vm, 0, l111, 0u32, l109)?;
                                    ops::i32_store(vm, 0, l111, 4u32, l110)?;
                                    s_i32_0 = l111;
                                } else {
                                    l112 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l113 = s_i32_0;
                                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                    l114 = l113;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l115 = s_i32_0;
                                    ops::i32_store8(vm, 0, l115, 0u32, l112)?;
                                    ops::i32_store(vm, 0, l115, 4u32, l114)?;
                                    s_i32_0 = l115;
                                }
                            }
                            l116 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l116, 0u32)?;
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
                                    l117 = s_i32_0;
                                    s_i32_0 = l117;
                                } else {
                                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                                }
                            }
                            l118 = s_i32_0;
                            l119 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 0u32)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l106, 0u32)?;
                                    'blk_21: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l54, 12u32)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l106, 12u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    l119 = 1i32;
                                } else {
                                }
                            }
                            'blk_23: {
                                if ops::i32_eqz(l119) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l54, 20u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l106, 12u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l54, 0u32)?;
                                    'blk_25: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l106, 0u32)?;
                                            'blk_26: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = ops::i32_load(vm, 0, l106, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l0, s_i32_1, host)?;
                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                }
                                            }
                                        }
                                    }
                                    'blk_27: {
                                        if s_i32_0 != 0 {
                                            l119 = 1i32;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_28: {
                                if ops::i32_eqz(l119) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l54, 32u32)?;
                                    l120 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l120, 0u32)?;
                                    l121 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
                                    l122 = s_i32_0;
                                    l123 = 0i32;
                                    'blk_29: {
                                        'blk_30: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l123, l122) != 0 {
                                                break 'blk_29;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l121, ops::i32_mul(l123, 4i32)), 0u32)?;
                                            l124 = s_i32_0;
                                            'blk_31: {
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l66, l124, host)?;
                                                'blk_32: {
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l118, l124, host)?;
                                                    } else {
                                                        s_i32_0 = 0i32;
                                                    }
                                                }
                                                'blk_33: {
                                                    if s_i32_0 != 0 {
                                                        l119 = 1i32;
                                                        break 'blk_29;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l123 = ops::i32_add(l123, 1i32);
                                            continue 'blk_30;
                                            break 'blk_30;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_34: {
                                if l119 != 0 {
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 13usize, l67, l68, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l68 = ops::i64_add(l68, 1i64);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l67, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l15, s_i32_1, host)?;
            l16 = ops::i64_add(l16, 1i64);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l15, host)?;
    l125 = s_i32_0;
    return Ok(l125);
    }

    #[inline(never)]
    pub fn f_653f4790895f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l2 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l4 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 24u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 28u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l7 = s_i32_0;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l11, host)?;
                l6 = s_i32_0;
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l12 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 32u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l12, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l16) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
            l18 = s_i32_0;
            'blk_6: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l18, host)?;
                l13 = s_i32_0;
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 3u32)?;
    l19 = s_i32_0;
    l20 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
    l22 = s_i32_0;
    l23 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l23, l22) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
            l24 = s_i32_0;
            'blk_9: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l24, 3u32)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        l19 = 1i32;
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l24, 36u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
                s_i32_0 = ops::i32_load(vm, 0, l24, 20u32)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                l27 = s_i32_0;
                l28 = 0i32;
                'blk_11: {
                    'blk_12: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l28, l27) != 0 {
                            break 'blk_11;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l26, ops::i32_mul(l28, 4i32)), 0u32)?;
                        l29 = s_i32_0;
                        'blk_13: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l29, host)?;
                            l3 = s_i32_0;
                        }
                        l28 = ops::i32_add(l28, 1i32);
                        continue 'blk_12;
                        break 'blk_12;
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l24, 24u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                s_i32_0 = ops::i32_load(vm, 0, l24, 28u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                l32 = s_i32_0;
                l33 = 0i32;
                'blk_14: {
                    'blk_15: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l33, l32) != 0 {
                            break 'blk_14;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
                        l34 = s_i32_0;
                        'blk_16: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, l34, host)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l34, host)?;
                                    l6 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, l34, host)?;
                                } else {
                                }
                            }
                        }
                        l33 = ops::i32_add(l33, 1i32);
                        continue 'blk_15;
                        break 'blk_15;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l24, 32u32)?;
                l35 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                l37 = s_i32_0;
                l38 = 0i32;
                'blk_18: {
                    'blk_19: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l38, l37) != 0 {
                            break 'blk_18;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l36, ops::i32_mul(l38, 4i32)), 0u32)?;
                        l39 = s_i32_0;
                        'blk_20: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l39, host)?;
                            'blk_21: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l39, host)?;
                                    l13 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l12, l39, host)?;
                                } else {
                                }
                            }
                        }
                        l38 = ops::i32_add(l38, 1i32);
                        continue 'blk_19;
                        break 'blk_19;
                    }
                }
            }
            l23 = ops::i32_add(l23, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 2u32)?;
    l42 = s_i32_0;
    l43 = l19;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 5u32)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l48 = s_i32_0;
    l49 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l4, host)?;
    l50 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l51 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l12, host)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    l53 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l54 = s_i32_0;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    l55 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 44i32, host)?;
    l56 = s_i32_0;
    ops::i32_store8(vm, 0, l56, 0u32, l40)?;
    ops::i32_store8(vm, 0, l56, 1u32, l41)?;
    ops::i32_store8(vm, 0, l56, 2u32, l42)?;
    ops::i32_store8(vm, 0, l56, 3u32, l43)?;
    ops::i32_store8(vm, 0, l56, 4u32, l44)?;
    ops::i32_store8(vm, 0, l56, 5u32, l45)?;
    ops::i32_store(vm, 0, l56, 8u32, l46)?;
    ops::i32_store(vm, 0, l56, 12u32, l47)?;
    ops::i32_store(vm, 0, l56, 16u32, l48)?;
    ops::i32_store(vm, 0, l56, 20u32, l49)?;
    ops::i32_store(vm, 0, l56, 24u32, l50)?;
    ops::i32_store(vm, 0, l56, 28u32, l51)?;
    ops::i32_store(vm, 0, l56, 32u32, l52)?;
    ops::i32_store(vm, 0, l56, 36u32, l53)?;
    ops::i32_store(vm, 0, l56, 40u32, l55)?;
    l57 = l56;
    return Ok(l57);
    }

}
