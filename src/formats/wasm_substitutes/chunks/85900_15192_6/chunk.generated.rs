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

//! Generated native Rust WebAssembly substitute chunk `85900_15192_6`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_e883f799d9a3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    l2 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l2, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l6)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, s_i32_1, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l3)?;
            ops::i32_store(vm, 0, l9, 4u32, l5)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 32i64, host)?;
    l11 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l2, 1i64, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_3: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
    l13 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l2, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
            l13 = ops::i64_add(l13, 1i64);
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l2, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l2, ops::i64_add(l13, 1i64), host)?;
                    l14 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l15 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l16 = s_i32_0;
                            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                            l17 = l16;
                            l18 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l19 = s_i32_0;
                            ops::i32_store(vm, 0, l19, 0u32, l18)?;
                            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l19, s_i32_1, host)?;
                            l20 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store(vm, 0, l21, 0u32, l15)?;
                            ops::i32_store(vm, 0, l21, 4u32, l17)?;
                            ops::i32_store(vm, 0, l21, 8u32, l20)?;
                            l22 = l21;
                            return Ok(l22);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                            l23 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                            s_i32_2 = ops::i32_load(vm, 0, l23, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_1, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l23, 8u32)?;
                            l13 = s_i64_0;
                        }
                    }
                } else {
                    l24 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    l26 = l25;
                    l27 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, l27)?;
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l28, s_i32_1, host)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, l24)?;
                    ops::i32_store(vm, 0, l30, 4u32, l26)?;
                    ops::i32_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    return Ok(l31);
                }
            }
        }
    }
    l32 = 1i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l32) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l2, l13, host)?;
            l33 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l33, 8u32)?;
            l34 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l2, l34, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_10: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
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
                    ops::i32_store(vm, 0, l43, 0u32, l36)?;
                    ops::i32_store(vm, 0, l43, 4u32, l38)?;
                    ops::i32_store(vm, 0, l43, 8u32, l40)?;
                    ops::i32_store(vm, 0, l43, 12u32, l42)?;
                    l44 = l43;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l2, l34, l44, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                    'blk_11: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                            l46 = s_i32_0;
                            l47 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            l49 = l48;
                            l50 = l46;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store(vm, 0, l51, 0u32, l47)?;
                            ops::i32_store(vm, 0, l51, 4u32, l49)?;
                            ops::i32_store(vm, 0, l51, 8u32, l50)?;
                            l52 = l51;
                            return Ok(l52);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                            l53 = s_i32_0;
                            s_i32_0 = l53;
                        }
                    }
                    l54 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l54, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l54, 16u32)?;
                    l13 = s_i64_0;
                } else {
                    l32 = 0i32;
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l2, l13, host)?;
    l55 = s_i32_0;
    l56 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l56)) != 0 {
                break 'blk_12;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l2, l13, host)?;
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_14: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l57, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l57, 8u32)?;
            l13 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            'blk_15: {
                if ops::i64_ge_u(l13, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l58 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    l60 = l59;
                    l61 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, l61)?;
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l62, s_i32_1, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, l58)?;
                    ops::i32_store(vm, 0, l64, 4u32, l60)?;
                    ops::i32_store(vm, 0, l64, 8u32, l63)?;
                    l65 = l64;
                    return Ok(l65);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l2, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_16: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
                    l13 = ops::i64_add(l13, 1i64);
                    l56 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l2, l13, l55, host)?;
                    l66 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l66, 0u32)?;
                    'blk_17: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
                            l67 = s_i32_0;
                            l68 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            l70 = l69;
                            l71 = l67;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l72 = s_i32_0;
                            ops::i32_store(vm, 0, l72, 0u32, l68)?;
                            ops::i32_store(vm, 0, l72, 4u32, l70)?;
                            ops::i32_store(vm, 0, l72, 8u32, l71)?;
                            l73 = l72;
                            return Ok(l73);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
                            l74 = s_i32_0;
                            s_i32_0 = l74;
                        }
                    }
                    l75 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l75, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l75, 8u32)?;
                    l55 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l75, 16u32)?;
                    l13 = s_i64_0;
                }
            }
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l76 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l11, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_0, host)?;
    l77 = s_i32_0;
    l78 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
    l79 = s_i32_0;
    ops::i32_store(vm, 0, l79, 0u32, l78)?;
    l80 = l79;
    l81 = 0i64;
    l82 = 0i64;
    l83 = 0i32;
    l84 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l85 = s_i32_0;
    ops::i64_store(vm, 0, l85, 0u32, l81)?;
    ops::i64_store(vm, 0, l85, 8u32, l82)?;
    ops::i32_store(vm, 0, l85, 16u32, l83)?;
    ops::i32_store(vm, 0, l85, 20u32, l84)?;
    l86 = l85;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l87 = s_i32_0;
    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
    l88 = l87;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l89 = s_i32_0;
    ops::i32_store(vm, 0, l89, 0u32, l80)?;
    ops::i32_store(vm, 0, l89, 4u32, l86)?;
    ops::i32_store(vm, 0, l89, 8u32, l88)?;
    l90 = l89;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l91 = s_i32_0;
    ops::i32_store(vm, 0, l91, 0u32, l76)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l91, 4u32, l77)?;
    ops::i32_store(vm, 0, l91, 8u32, l90)?;
    l92 = l91;
    return Ok(l92);
    }

    #[inline(never)]
    pub fn f_ced771c18b07_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            let __t0 = l2;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l1, 8u32)?;
            l3 = s_i32_0;
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l7)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, s_i32_1, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l4)?;
            ops::i32_store(vm, 0, l10, 4u32, l6)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
    }

    #[inline(never)]
    pub fn f_ced771c18b07(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ced771c18b07_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_93d50070b63f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            s_i32_0 = l2;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l4, 16u32, 8101253776242068805i64)?;
            ops::i64_store(vm, 0, l4, 24u32, 2336927755366657129i64)?;
            ops::i32_store8(vm, 0, l4, 32u32, 102i32)?;
            ops::i32_store8(vm, 0, l4, 33u32, 97i32)?;
            ops::i32_store8(vm, 0, l4, 34u32, 105i32)?;
            ops::i32_store8(vm, 0, l4, 35u32, 108i32)?;
            ops::i32_store8(vm, 0, l4, 36u32, 101i32)?;
            ops::i32_store8(vm, 0, l4, 37u32, 100i32)?;
            let __t0 = l4;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l5 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
    }

    #[inline(never)]
    pub fn f_93d50070b63f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_93d50070b63f_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2b198fe138b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i64 = 0i64;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        }
    }
    vm.set_mapped_i32(g_map, 0usize, 1i32)?;
    vm.set_mapped_i32(g_map, 1usize, 0i32)?;
    vm.set_mapped_i32(g_map, 2usize, 1i32)?;
    vm.set_mapped_i32(g_map, 3usize, 2i32)?;
    vm.set_mapped_i32(g_map, 4usize, 3i32)?;
    vm.set_mapped_i32(g_map, 5usize, 4i32)?;
    vm.set_mapped_i32(g_map, 6usize, 6i32)?;
    vm.set_mapped_i32(g_map, 7usize, 7i32)?;
    l0 = 0i64;
    l1 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i64_store(vm, 0, l2, 0u32, l0)?;
    ops::i64_store(vm, 0, l2, 8u32, l1)?;
    vm.set_mapped_i32(g_map, 8usize, l2)?;
    l3 = 1i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    vm.set_mapped_i32(g_map, 9usize, l5)?;
    l6 = -1i64;
    l7 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    vm.set_mapped_i32(g_map, 10usize, l8)?;
    vm.set_mapped_i32(g_map, 11usize, 5i32)?;
    vm.set_mapped_i32(g_map, 12usize, 8i32)?;
    vm.set_mapped_i32(g_map, 13usize, 9i32)?;
    vm.set_mapped_i32(g_map, 14usize, 10i32)?;
    l9 = 0i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    vm.set_mapped_i32(g_map, 15usize, l11)?;
    l12 = 1i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    vm.set_mapped_i32(g_map, 16usize, l14)?;
    l15 = -1i64;
    l16 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    vm.set_mapped_i32(g_map, 17usize, l17)?;
    l18 = 0i64;
    l19 = i64::MIN;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    vm.set_mapped_i32(g_map, 18usize, l20)?;
    l21 = -1i64;
    l22 = 9223372036854775807i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    vm.set_mapped_i32(g_map, 19usize, l23)?;
    l24 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l27 = s_i32_0;
    ops::i32_store8(vm, 0, l27, 0u32, l24)?;
    ops::i32_store(vm, 0, l27, 4u32, l26)?;
    vm.set_mapped_i32(g_map, 20usize, l27)?;
    l28 = 0i32;
    l29 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 16u32, l29)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l28)?;
    ops::i32_store(vm, 0, l32, 4u32, l31)?;
    vm.set_mapped_i32(g_map, 21usize, l32)?;
    l33 = 1i32;
    l34 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 16u32, l34)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l37 = s_i32_0;
    ops::i32_store8(vm, 0, l37, 0u32, l33)?;
    ops::i32_store(vm, 0, l37, 4u32, l36)?;
    vm.set_mapped_i32(g_map, 22usize, l37)?;
    vm.set_mapped_i32(g_map, 23usize, -1i32)?;
    vm.deduct_1(host)?;
    l38 = 1114111i64;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    vm.set_mapped_i32(g_map, 24usize, l40)?;
    l41 = 55296i64;
    l42 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    vm.set_mapped_i32(g_map, 25usize, l43)?;
    l44 = 57343i64;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    vm.set_mapped_i32(g_map, 26usize, l46)?;
    vm.set_mapped_i32(g_map, 27usize, -1i32)?;
    l47 = 0i64;
    l48 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    vm.set_mapped_i32(g_map, 28usize, l49)?;
    l50 = 8589934592i64;
    l51 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    vm.set_mapped_i32(g_map, 29usize, l52)?;
    l53 = 12884901887i64;
    l54 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    vm.set_mapped_i32(g_map, 30usize, l55)?;
    l56 = -1i64;
    l57 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l58 = s_i32_0;
    ops::i64_store(vm, 0, l58, 0u32, l56)?;
    ops::i64_store(vm, 0, l58, 8u32, l57)?;
    vm.set_mapped_i32(g_map, 31usize, l58)?;
    l59 = 1114112i64;
    l60 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i64_store(vm, 0, l61, 0u32, l59)?;
    ops::i64_store(vm, 0, l61, 8u32, l60)?;
    vm.set_mapped_i32(g_map, 32usize, l61)?;
    l62 = 2228224i64;
    l63 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    vm.set_mapped_i32(g_map, 33usize, l64)?;
    l65 = 3342336i64;
    l66 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i64_store(vm, 0, l67, 0u32, l65)?;
    ops::i64_store(vm, 0, l67, 8u32, l66)?;
    vm.set_mapped_i32(g_map, 34usize, l67)?;
    l68 = 1116039i64;
    l69 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i64_store(vm, 0, l70, 0u32, l68)?;
    ops::i64_store(vm, 0, l70, 8u32, l69)?;
    vm.set_mapped_i32(g_map, 35usize, l70)?;
    l71 = 15i64;
    l72 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i64_store(vm, 0, l73, 0u32, l71)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    vm.set_mapped_i32(g_map, 36usize, l73)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_4f10f66c4ee0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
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
                l7 = 133i64;
                l8 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l9 = s_i32_1;
                ops::i64_store(vm, 0, l9, 0u32, l7)?;
                ops::i64_store(vm, 0, l9, 8u32, l8)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l9, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l10 = 10i64;
                        l11 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l12 = s_i32_1;
                        ops::i64_store(vm, 0, l12, 0u32, l10)?;
                        ops::i64_store(vm, 0, l12, 8u32, l11)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, l12, host)?;
                    } else {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, l6, host)?;
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
    }

    #[inline(never)]
    pub fn f_4f10f66c4ee0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4f10f66c4ee0_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_32405dfc774f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = l4;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 8u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 50i32, host)?;
                    l6 = s_i32_0;
                    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
                    ops::i32_store(vm, 0, l6, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l6, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l6, 16u32, 2322294380849947995i64)?;
                    ops::i64_store(vm, 0, l6, 24u32, 8602282537838866286i64)?;
                    ops::i64_store(vm, 0, l6, 32u32, 7018969010048623201i64)?;
                    ops::i64_store(vm, 0, l6, 40u32, 7575180353307107698i64)?;
                    ops::i32_store8(vm, 0, l6, 48u32, 110i32)?;
                    ops::i32_store8(vm, 0, l6, 49u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                    l7 = s_i32_1;
                    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
                    ops::i32_store(vm, 0, l7, 4u32, 16i32)?;
                    ops::i32_store(vm, 0, l7, 8u32, 16i32)?;
                    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l7, 16u32, 7234314156242789746i64)?;
                    ops::i64_store(vm, 0, l7, 24u32, 746864633674098208i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l7, host)?;
                }
            }
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l1, 8u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 56i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 2322294380849947995i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 2334106421097295465i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 7165055621951415108i64)?;
            ops::i64_store(vm, 0, l9, 40u32, 7958740650934234485i64)?;
            ops::i64_store(vm, 0, l9, 48u32, 746881135055958113i64)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_6f22b893bf56(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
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
                l7 = 133i64;
                l8 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l9 = s_i32_1;
                ops::i64_store(vm, 0, l9, 0u32, l7)?;
                ops::i64_store(vm, 0, l9, 8u32, l8)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l9, host)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
                        l10 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
                        'blk_5: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l11 = 0i32;
                                l12 = 4i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                l13 = s_i32_0;
                                ops::i32_store8(vm, 0, l13, 0u32, l11)?;
                                ops::i32_store8(vm, 0, l13, 1u32, l12)?;
                                l14 = l13;
                                return Ok(l14);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l1, l6, host)?;
                        l15 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l15, 4u32)?;
                        'blk_6: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l15, 5u32)?;
                            }
                        }
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l16 = 0i32;
                                l17 = 4i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                l18 = s_i32_0;
                                ops::i32_store8(vm, 0, l18, 0u32, l16)?;
                                ops::i32_store8(vm, 0, l18, 1u32, l17)?;
                                l19 = l18;
                                return Ok(l19);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l20 = 1i32;
    l21 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    l22 = s_i32_0;
    ops::i32_store8(vm, 0, l22, 0u32, l20)?;
    ops::i32_store8(vm, 0, l22, 1u32, l21)?;
    l23 = l22;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_69e2bd0846c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 1u32)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    l9 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l10 = s_i32_0;
    l11 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l12 = s_i32_0;
    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
    ops::i32_store(vm, 0, l12, 4u32, l10)?;
    ops::i32_store8(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_0d68db665d42_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l1, 8u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 57i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 41i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l4, 16u32, 8243120472773780818i64)?;
            ops::i64_store(vm, 0, l4, 24u32, 7310577382357037600i64)?;
            ops::i64_store(vm, 0, l4, 32u32, 8242763170333991012i64)?;
            ops::i64_store(vm, 0, l4, 40u32, 7142820525191034721i64)?;
            ops::i64_store(vm, 0, l4, 48u32, 8243122663157031272i64)?;
            ops::i32_store8(vm, 0, l4, 56u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 33i32, host)?;
            l5 = s_i32_1;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l5, 16u32, 7306085877487267433i64)?;
            ops::i64_store(vm, 0, l5, 24u32, 7881706605830759794i64)?;
            ops::i32_store8(vm, 0, l5, 32u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            let __t1 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_0d68db665d42(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0d68db665d42_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
